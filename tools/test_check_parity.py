import copy,unittest
from check_parity import validate
class MatrixTests(unittest.TestCase):
    def test_evidence_and_duplicates(self):
        index={'reference':'a','count':1,'files':['src/a.ts']}
        row={'id':'ED-001','legacy_source':'src/a.ts','status':'partial','capability':'seek','gate':'compare frames'}
        m={'snapshot':'a','rows':[row]};self.assertEqual(validate(m,index)['partial'],1)
        for bad in (dict(row,status='validated'),dict(row,legacy_source='other'),dict(row,id='bad')):
            with self.assertRaises(ValueError):validate({'snapshot':'a','rows':[bad]},index)
        with self.assertRaises(ValueError):validate({'snapshot':'a','rows':[row,row]},index)
        proof={'test_id':'x','run':'y','commit':'z','fixture':'fixture','result':'pass','criteria':'equal'}
        self.assertEqual(validate({'snapshot':'a','rows':[dict(row,status='validated',validation=proof)]},index)['validated'],1)
if __name__=='__main__':unittest.main()
