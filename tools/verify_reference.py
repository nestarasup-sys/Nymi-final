"""Verify the committed reference against the exact pinned ZIP, including Git EOL rules."""
import hashlib
import json
from pathlib import Path
import subprocess
import zipfile
from prepare_reference import ARCHIVE, EXPECTED, PREFIX, ROOT, digest

def git_blob(data):
    return hashlib.sha1(b'blob '+str(len(data)).encode()+b'\0'+data).hexdigest()

def main():
    if digest(ARCHIVE)!=EXPECTED: raise ValueError('ZIP changed')
    manifest=json.loads((ROOT/'reference/source-manifest.json').read_text(encoding='utf-8'))
    if manifest['sha256']!=EXPECTED: raise ValueError('manifest archive mismatch')
    expected=manifest['included_sha256']
    tree=subprocess.check_output(['git','ls-tree','-r','-z','HEAD','--','reference/source'],cwd=ROOT)
    actual={}
    for line in tree.split(b'\0'):
        if not line: continue
        meta,path=line.split(b'\t',1)
        mode,kind,sha=meta.decode().split()
        if kind!='blob' or mode not in ('100644','100755'): raise ValueError('unexpected reference entry')
        actual[path.decode().removeprefix('reference/source/')]=sha
    if set(actual)!=set(expected): raise ValueError('reference file list mismatch')
    normalized=0
    with zipfile.ZipFile(ARCHIVE) as z:
        if z.testzip() is not None: raise ValueError('CRC failed')
        for name,sha in expected.items():
            data=z.read(PREFIX+'/'+name)
            if hashlib.sha256(data).hexdigest()!=sha: raise ValueError('manifest hash mismatch: '+name)
            if git_blob(data)==actual[name]: continue
            try: data.decode('utf-8')
            except UnicodeDecodeError: raise ValueError('binary blob mismatch: '+name)
            if git_blob(data.replace(b'\r\n',b'\n'))!=actual[name]: raise ValueError('blob mismatch: '+name)
            normalized+=1
    print(json.dumps({'verified_files':len(expected),'git_lf_normalized':normalized,'zip_sha256':EXPECTED},indent=2))

if __name__=='__main__': main()
