import copy
import sys
import tempfile
from pathlib import Path
import unittest
from rig_plan import compile_rig,combine,local_matrix,point,persistent_state,media_interval,command
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'fixtures'))
from generate_rig import demo

class RigTests(unittest.TestCase):
    def test_hierarchy_anchor(self):
        parent=local_matrix(10,20,90,1,1);child=local_matrix(5,0,30,1,1)
        x,y=point(combine(parent,child),0,0)
        self.assertAlmostEqual(x,10);self.assertAlmostEqual(y,25)
    def test_temporal_rules(self):
        s=[(0,'a'),(12,'b')]
        self.assertEqual(persistent_state(s,11),'a');self.assertEqual(persistent_state(s,12),'b')
        self.assertEqual(media_interval(8,20,13),(8,13));self.assertEqual(media_interval(8,20,6),(8,8))
    def test_compile_and_reject(self):
        with tempfile.TemporaryDirectory() as temp:
            p=Path(temp)/'rig.nmp';self.assertEqual(compile_rig(demo(),p),(320,240,60))
            self.assertEqual(p.read_bytes()[:4],b'NMP2')
            for mutate in (lambda d:d['parts'][0].update(parent='head'),lambda d:d['parts'][1].update(parent='missing'),lambda d:d['parts'][0].update(mask=99),lambda d:d['parts'][0].update(atlas=[31,31,4,4])):
                d=demo();mutate(d);bad=Path(temp)/'bad.nmp'
                with self.assertRaises(ValueError):compile_rig(d,bad)
                self.assertFalse(bad.exists())
    def test_inverse_rotation(self):
        cmd=command(local_matrix(16,16,90,1,1),[0,0,8,8],[0,0,8,8],0,0xffffffff,255,32,32)
        self.assertEqual(cmd[:4],(8,16,16,24))
        a,b,c,d,tx,ty=cmd[4:10]
        self.assertTrue(0<=a*15+b*16+tx<65536 and 0<=c*15+d*16+ty<65536)

if __name__=='__main__':unittest.main()
