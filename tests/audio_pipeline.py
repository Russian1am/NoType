"""Opt-in CPU test with an already installed, isolated voice directory."""
import json
import os
from pathlib import Path
import selectors
import subprocess
import sys
import time
import statistics
import unittest

AUDIO = Path(__file__).resolve().parents[1] / 'crates/octotype-desktop/src/audio'


def memory(pid):
    return int(Path(f'/proc/{pid}/status').read_text().split('VmRSS:')[1].split()[0])


@unittest.skipUnless(os.environ.get('OCTOTYPE_TEST_VOICES'), 'Provide a private voice directory')
class Pipeline(unittest.TestCase):
    def send(self, **cmd):
        print(json.dumps(cmd), file=self.worker.stdin, flush=True)

    def event(self, expected):
        deadline = time.monotonic() + 15
        while time.monotonic() < deadline:
            if b'\n' not in self.buffer:
                self.assertTrue(self.selector.select(15), expected)
                data = os.read(self.worker.stdout.fileno(), 65536)
                self.assertTrue(data, expected)
                self.buffer += data
                continue
            line, self.buffer = self.buffer.split(b'\n', 1)
            msg = json.loads(line)
            self.assertNotEqual(msg['event'], 'error', msg)
            if msg['event'] == 'generated':
                self.times.append(msg['ms'])
                self.peak = max(self.peak, msg['cache'])
            if msg['event'] == expected:
                return msg
        self.fail(expected)

    def exercise(self, language, words):
        # Shorten only the inactivity timeout in this embedded test instance.
        source = (AUDIO/'download.py').read_text() + '\n' + (AUDIO/'engine.py').read_text()
        source = source.replace('IDLE_SECONDS = 300', 'IDLE_SECONDS = 2')
        self.buffer = b''
        self.times = []
        self.peak = 0
        env = dict(os.environ, SDL_AUDIODRIVER='dummy')
        cmd = [sys.executable, '-I', '-S', '-B', '-u', '-c', source,
               os.environ['OCTOTYPE_TEST_VOICES'], (AUDIO/'assets.json').read_text(), language]
        with subprocess.Popen(cmd, stdin=-1, stdout=-1, text=True, env=env) as self.worker, \
                selectors.DefaultSelector() as self.selector:
            self.selector.register(self.worker.stdout, selectors.EVENT_READ)
            try:
                self.run_rounds(language, words)
            finally:
                if self.worker.poll() is None:
                    self.send(cmd='quit')
                    self.worker.stdin.close()
                    self.worker.wait(timeout=10)

    def run_rounds(self, language, words):
        pid = self.worker.pid
        self.event('state')
        loading = memory(pid)
        latency = self.event('ready')['ms']
        gaps = []
        at_end = []
        for i in range(1, 11):
            plan = dict(cmd='plan', round=i, version=i, voice=i%2, speed=100,
                        plan=list(enumerate(words)))
            start = time.monotonic()
            cpu = self.cpu()
            self.send(**plan)
            first = self.event('playing')
            self.assertEqual((first['index'], len(self.times)), (0, 3*i-1))
            self.assertEqual(self.event('generated')['index'], 2)
            if i == 1:
                cpu_ratio = (self.cpu()-cpu)/(time.monotonic()-start)
                live = memory(pid)
                self.send(cmd='suspend')
                self.event('unloaded')
                sleeping = memory(pid)
                self.assertLess(sleeping, live)
                self.send(cmd='init')
                self.event('ready')
                self.send(**plan)
                self.send(cmd='replay')
                self.assertTrue(self.event('playing')['replay'])
                for _ in range(2):
                    self.event('generated')
                self.times = self.times[:3]
            for idx in range(3):
                plan.update(completed=idx, mistake=i == 10 and idx == 0, plan=plan['plan'][1:])
                start = time.monotonic()
                self.send(**plan)
                if idx < 2:
                    self.assertEqual(self.event('playing')['index'], idx+1)
                    gaps.append((time.monotonic()-start)*1000)
            self.assertEqual(self.event('finished')['count'], int(i == 10))
            at_end.append(memory(pid))
        self.event('unloaded')
        idle = memory(pid)
        self.send(cmd='init')
        self.event('ready')
        review = dict(cmd='plan', round=11, version=11, voice=1, speed=120,
                      plan=[[0, words[0]]], review=True)
        self.send(**review)
        self.assertEqual(self.event('playing')['speaker'], 0)
        review.update(completed=0, mistake=False, plan=[])
        self.send(**review)
        self.assertEqual(self.event('finished')['cache'], 0)
        self.assertEqual(len(self.times), 30)
        print(language, dict(load_ms=latency, first_two_ms=self.times[:2],
              avg_ms=round(statistics.mean(self.times), 2), gap_ms=round(statistics.median(gaps), 2),
              peak_pcm=self.peak, cores=round(cpu_ratio,2), loading_kib=loading, live_kib=live,
              suspended_kib=sleeping, ends_kib=at_end, idle_kib=idle), flush=True)

    def cpu(self):
        ticks = Path(f'/proc/{self.worker.pid}/stat').read_text().split()[13:15]
        return sum(map(int,ticks))/os.sysconf('SC_CLK_TCK')

    def test_english(self):
        self.exercise('en',['hello world','day and night','do my best'])

    def test_russian(self):
        self.exercise('ru',['старый замок','на берегу реки','сегодня хороший день'])


if __name__ == '__main__':
    unittest.main()
