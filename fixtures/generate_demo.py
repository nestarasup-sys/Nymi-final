"""Generate a synthetic editable demo document; no legacy artwork."""
import json
import argparse
from pathlib import Path

def demo():
    rgba=lambda r,g,b,a:r|g<<8|b<<16|a<<24
    tex=[]
    for i,c in enumerate([(235,104,72),(72,180,235),(242,194,75),(95,220,168)]):
        tex.append({'id':f't{i}','pixels':[rgba(*c,max(0,min(255,int((3.8-((x-3.5)**2+(y-3.5)**2)**.5)*150)))) for y in range(8) for x in range(8)]})
    entities=[]
    for i in range(48):
        s=128+i%5*12; x=(i*137)%2048-64;y=(i*83)%1208-64
        entities.append(dict(id=f'e{i:02}',texture=f't{i%4}',layer=i,start=0,end=60,keyframes=[[0,x,y,s,s,i%2],[30,max(-128,min(1920,x+80+i*2)),max(-128,min(1080,y+60)),s+24,s+24,i%2],[59,x,y,s,s,1-i%2]]))
    return dict(version=1,width=1920,height=1080,durationFrames=60,background=rgba(16,24,36,255),textureWidth=8,textureHeight=8,textures=tex,entities=entities)

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('output',type=Path);a=p.parse_args()
    with a.output.open('x',encoding='utf-8') as f:json.dump(demo(),f,indent=2);f.write('\n')
