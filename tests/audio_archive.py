"""Install real ZIPs without a network using the private test runtime packages."""
import json
import os
from pathlib import Path
import shutil
import sys
import tempfile
import threading
import unittest
from unittest.mock import patch
import zipfile

SRC = Path(__file__).resolve().parents[1] / 'crates/octotype-desktop/src/audio'
sys.path.insert(0, str(SRC))
from download import Store


@unittest.skipUnless(os.environ.get('OCTOTYPE_TEST_VOICES') and os.environ.get('OCTOTYPE_TEST_ARCHIVES'),
                     'Provide test voice directory and original voca-en.zip and voca-ru.zip')
class Archive(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name)
        self.manifest = json.loads((SRC / 'assets.json').read_text())

    def stage(self, language):
        store = Store(self.root, self.manifest, language)
        store.partial.mkdir()
        for f in store.wheels:
            shutil.copyfile(Path(os.environ['OCTOTYPE_TEST_VOICES']) / language / f,
                            store.partial / f)
        return store

    @patch('urllib.request.urlopen', side_effect=AssertionError('unexpected network'))
    def test_import_damage_and_remove(self, _):
        for language in ('ru', 'en'):
            store = self.stage(language)
            path = Path(os.environ['OCTOTYPE_TEST_ARCHIVES']) / f'voca-{language}.zip'
            def fail_probe(folder):
                raise ValueError('incompatible model')
            with self.assertRaisesRegex(ValueError, 'incompatible'):
                store.install(lambda *a, **k: None, threading.Event(), fail_probe, path)
            self.assertFalse(store.live.exists())
            self.assertEqual(store.state(), 'Paused')
            store.install(lambda *a, **k: None, threading.Event(), lambda folder: None, path)
            self.assertEqual(store.state(), 'Installed')
            store.validate()
            runtime = store.live / 'lib/numpy/__init__.py'
            runtime.write_bytes(b'broken')
            with self.assertRaisesRegex(ValueError, 'runtime'):
                store.validate()
            (store.live / 'onnx/model.onnx').write_bytes(b'broken')
            with self.assertRaisesRegex(ValueError, 'Damaged installation'):
                store.validate()
        store.remove()
        self.assertEqual(store.state(), 'Not installed')
        self.assertTrue((self.root / 'ru/onnx/model.onnx').exists())

    def test_invalid_archive_cannot_write_outside_or_publish(self):
        store = self.stage('ru')
        archive = self.root / 'bad.zip'
        with zipfile.ZipFile(archive, 'w') as z:
            z.writestr('../outside', 'unexpected')
            z.writestr('model.onnx', b'bad')
        with self.assertRaisesRegex(ValueError, 'Wrong voice'):
            store.install(lambda *a, **k: None, threading.Event(), lambda _: None, archive)
        self.assertFalse(store.live.exists())
        self.assertFalse((self.root / 'outside').exists())
        store.remove(partial_only=True)
        self.assertEqual(store.state(), 'Not installed')


if __name__ == '__main__':
    unittest.main()
