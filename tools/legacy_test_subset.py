"""Repeat the cycle 01 domain test selection on an isolated legacy checkout."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

PREFIXES=('character-','body-joint','pose-','face-','hair-','wardrobe-','studio-','editor-v6-','atomic-','asset-manifest','serialized-','model-','portable-expression','customizer-')

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('root',type=Path);p.add_argument('--report',type=Path,required=True);a=p.parse_args()
    root=a.root.resolve()
    tests=sorted(str(x.relative_to(root)) for x in (root/'tests').glob('*.test.mjs') if x.name.startswith(PREFIXES))
    if not tests: raise ValueError('no domain tests')
    with tempfile.TemporaryFile() as log:
        result=subprocess.run(['node','--experimental-strip-types','--import','./scripts/testing/register-typescript-extensions.mjs','--test','--test-concurrency=4',*tests],cwd=root,stdout=log,stderr=subprocess.STDOUT,timeout=480)
        log.seek(0); raw=log.read().decode(errors='replace')
    stats={k:int(v) for k,v in re.findall(r'^# (tests|pass|fail|cancelled|skipped|todo) (\d+)',raw,re.M)}
    # TAP names are test declarations, not assertion payloads or private paths.
    failures=[]
    for line in raw.splitlines():
        m=re.match(r'^not ok \d+ - (.+):'selected domain tests, no desktop runtime', 'node':subprocess.check_output(['node','--version'],text=True).strip(),'selected_files':len(tests),'returncode':result.returncode,'stats':stats,'module_not_found_mentions':raw.count('Error [ERR_MODULE_NOT_FOUND]')}
    a.report.write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
    print(json.dumps(report,indent=2))
    return result.returncode if stats else 1

if __name__=='__main__':sys.exit(main())
,line)
        if m:
            name=m.group(1)
            if re.fullmatch(r"[\w\s.,:()/'-]{1,180}",name) and '/' not in name and '\\' not in name:
                failures.append(name)
            else:
                failures.append('[name withheld]')
    report={'failed_test_names':failures,'scope':'selected domain tests, no desktop runtime', 'node':subprocess.check_output(['node','--version'],text=True).strip(),'selected_files':len(tests),'returncode':result.returncode,'stats':stats,'module_not_found_mentions':raw.count('Error [ERR_MODULE_NOT_FOUND]')}
    a.report.write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
    print(json.dumps(report,indent=2))
    return result.returncode if stats else 1

if __name__=='__main__':sys.exit(main())
