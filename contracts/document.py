"""Experimental versioned scene document -> backend-independent NMP1 draw plan."""
import argparse
from bisect import bisect_right
import json
from pathlib import Path
import tempfile
from scene_plan import words, lerp


def require_keys(value, keys):
    if not isinstance(value, dict) or set(value) != set(keys.split()):
        raise ValueError('unexpected or missing fields: '+keys)


def integer(value, low, high):
    if type(value) is not int or not low <= value <= high:
        raise ValueError('integer outside bounds')
    return value


def unique_object(pairs):
    result = {}
    for key, value in pairs:
        if key in result:
            raise ValueError('duplicate JSON key')
        result[key] = value
    return result


def load(path):
    p=Path(path)
    if p.stat().st_size > 32*1024*1024:
        raise ValueError('document too large')
    return json.loads(p.read_text(encoding='utf-8'), object_pairs_hook=unique_object)


def identifier(value):
    if not isinstance(value,str) or not 1<=len(value)<=80 or not all(c.isascii() and (c.isalnum() or c in '-_') for c in value):
        raise ValueError('invalid identifier')
    return value


def compile_document(doc, output):
    require_keys(doc,'version width height durationFrames background textureWidth textureHeight textures entities')
    integer(doc['version'],1,1)
    w=integer(doc['width'],1,4096); h=integer(doc['height'],1,4096)
    duration=integer(doc['durationFrames'],1,600)
    bg=integer(doc['background'],0,0xffffffff)
    tw=integer(doc['textureWidth'],1,512); th=integer(doc['textureHeight'],1,512)
    textures=doc['textures']; entities=doc['entities']
    if not isinstance(textures,list) or not 1<=len(textures)<=64 or tw*th*len(textures)>4_194_304:
        raise ValueError('texture budget')
    if not isinstance(entities,list) or len(entities)>10000:
        raise ValueError('entity budget')
    indices={}
    for i,t in enumerate(textures):
        require_keys(t,'id pixels'); name=identifier(t['id'])
        if name in indices or not isinstance(t['pixels'],list) or len(t['pixels'])!=tw*th:
            raise ValueError('texture duplicate or size')
        indices[name]=i
        for pixel in t['pixels']: integer(pixel,0,0xffffffff)
    validated=[]; seen=set()
    for e in entities:
        require_keys(e,'id texture layer start end keyframes'); name=identifier(e['id'])
        tex=identifier(e['texture'])
        if name in seen or tex not in indices: raise ValueError('duplicate entity or missing texture')
        seen.add(name)
        start=integer(e['start'],0,duration-1); end=integer(e['end'],start+1,duration)
        layer=integer(e['layer'],-32768,32768)
        keys=e['keyframes']; times=[]
        if not isinstance(keys,list) or not 1<=len(keys)<=600: raise ValueError('keyframe count')
        for k in keys:
            if not isinstance(k,list) or len(k)!=6: raise ValueError('keyframe fields')
            times.append(integer(k[0],start,end-1))
            integer(k[1],-32768,32768); integer(k[2],-32768,32768)
            integer(k[3],1,16384); integer(k[4],1,16384); integer(k[5],0,1)
        if times[0]!=start or any(a>=b for a,b in zip(times,times[1:])): raise ValueError('keyframes not strictly ordered from start')
        validated.append((layer,name,start,end,indices[tex],times,keys))
    validated.sort(key=lambda e:(e[0],e[1]))
    output=Path(output)
    # Generate in same directory; exclusive hardlink publication prevents overwrite races.
    with tempfile.TemporaryDirectory(prefix='.nymi-plan-',dir=output.parent) as temp:
        candidate=Path(temp)/'plan.nmp'
        with candidate.open('wb') as stream:
            stream.write(words(0x31504d4e,w,h,duration,tw,th,len(textures),bg))
            for t in textures: stream.write(words(*t['pixels']))
            for frame in range(duration):
                active=[]
                for _,_,start,end,tex,times,keys in validated:
                    if not start<=frame<end: continue
                    i=bisect_right(times,frame)-1; a=keys[i]
                    if i+1<len(keys):
                        b=keys[i+1]; rect=[lerp(a[j],b[j],frame,a[0],b[0]) for j in range(1,5)]
                    else: rect=a[1:5]
                    active.append((*rect,tex,a[5]))
                if len(active)>256: raise ValueError('active sprite budget exceeded')
                stream.write(words(len(active)))
                for sprite in active: stream.write(words(*sprite))
        output.hardlink_to(candidate)
    return w,h,duration


def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('document',type=Path);p.add_argument('output',type=Path)
    a=p.parse_args(); print(compile_document(load(a.document),a.output))

if __name__=='__main__': main()
