import tempfile
import unittest
from pathlib import Path
import zipfile
from prepare_reference import PREFIX, digest
from import_snapshot import exclusion, import_snapshot

class ImportTests(unittest.TestCase):
    def test_filter(self):
        self.assertIsNotNone(exclusion('.env.local', b'hello'))
        self.assertIsNotNone(exclusion('docs/debug.log', b'hello'))
        self.assertIsNotNone(exclusion('src/config.ts', b'password = "synthetic-secret"'))
        self.assertIsNotNone(exclusion('docs/info.md', b'C:\\Users\\fixture\\secret'))
        self.assertIsNone(exclusion('src/normal.ts', b'export const x = 1'))
    def test_import(self):
        with tempfile.TemporaryDirectory() as d:
            root=Path(d); archive=root/'source.zip'
            with zipfile.ZipFile(archive,'w') as z:
                z.writestr(PREFIX+'/src/a.ts',b'hello\r\n')
                z.writestr(PREFIX+'/.env',b'private')
            dest=root/'public'; report=root/'manifest.json'
            summary=import_snapshot(archive,{},dest,report,digest(archive))
            self.assertEqual(summary['published_files'],1)
            self.assertEqual(summary['excluded_files'],1)
            self.assertEqual((dest/'src/a.ts').read_bytes(),b'hello\r\n')
            self.assertFalse((dest/'.env').exists())
            with self.assertRaises(FileExistsError): import_snapshot(archive,{},dest,report,digest(archive))

if __name__=='__main__': unittest.main()
