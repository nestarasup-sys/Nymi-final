import tempfile
from pathlib import Path
import unittest
import zipfile
from prepare_reference import PREFIX, digest, git_blob, prepare


class PrepareTests(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.archive = self.root / 'test.zip'

    def archive_with(self, files):
        with zipfile.ZipFile(self.archive, 'w') as z:
            for name, content in files:
                z.writestr(name, content)
        return digest(self.archive)

    def test_verify_and_extract_preserves_bytes(self):
        data = b'line\r\n'
        expected = self.archive_with([(PREFIX + '/src/a.ts', data)])
        manifest = {'src/a.ts': git_blob(data)}
        self.assertFalse(prepare(self.archive, manifest, expected=expected)['extracted'])
        out = self.root / 'out'
        self.assertTrue(prepare(self.archive, manifest, out, expected)['extracted'])
        self.assertEqual((out / 'src/a.ts').read_bytes(), data)
        with self.assertRaises(FileExistsError):
            prepare(self.archive, manifest, out, expected)
        self.assertEqual((out / 'src/a.ts').read_bytes(), data)

    def test_invalid_digest(self):
        self.archive_with([(PREFIX + '/a', 'a')])
        with self.assertRaises(ValueError):
            prepare(self.archive, {}, expected='bad')

    def test_invalid_manifest(self):
        expected = self.archive_with([(PREFIX + '/a', 'a')])
        with self.assertRaises(ValueError):
            prepare(self.archive, {'a': 'bad'}, expected=expected)

    def test_traversal(self):
        expected = self.archive_with([(PREFIX + '/../escape', 'bad')])
        with self.assertRaises(ValueError):
            prepare(self.archive, {}, self.root / 'out', expected)
        self.assertFalse((self.root / 'out').exists())

    def test_case_collision(self):
        expected = self.archive_with([(PREFIX + '/a', 'a'), (PREFIX + '/A', 'b')])
        with self.assertRaises(ValueError):
            prepare(self.archive, {}, expected=expected)

    def test_wrong_root(self):
        expected = self.archive_with([('other/a', 'a')])
        with self.assertRaises(ValueError):
            prepare(self.archive, {}, expected=expected)


if __name__ == '__main__':
    unittest.main()
