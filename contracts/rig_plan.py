"""NMP2 rig compiler: hierarchy + pose keyframes -> affine draw commands.
Synthetic authoring format only; not an importer for legacy documents.
"""
import argparse
import math
import json
from bisect import bisect_right
from pathlib import Path
import tempfile
from scene_plan import words
from document import require_keys, integer, identifier, load
from motion import ease, angle

NONE=0xffffffff
IDENTITY=(1.,0.,0.,1.,0.,0.)

def combine(p,q):
    a,b,c,d,x,y=p; e,f,g,h,u,v=q
    return (a*e+b*g,a*f+b*h,c*e+d*g,c*f+d*h,a*u+b*v+x,c*u+d*v+y)

def point(m,x,y):
    a,b,c,d,tx,ty=m
    return a*x+b*y+tx,c*x+d*y+ty

def local_matrix(x,y,rotation,sx,sy):
    t=math.radians(rotation);co=math.cos(t);si=math.sin(t)
    return (co*sx,-si*sy,si*sx,co*sy,x,y)

def finite(v,lo,hi):
    if type(v) not in (int,float) or not math.isfinite(v) or not lo<=v<=hi:raise ValueError('invalid finite transform')
    return float(v)

def persistent_state(states,frame):
    """States stay until next state; caller validates ascending unique integer frames."""
    i=bisect_right([s[0] for s in states],frame)-1
    return states[i][1] if i>=0 else None

def media_interval(start,end,source_end):
    """Linked overlay cannot outlive its source. Half-open range."""
    return start,max(start,min(end,source_end))

def sample(keys,times,frame):
    i=bisect_right(times,frame)-1
    a=keys[i]
    if i+1==len(keys):return a[1:]
    b=keys[i+1];t=ease((frame-a[0])/(b[0]-a[0]))
    return [a[1]+(b[1]-a[1])*t,a[2]+(b[2]-a[2])*t,angle(a[3],b[3],t),
            a[4]+(b[4]-a[4])*t,a[5]+(b[5]-a[5])*t]

def command(matrix,rect,atlas,texture,mask,opacity,width,height):
    x,y,w,h=rect
    # Matrix maps normalized image UV to screen, with pivot encoded in rect.
    m=combine(matrix,(w,0,0,h,x,y))
    a,b,c,d,tx,ty=m;det=a*d-b*c
    if abs(det)<1e-9:raise ValueError('singular transform')
    corners=[point(m,u,v) for u,v in ((0,0),(1,0),(0,1),(1,1))]
    bounds=(max(0,min(width,math.floor(min(x for x,y in corners)))),
            max(0,min(height,math.floor(min(y for x,y in corners)))),
            max(0,min(width,math.ceil(max(x for x,y in corners)))),
            max(0,min(height,math.ceil(max(y for x,y in corners)))))
    ia,ib,ic,idd=d/det,-b/det,-c/det,a/det
    # Evaluate integer pixel coordinates at their centre.
    inv=[round(v*65536) for v in (ia,ib,ic,idd,ia*(.5-tx)+ib*(.5-ty),ic*(.5-tx)+idd*(.5-ty))]
    if any(not -2**31<=v<2**31 for v in inv):raise ValueError('fixed point overflow')
    return (*bounds,*inv,*atlas,texture,mask,opacity)

def compile_rig(doc,output):
    require_keys(doc,'version width height durationFrames background atlasWidth atlasHeight textures parts')
    integer(doc['version'],2,2);w=integer(doc['width'],1,4096);h=integer(doc['height'],1,4096)
    duration=integer(doc['durationFrames'],1,600);bg=integer(doc['background'],0,0xffffffff)
    aw=integer(doc['atlasWidth'],1,2048);ah=integer(doc['atlasHeight'],1,2048)
    tex=doc['textures'];parts=doc['parts']
    if not isinstance(tex,list) or not 1<=len(tex)<=64 or aw*ah*len(tex)>4194304:raise ValueError('atlas budget')
    if not isinstance(parts,list) or len(parts)>256:raise ValueError('part budget')
    for t in tex:
        if not isinstance(t,list) or len(t)!=aw*ah:raise ValueError('atlas size')
        for v in t:integer(v,0,0xffffffff)
    nodes={}
    for p in parts:
        require_keys(p,'id parent layer start end rect atlas texture mask opacity keys')
        id=identifier(p['id'])
        if id in nodes:raise ValueError('duplicate part')
        if p['parent'] is not None:identifier(p['parent'])
        integer(p['layer'],-32768,32768)
        start=integer(p['start'],0,duration-1);end=integer(p['end'],start+1,duration)
        if len(p['rect'])!=4 or len(p['atlas'])!=4:raise ValueError('rect fields')
        for v in p['rect'][:2]:finite(v,-4096,4096)
        for v in p['rect'][2:]:finite(v,.25,4096)
        x,y,ww,hh=p['atlas'];integer(x,0,aw-1);integer(y,0,ah-1);integer(ww,1,aw-x);integer(hh,1,ah-y)
        integer(p['texture'],0,len(tex)-1)
        if p['mask'] is not None:integer(p['mask'],0,len(tex)-1)
        integer(p['opacity'],0,255)
        keys=p['keys'];times=[]
        if not isinstance(keys,list) or not 1<=len(keys)<=600:raise ValueError('keyframe budget')
        for k in keys:
            if len(k)!=6:raise ValueError('keyframe fields')
            times.append(integer(k[0],start,end-1))
            finite(k[1],-4096,4096);finite(k[2],-4096,4096);finite(k[3],-3600,3600)
            finite(k[4],.05,8);finite(k[5],.05,8)
        if times[0]!=start or any(a>=b for a,b in zip(times,times[1:])):raise ValueError('keyframe order')
        nodes[id]=(p,times)
    visiting=set();ordered=[]
    def visit(id,depth=0):
        if depth>32 or id in visiting:raise ValueError('rig cycle/depth')
        if id not in nodes:raise ValueError('missing parent')
        if id in done:return
        visiting.add(id);parent=nodes[id][0]['parent']
        if parent is not None:visit(parent,depth+1)
        visiting.remove(id);done.add(id);ordered.append(id)
    done=set()
    for id in nodes:visit(id)
    output=Path(output)
    with tempfile.TemporaryDirectory(prefix='.nymi-rig-',dir=output.parent) as temp:
        path=Path(temp)/'candidate.nmp'
        with path.open('wb') as out:
            out.write(words(0x32504d4e,w,h,duration,aw,ah,len(tex),bg))
            for t in tex:out.write(words(*t))
            for frame in range(duration):
                transforms={};draw=[]
                for id in ordered:
                    p,times=nodes[id];parent=p['parent']
                    if not p['start']<=frame<p['end'] or (parent is not None and parent not in transforms):continue
                    m=local_matrix(*sample(p['keys'],times,frame))
                    m=combine(transforms.get(parent,IDENTITY),m);transforms[id]=m
                    cmd=command(m,p['rect'],p['atlas'],p['texture'],NONE if p['mask'] is None else p['mask'],p['opacity'],w,h)
                    draw.append((p['layer'],id,cmd))
                draw.sort(key=lambda x:(x[0],x[1]))
                out.write(words(len(draw)))
                for _,_,cmd in draw:out.write(words(*cmd))
        output.hardlink_to(path)
    return w,h,duration

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('document',type=Path);p.add_argument('output',type=Path)
    a=p.parse_args();print(compile_rig(load(a.document),a.output))
