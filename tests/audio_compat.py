"""Interpreter selection and package coverage, without installing anything."""
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

SRC = Path(__file__).resolve().parents[1] / 'crates/octotype-desktop/src/audio'
sys.path.insert(0, str(SRC))
from download import PythonInstall, Store, packages, select_store

MANIFEST = json.loads((SRC / 'assets.json').read_text())


class Compatibility(unittest.TestCase):
    def setUp(self):
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root = Path(tmp.name)

    def test_pinned_packages(self):
        for arch in ('x86_64', 'aarch64'):
            with patch('platform.machine', return_value=arch):
                for lang in ('en', 'ru'):
                    for minor in range(10 if lang == 'en' else 11, 15):
                        with patch('sys.version_info', (3, minor, 0)):
                            wheels = packages(MANIFEST, lang)
                            self.assertEqual(len(wheels), 3)
                            for lib in ('numpy-', 'onnxruntime-'):
                                self.assertEqual(sum(f.startswith(lib) for f in wheels), 1)

    @patch('sys.version_info', (3, 15, 2))
    @patch('shutil.which', return_value=None)
    def test_private_install_only_on_request(self, _):
        with patch('urllib.request.urlopen', side_effect=AssertionError('unexpected network')):
            store = select_store(self.root, MANIFEST, 'ru')
            self.assertIsInstance(store, PythonInstall)
            self.assertEqual(store.state(), 'Not installed')
            self.assertEqual(list(self.root.iterdir()), [])
            store.partial.mkdir()
            self.assertEqual(store.state(), 'Paused')
            store.remove(partial_only=True)
            self.assertEqual(store.state(), 'Not installed')

    @patch('sys.version_info', (3, 15, 2))
    @patch('shutil.which', return_value=sys.executable)
    @patch('download.interpreter_version', return_value=14)
    def test_reuse_interpreter(self, *_):
        with patch('os.execv', side_effect=SystemExit) as switch, self.assertRaises(SystemExit):
            select_store(self.root, MANIFEST, 'en')
        self.assertEqual(switch.call_args.args[0], sys.executable)

    @patch('sys.version_info', (3, 14, 10))
    def test_use_current_abi_without_reexec(self):
        with patch('os.execv', side_effect=AssertionError('unexpected restart')):
            self.assertIsInstance(select_store(self.root, MANIFEST, 'ru'), Store)

    @patch('platform.machine', return_value='riscv64')
    def test_architecture_diagnostic(self, _):
        with self.assertRaisesRegex(ValueError, 'riscv64'):
            select_store(self.root, MANIFEST, 'en')


if __name__ == '__main__':
    unittest.main()
