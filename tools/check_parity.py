"""Reject untraceable IDs and parity claims without verification evidence."""
import json,re
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
ALLOWED={'not_implemented','partial','investigate','implemented_unvalidated','validated','superseded_validated'}
def validate(matrix,index):
    if matrix['snapshot']!=index['reference']:raise ValueError('snapshot mismatch')
    sources=set(index['files']);ids=set()
    if len(sources)!=index['count']:raise ValueError('source index duplicate/count mismatch')
    for row in matrix['rows']:
        id=row['id']
        if not re.fullmatch(r'[A-Z]+-\d{3,}',id) or id in ids:raise ValueError('invalid/duplicate ID '+id)
        ids.add(id)
        if row['status'] not in ALLOWED or row['legacy_source'] not in sources:raise ValueError('unknown status/source '+id)
        if not row['capability'].strip() or not row['gate'].strip():raise ValueError('missing scope/gate '+id)
        if row['status'] in ('validated','superseded_validated'):
            proof=row.get('validation',{})
            if not all(proof.get(k) for k in ('test_id','run','commit','fixture','result','criteria')) or proof['result']!='pass':
                raise ValueError('unproven parity '+id)
            if row['status']=='superseded_validated' and not row.get('replacement_rationale'):
                raise ValueError('replacement rationale required '+id)
    return {s:sum(r['status']==s for r in matrix['rows']) for s in sorted(ALLOWED)}
if __name__=='__main__':
    base=ROOT/'docs/parity'
    print(json.dumps(validate(json.loads((base/'matrix.json').read_text(encoding='utf-8')),json.loads((base/'source-index.json').read_text(encoding='utf-8'))),indent=2))
