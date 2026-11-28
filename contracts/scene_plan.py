"""NMP1 laboratory fixture generator. Shared draw plan, not a legacy importer."""
import argparse
from pathlib import Path
import struct


def words(*values):
    return struct.pack('<' + 'I'*len(values), *(v & 0xffffffff for v in values))


def rgba(r, g, b, a):
    return r | g<<8 | b<<16 | a<<24


def lerp(a, b, frame, start, end):
    if end <= start:
        raise ValueError('invalid keyframes')
    n = min(max(frame-start, 0), end-start)
    # Integer round toward zero, independently of float implementations.
    d = (b-a)*n
    return a + (abs(d)//(end-start)) * (-1 if d<0 else 1)


def fixture(path, width=320, height=180, frames=12, sprites=8):
    if not 1<=width<=4096 or not 1<=height<=4096 or not 2<=frames<=600 or not 1<=sprites<=256:
        raise ValueError('fixture limits')
    side=16
    with Path(path).open('xb') as f:
        f.write(words(0x31504d4e,width,height,frames,side,side,4,rgba(16,24,36,255)))
        for k in range(4):
            for y in range(side):
                for x in range(side):
                    d=min(x,y,side-1-x,side-1-y)
                    f.write(words(rgba(80+40*k,60+8*x,220-8*y,min(220,d*40))))
        for frame in range(frames):
            active=[]
            for i in range(sprites):
                start=i%3; end=frames-(i%2)
                if not start<=frame<end:
                    continue
                # Stable layer order, overlapping sprites, clipping, motion, scaling, flip.
                x=lerp((i*37)%(width+32)-16,(i*71+13)%(width+32)-16,frame,0,frames-1)
                y=lerp((i*23)%(height+32)-16,(i*47+17)%(height+32)-16,frame,0,frames-1)
                active.append((x,y,32+i%5*5,32+i%7*3,i%4,i%2))
            f.write(words(len(active)))
            for sprite in active:
                f.write(words(*sprite))


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('output',type=Path)
    p.add_argument('--width',type=int,default=320); p.add_argument('--height',type=int,default=180)
    p.add_argument('--frames',type=int,default=12); p.add_argument('--sprites',type=int,default=8)
    a=p.parse_args(); fixture(a.output,a.width,a.height,a.frames,a.sprites)

if __name__=='__main__': main()
