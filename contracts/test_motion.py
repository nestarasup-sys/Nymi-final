import json
from pathlib import Path
import unittest
from motion import ease,angle,pivot_part

class MotionTests(unittest.TestCase):
    def test_legacy_oracle(self):
        p=Path(__file__).resolve().parents[1]/'fixtures/legacy-motion-golden.json'
        golden=json.loads(p.read_text())
        for row in golden['ease']:self.assertAlmostEqual(ease(row['t']),row['expected'],places=12)
        for row in golden['angle']:self.assertAlmostEqual(angle(row['a'],row['b'],row['t']),row['expected'],places=12)
        for row in golden['pivot']:
            result=pivot_part(row['a'],row['b'],row['t'])
            for k,v in result.items():
                if k=='jointAnchor':
                    for axis,n in v.items():self.assertAlmostEqual(n,row['expected'][k][axis],places=10)
                else:self.assertAlmostEqual(v,row['expected'][k],places=10)

if __name__=='__main__':unittest.main()
