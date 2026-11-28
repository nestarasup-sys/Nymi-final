"""Paired old/new algorithms in one executable and runner; no language attribution."""
import argparse,json,statistics,tempfile
from pathlib import Path
from stress_compare import measure,fixture,SCENARIOS

def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--rust',type=Path,required=True)
    p.add_argument('--scenario',choices=SCENARIOS,default='1080p');p.add_argument('--gpu',action='store_true')
    p.add_argument('--require-physical',action='store_true');p.add_argument('--runs',type=int,default=5,choices=range(1,6));a=p.parse_args()
    if a.require_physical and not a.gpu:p.error('--require-physical needs --gpu')
    w,h,n,s=SCENARIOS[a.scenario];modes=['--gpu-naive','--gpu'] if a.gpu else ['--cpu-full-buffer','--cpu']
    with tempfile.TemporaryDirectory() as d:
        plan=Path(d)/'scene.nmp';fixture(plan,w,h,n,s);oracle=None;rows={m:[] for m in modes}
        for i in range(a.runs):
            for m in (modes if i%2==0 else modes[::-1]):
                r=measure([str(a.rust.resolve()),m],plan,w*h*n*4)
                if a.require_physical and not any(t in r['diagnostics'] for t in ('type=DiscreteGpu','type=IntegratedGpu')):
                    raise RuntimeError('physical adapter not verified')
                if oracle is None:oracle=r['sha256']
                if oracle!=r['sha256']:raise RuntimeError('pixel mismatch')
                rows[m].append(r)
        print(json.dumps({'scope':'paired algorithm comparison, same runner, same input; process startup, raster, readback, pipe and hash included; not legacy workload',
            'scenario':a.scenario,'sha256':oracle,'results':{m:{'median_seconds':statistics.median(r['seconds'] for r in v),'samples':v} for m,v in rows.items()}},indent=2))
if __name__=='__main__':main()
