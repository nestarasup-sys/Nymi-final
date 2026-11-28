import json
from pathlib import Path
import stat
import tempfile
import unittest
import zipfile
from reference_audit import audit


class AuditTests(unittest.TestCase):
    def make_zip(self, entries):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        path = Path(directory.name) / 'fixture.zip'
        with zipfile.ZipFile(path, 'w') as archive:
            for name, data in entries:
                archive.writestr(name, data)
        return path

    def test_aggregate_only(self):
        path = self.make_zip([('app/docs/private.md', 'fixture@example.invalid'), ('app/src/a.ts', 'export const x=1;')])
        result = audit(path)
        self.assertEqual(result['counts']['files'], 2)
        self.assertEqual(result['files_matching_heuristic']['email_like'], 1)
        self.assertFalse(result['publication_clearance'])
        self.assertNotIn('fixture@example.invalid', json.dumps(result))
        self.assertNotIn('private.md', json.dumps(result))

    def test_traversal(self):
        with self.assertRaises(ValueError):
            audit(self.make_zip([('../escape', 'x')]))

    def test_case_collision(self):
        with self.assertRaises(ValueError):
            audit(self.make_zip([('app/a.ts', 'x'), ('app/A.ts', 'y')]))

    def test_symlink(self):
        info = zipfile.ZipInfo('app/link')
        info.create_system = 3
        info.external_attr = (stat.S_IFLNK | 0o777) << 16
        with self.assertRaises(ValueError):
            audit(self.make_zip([(info, 'target')]))

    def test_windows_drive(self):
        with self.assertRaises(ValueError):
            audit(self.make_zip([('C:/escape', 'x')]))


if __name__ == '__main__':
    unittest.main()
