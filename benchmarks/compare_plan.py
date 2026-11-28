"""Byte-for-byte parity and wall-time samples for the same NMP1 fixture."""
import argparse
import hashlib
import json
from pathlib import Path
import statistics
import subprocess
import tempfile
import time
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'contracts'))
from scene_plan import fixture

GOLDEN='fccaddc9e11e99baeb9f718cd878ccc6c43e9695dd175f53d32693324ca5bbd1'

def execute(command,plan):
    start=time.perf_counter()
    proc=subprocess.run([*command,str(plan)],capture_output=True,timeout=120,check=True)
    elapsed=time.perf_counter()-start
    return proc.stdout,elapsed,proc.stderr.decode(errors='replace').strip()

def main():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--cpp',type=Path,required=True)
    ap.add_argument('--rust',type=Path)
    ap.add_argument('--gpu',action='store_true')
    ap.add_argument('--runs',type=int,default=3,choices=range(1,6))
    args=ap.parse_args()
    engines={'cpp_cpu':[str(args.cpp.resolve())]}
    if args.rust: engines['rust_cpu']=[str(args.rust.resolve()),'--cpu']
    if args.gpu:
        if not args.rust: ap.error('--gpu requires --rust')
        engines['wgpu']=[str(args.rust.resolve()),'--gpu']
    with tempfile.TemporaryDirectory() as directory:
        plan=Path(directory)/'fixture.nmp';fixture(plan)
        golden,_,_=execute(engines['cpp_cpu'],plan)
        if len(golden)!=320*180*4*12 or hashlib.sha256(golden).hexdigest()!=GOLDEN:
            raise RuntimeError('C++ oracle changed')
        results={name:{'seconds':[],'diagnostics':''} for name in engines}
        for i in range(args.runs):
            order=list(engines.items())
            if i%2: order.reverse()
            for name,command in order:
                pixels,elapsed,diagnostics=execute(command,plan)
                if pixels!=golden: raise RuntimeError(name+' pixel mismatch')
                results[name]['seconds'].append(round(elapsed,6))
                results[name]['diagnostics']=diagnostics
        for name,command in engines.items():
            bad=Path(directory)/'truncated.nmp';bad.write_bytes(plan.read_bytes()[:-1])
            if subprocess.run([*command,str(bad)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=120).returncode==0:
                raise RuntimeError(name+' accepted truncated input')
            bad.write_bytes(plan.read_bytes()+b'x')
            if subprocess.run([*command,str(bad)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=120).returncode==0:
                raise RuntimeError(name+' accepted trailing bytes')
            results[name]['median_seconds']=statistics.median(results[name]['seconds'])
            results[name]['malformed_inputs_rejected']=2
        print(json.dumps({'scope':'synthetic 320x180 12 frames, end-to-end process startup + raster + readback + stdout; not a GPU throughput or legacy benchmark','sha256':GOLDEN,'bytes':len(golden),'engines':results},indent=2))
if __name__=='__main__': main()
