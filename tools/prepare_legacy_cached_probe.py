"""Patch ONLY an isolated extracted legacy tree for a cached-atlas 6000-frame diagnostic.
Not a production Turbo baseline: no fresh motion preparation, silent profile, 2 workers.
"""
import argparse, hashlib, json
from pathlib import Path

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('root',type=Path);a=p.parse_args()
    root=a.root.resolve()
    if (root/'reference').exists() or (root/'.git').exists() or (root/'ARCHIVE-INFO.txt').is_file() is False:
        raise ValueError('expected disposable extracted snapshot without git')
    changes=[]
    for rel,old,new in [
      ('tests/editor-v6/editorV6StressProjects.test.ts',
       '  silent120: { durationFrames: 3600, characterBlocks: 12, speechBlocks: 0, thoughtBlocks: 0, backgroundBlocks: 4 },',
       '  silent120: { durationFrames: 3600, characterBlocks: 12, speechBlocks: 0, thoughtBlocks: 0, backgroundBlocks: 4 },\n  silent200cached: { durationFrames: 6000, characterBlocks: 20, speechBlocks: 0, thoughtBlocks: 0, backgroundBlocks: 6 },'),
      ('electron/domains/editorV6/exportMotionPreparation.ts','ignoreExistingMotions: true,','ignoreExistingMotions: process.env.NYMI_CACHED_ATLAS_DIAGNOSTIC !== "1",')
    ]:
        f=root/rel;data=f.read_bytes();s=data.decode('utf-8')
        old=old.replace('\n','\r\n') if '\r\n' in s else old
        new=new.replace('\n','\r\n') if '\r\n' in s else new
        if s.count(old)!=1:raise ValueError('patch anchor mismatch '+rel)
        out=s.replace(old,new).encode('utf-8');f.write_bytes(out)
        changes.append({'path':rel,'before':hashlib.sha256(data).hexdigest(),'after':hashlib.sha256(out).hexdigest()})
    print(json.dumps({'scope':'isolated cached-atlas diagnostic, not production baseline','changes':changes},indent=2))
if __name__=='__main__':main()
