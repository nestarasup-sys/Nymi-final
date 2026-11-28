import tempfile,unittest,zipfile
from pathlib import Path
from legacy_inventory import scan
from prepare_reference import PREFIX,digest
class InventoryTests(unittest.TestCase):
    def test_candidates_not_certification(self):
        with tempfile.TemporaryDirectory() as t:
            z=Path(t)/'a.zip'
            with zipfile.ZipFile(z,'w') as f:
                f.writestr(PREFIX+'/src/a.tsx','<button disabled={busy} onClick={go}>X</button>\n<input min={0} max={9}/>\n')
                f.writestr(PREFIX+'/image.png',b'\x00\xff')
            r=scan(z,digest(z));self.assertEqual(r['counts']['archive_files'],2)
            self.assertEqual(r['counts']['jsx_control_candidate_lines'],2)
            self.assertEqual(r['files'][0]['candidate_lines']['condition'],[1])
            self.assertEqual(r['files'][0]['review'],'unreviewed')
            with self.assertRaises(ValueError):scan(z,'bad')
if __name__=='__main__':unittest.main()
