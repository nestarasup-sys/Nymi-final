"""Original synthetic articulated mascot with separate body, face, hair and sleeve."""
import argparse,json
from pathlib import Path

def demo():
    aw=32;ah=32
    palette=[(242,182,132),(55,130,185),(37,49,66),(236,121,100)]
    rgba=lambda r,g,b,a:r|g<<8|b<<16|a<<24
    atlas=[];mask=[]
    for y in range(ah):
        for x in range(aw):
            q=(x//16)+(y//16)*2;u=x%16;v=y%16
            r,g,b=palette[q];a=255 if 1<=u<=14 and 1<=v<=14 else 0
            atlas.append(rgba(r,g,b,a));mask.append(rgba(0,0,0,255 if (u-7.5)**2+(v-7.5)**2<60 else 0))
    def part(id,parent,layer,rect,tile,keys,mask=None,opacity=255):
        return dict(id=id,parent=parent,layer=layer,start=0,end=60,rect=rect,atlas=[tile%2*16,tile//2*16,16,16],texture=0,mask=mask,opacity=opacity,keys=keys)
    def still(x,y,r=0):return [[0,x,y,r,1,1]]
    parts=[
        part('torso',None,2,[-40,-48,80,96],1,[[0,160,112,-5,1,1],[30,160,104,5,1,1],[59,160,112,-5,1,1]],1),
        part('head','torso',5,[-47,-67,94,92],0,still(0,-42),1),
        part('hair','head',6,[-48,-75,96,46],2,still(0,0),1),
        part('left-eye','head',7,[-26,-24,12,12],2,still(0,0),1),
        part('right-eye','head',7,[14,-24,12,12],2,still(0,0),1),
        part('mouth','head',7,[-9,-3,18,7],3,still(0,0),1),
        part('left-arm','torso',1,[-12,0,24,67],0,[[0,-32,-34,30,1,1],[30,-32,-34,80,1,1],[59,-32,-34,30,1,1]],1),
        part('right-arm','torso',4,[-12,0,24,67],0,[[0,32,-34,-35,1,1],[30,32,-34,-110,1,1],[59,32,-34,-35,1,1]],1),
        part('right-sleeve','right-arm',5,[-15,-4,30,38],1,still(0,0),1),
        part('left-leg','torso',0,[-13,0,26,63],2,still(-20,35,8),1),
        part('right-leg','torso',0,[-13,0,26,63],2,still(20,35,-8),1),
    ]
    return dict(version=2,width=320,height=240,durationFrames=60,background=rgba(24,32,48,255),atlasWidth=aw,atlasHeight=ah,textures=[atlas,mask],parts=parts)

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('output',type=Path);a=p.parse_args()
    with a.output.open('x',encoding='utf-8') as f:json.dump(demo(),f,indent=2)
