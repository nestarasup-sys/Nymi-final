"""Static coverage index of the immutable ZIP. Candidates are NOT verified controls."""
import argparse, hashlib, json, re, zipfile
from collections import Counter
from pathlib import Path
from prepare_reference import ARCHIVE,EXPECTED,PREFIX,digest

PATTERNS={
 'jsx_control':r'<(?:button|input|select|textarea|[A-Z]\w*(?:Button|Slider|Select|Input|Checkbox|Menu|Dialog|Modal|Panel|Workspace|Control))\b',
 'handler':r'\b(?:onClick|onChange|onKeyDown|onPointerDown|onContextMenu|onDoubleClick|onBlur|onWheel)\s*=',
 'condition':r'\b(?:disabled|hidden|aria-disabled|aria-expanded|aria-pressed|aria-selected)\s*=',
 'metadata':r'\b(?:min|max|step|defaultValue|defaultChecked|aria-label|title)\s*=',
 'keyboard':r'\b(?:keydown|keyup|KeyboardEvent|keyPressed|shortcut)\b',
 'ipc':r'\b(?:ipcMain\.handle|ipcRenderer\.invoke|contextBridge\.exposeInMainWorld)\b',
 'schema':r'\b(?:z\.object|schemaVersion|CREATE TABLE|migrationVersion)\b',
}
COMPILED={k:re.compile(v,re.I if k=='keyboard' else 0) for k,v in PATTERNS.items()}
SUFFIX={'.tsx','.ts','.js','.jsx','.mjs','.cjs','.rs','.cpp','.h','.hpp','.sql','.json','.css','.md'}
def scan(archive,expected=EXPECTED):
    if digest(Path(archive))!=expected:raise ValueError('snapshot digest mismatch')
    counts=Counter();entries=[]
    with zipfile.ZipFile(archive) as z:
        if z.testzip() is not None:raise ValueError('CRC mismatch')
        for item in sorted(z.infolist(),key=lambda x:x.filename):
            if item.is_dir():continue
            if not item.filename.startswith(PREFIX+'/'):raise ValueError('wrong root')
            path=item.filename[len(PREFIX)+1:]
            counts['archive_files']+=1
            if Path(path).suffix.lower() not in SUFFIX:continue
            try:s=z.read(item).decode('utf-8')
            except UnicodeDecodeError:continue
            counts['text_files_scanned']+=1
            # Avoid recording source text, paths inside source, labels or secrets.
            marks={k:[i for i,line in enumerate(s.splitlines(),1) if rx.search(line)] for k,rx in COMPILED.items()}
            marks={k:v for k,v in marks.items() if v}
            for k,v in marks.items():counts[k+'_candidate_lines']+=len(v)
            entries.append({'path':path,'sha256':hashlib.sha256(z.read(item)).hexdigest(),'lines':len(s.splitlines()),'candidate_lines':marks,'review':'unreviewed'})
    return {'snapshot_sha256':expected,'coverage':'lexical candidate lines only; comments/dynamic controls can cause false positives and negatives; never use counts as functional parity','counts':dict(counts),'files':entries}
if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--archive',type=Path,default=ARCHIVE);p.add_argument('--output',type=Path,required=True)
    a=p.parse_args();r=scan(a.archive)
    with a.output.open('x',encoding='utf-8') as f:json.dump(r,f,indent=2,ensure_ascii=False);f.write('\n')
    print(json.dumps(r['counts']))
