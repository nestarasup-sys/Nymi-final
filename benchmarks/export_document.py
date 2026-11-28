"""Export a synthetic Nymi v1 document with the chosen NMP1 backend and validation."""
import argparse
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
sys.path.insert(0,str(Path(__file__).resolve().parents[1]/'contracts'))
from document import compile_document, load


def export(document, renderer, backend, output):
    output=Path(output)
    if output.exists(): raise FileExistsError('output exists')
    ffmpeg,ffprobe=shutil.which('ffmpeg'),shutil.which('ffprobe')
    if not ffmpeg or not ffprobe: raise RuntimeError('FFmpeg and ffprobe required')
    start=time.perf_counter()
    with tempfile.TemporaryDirectory(prefix='.nymi-doc-export-',dir=output.parent) as folder:
        tmp=Path(folder); plan=tmp/'scene.nmp'; candidate=tmp/'video.mp4'
        width,height,frames=compile_document(load(document),plan)
        if width%2 or height%2: raise ValueError('yuv420p requires even canvas')
        command=[str(Path(renderer).resolve())]
        if backend!='cpp':command.append('--'+backend)
        command.append(str(plan))
        with subprocess.Popen(command,stdout=subprocess.PIPE) as renderer_process:
            try:
                ff=[ffmpeg,'-hide_banner','-loglevel','error','-nostdin','-n','-f','rawvideo','-pix_fmt','rgba',
                    '-s',f'{width}x{height}','-r','30','-i','pipe:0','-f','lavfi','-i',f'sine=frequency=440:sample_rate=48000:duration={frames/30:.9f}',
                    '-af',f'atrim=end_sample={frames*1600}','-c:v','libx264','-preset','veryfast','-crf','18','-threads:v','2','-pix_fmt','yuv420p',
                    '-c:a','aac','-ac','2','-b:a','192k',str(candidate)]
                try: subprocess.run(ff,stdin=renderer_process.stdout,check=True,timeout=180)
                finally:renderer_process.stdout.close()
                if renderer_process.wait(timeout=5):raise RuntimeError('renderer failed')
            finally:
                if renderer_process.poll() is None:renderer_process.kill();renderer_process.wait()
        probe=json.loads(subprocess.check_output([ffprobe,'-v','error','-count_frames','-show_streams','-of','json',str(candidate)],timeout=60))
        v=next(s for s in probe['streams'] if s['codec_type']=='video'); a=next(s for s in probe['streams'] if s['codec_type']=='audio')
        if not (v['codec_name']=='h264' and v['width']==width and v['height']==height and v['avg_frame_rate']=='30/1' and int(v['nb_read_frames'])==frames
                and abs(float(v['duration'])-frames/30)<=1/30 and a['codec_name']=='aac' and a['sample_rate']=='48000' and a['channels']==2
                and abs(float(a['duration'])-frames/30)<=.05):raise RuntimeError('output validation failed')
        with candidate.open('rb') as file: sha=hashlib.file_digest(file,'sha256').hexdigest()
        output.hardlink_to(candidate)
        return {'scope':'synthetic versioned document with test tone, no legacy project','backend':backend,'size':[width,height],'frames':frames,
                'elapsed_seconds':round(time.perf_counter()-start,4),'sha256':sha,'bytes':output.stat().st_size}


def main():
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--document',type=Path,required=True);p.add_argument('--renderer',type=Path,required=True)
    p.add_argument('--backend',choices=['cpp','cpu','gpu'],default='cpp');p.add_argument('--output',type=Path,required=True);a=p.parse_args()
    print(json.dumps(export(a.document,a.renderer,a.backend,a.output),indent=2))
if __name__=='__main__':main()
