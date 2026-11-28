import copy
import io
import struct
import tempfile
from pathlib import Path
import unittest
from document import compile_document, load


def sample():
    return dict(version=1,width=4,height=4,durationFrames=3,background=0xff000000,
                textureWidth=1,textureHeight=1,textures=[dict(id='t',pixels=[0xffffffff])],
                entities=[dict(id='b',texture='t',layer=0,start=0,end=3,keyframes=[[0,0,0,1,1,0],[2,2,2,3,3,1]]),
                          dict(id='a',texture='t',layer=0,start=1,end=2,keyframes=[[1,-1,0,1,1,0]])])

class DocumentTests(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory(); self.addCleanup(self.temp.cleanup); self.root=Path(self.temp.name)
    def test_motion_order_and_half_open(self):
        path=self.root/'scene.nmp'; self.assertEqual(compile_document(sample(),path),(4,4,3))
        data=io.BytesIO(path.read_bytes()); data.read(36)
        def read(n):return struct.unpack('<'+'i'*n,data.read(n*4))
        self.assertEqual(read(1),(1,));self.assertEqual(read(6),(0,0,1,1,0,0))
        self.assertEqual(read(1),(2,));self.assertEqual(read(6),(-1,0,1,1,0,0));self.assertEqual(read(6),(1,1,2,2,0,0))
        self.assertEqual(read(1),(1,));self.assertEqual(read(6),(2,2,3,3,0,1)); self.assertEqual(data.read(),b'')
        with self.assertRaises(FileExistsError):compile_document(sample(),path)
    def test_rejects_invalid(self):
        for change in (lambda d:d.update(version=2),lambda d:d.update(width=True),lambda d:d['entities'][0].update(texture='missing'),lambda d:d['entities'][0].update(keyframes=[[1,0,0,1,1,0]]),lambda d:d['entities'].append(copy.deepcopy(d['entities'][0]))):
            d=sample();change(d);path=self.root/'bad.nmp'
            with self.assertRaises(ValueError):compile_document(d,path)
            self.assertFalse(path.exists())
    def test_active_budget(self):
        d=sample();d['entities']=[dict(id=f'e{i}',texture='t',layer=0,start=0,end=3,keyframes=[[0,0,0,1,1,0]]) for i in range(257)]
        with self.assertRaises(ValueError):compile_document(d,self.root/'bad.nmp')
        self.assertFalse((self.root/'bad.nmp').exists())
    def test_duplicate_json_keys(self):
        p=self.root/'duplicate.json';p.write_text('{"version":1,"version":2}')
        with self.assertRaises(ValueError):load(p)

if __name__=='__main__': unittest.main()
