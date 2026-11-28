"""Bounded streaming NMP1 comparison, with Linux process peak RSS if GNU time is available."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import statistics
import subprocess
import sys
import tempfile
import threading
import time
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'contracts'))
from scene_plan import fixture

SCENARIOS={'1080p':(1920,1080,60,48),'4k':(3840,2160,12,96)}


def measure(command,plan,expected_bytes):
    with tempfile.TemporaryDirectory() as d, tempfile.TemporaryFile() as err:
        mem=Path(d)/'rss.txt'; gnu_time=Path('/usr/bin/time')
        use_rss=sys.platform.startswith('linux') and gnu_time.is_file()
        cmd=[*command,str(plan)]
        if use_rss:cmd=[str(gnu_time),'-f','%M','-o',str(mem),*cmd]
        start=time.perf_counter(); digest=hashlib.sha256();size=0; timed_out=threading.Event()
        with subprocess.Popen(cmd,stdout=subprocess.PIPE,stderr=err,start_new_session=(os.name=='posix')) as p:
            def terminate():
                timed_out.set()
                try:
                    if os.name=='posix':os.killpg(p.pid,signal.SIGKILL)
                    else:p.kill()
                except ProcessLookupError:pass
            timer=threading.Timer(180,terminate);timer.start()
            try:
                while chunk:=p.stdout.read(1024*1024):
                    size+=len(chunk)
                    if size>expected_bytes:terminate();raise RuntimeError('renderer emitted extra bytes')
                    digest.update(chunk)
                status=p.wait()
            finally:
                timer.cancel();p.stdout.close()
                if p.poll() is None:terminate();p.wait()
        elapsed=time.perf_counter()-start
        err.seek(0); diagnostic=err.read(16384).decode(errors='replace').strip()
        if timed_out.is_set() or status or size!=expected_bytes:raise RuntimeError(f'backend failed: status={status}, bytes={size}, timed_out={timed_out.is_set()}, {diagnostic}')
        rss=int(mem.read_text().strip()) if use_rss else None
        return {'seconds':round(elapsed,6),'peak_rss_kib':rss,'sha256':digest.hexdigest(),'diagnostics':diagnostic}


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--cpp',type=Path,required=True);p.add_argument('--rust',type=Path)
    p.add_argument('--gpu',action='store_true');p.add_argument('--require-physical',action='store_true');p.add_argument('--scenario',choices=SCENARIOS,default='1080p')
    p.add_argument('--runs',type=int,choices=range(1,6),default=3);a=p.parse_args()
    if (a.gpu and not a.rust) or (a.require_physical and not a.gpu):p.error('GPU requires Rust, physical requires GPU')
    engines={'cpp_cpu':[str(a.cpp.resolve())]}
    if a.rust:engines['rust_cpu']=[str(a.rust.resolve()),'--cpu']
    if a.gpu:engines['wgpu']=[str(a.rust.resolve()),'--gpu']
    w,h,f,s=SCENARIOS[a.scenario];expected=w*h*f*4
    with tempfile.TemporaryDirectory() as directory:
        plan=Path(directory)/'fixture.nmp';fixture(plan,w,h,f,s)
        results={name:[] for name in engines};oracle=None
        for i in range(a.runs):
            order=list(engines.items());order=order if i%2==0 else order[::-1]
            for name,cmd in order:
                row=measure(cmd,plan,expected)
                if name=='wgpu' and a.require_physical and not any(t in row['diagnostics'] for t in ('type=DiscreteGpu','type=IntegratedGpu')):
                    raise RuntimeError('physical GPU not confirmed; aborting hardware report')
                if oracle is None:oracle=row['sha256']
                if row['sha256']!=oracle:raise RuntimeError(name+' mismatch')
                results[name].append(row)
        print(json.dumps({'scope':'synthetic RGBA streaming incl startup/readback/pipe/hash; RSS renderer process only on Linux; not legacy or codec benchmark',
                          'scenario':a.scenario,'width':w,'height':h,'frames':f,'sprites_max':s,'bytes_per_run':expected,'sha256':oracle,
                          'engines':{name:{'median_seconds':statistics.median(r['seconds'] for r in rows),'samples':rows} for name,rows in results.items()}},indent=2))
if __name__=='__main__':main()
