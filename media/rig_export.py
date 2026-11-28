"""Decode video and audio, composite NMP2 and publish a validated candidate."""
import argparse, hashlib, json, shutil, struct, subprocess, tempfile, time
from pathlib import Path

ENCODERS=('libx264','libopenh264','h264_nvenc','h264_qsv','h264_amf')
def media_tools():
    f,p=shutil.which('ffmpeg'),shutil.which('ffprobe')
    if not f or not p:raise RuntimeError('FFmpeg and ffprobe required')
    return f,p

def video_filter(w,h,n,start):
    return (f'[1:v]fps=30,trim=start_frame={start}:end_frame={start+n},setpts=PTS-STARTPTS,scale={w}:{h},setsar=1,format=rgba[bg];'
            '[0:v]format=rgba[rig];[bg][rig]overlay=alpha=premultiplied:format=rgb:shortest=1,format=rgba[video]')

def preview_frame(plan,renderer,source,frame,start=0):
    """One frame, same pre-encode video graph and same renderer as CPU export."""
    with Path(plan).open('rb') as f:magic,w,h,n,*_=struct.unpack('<8I',f.read(32))
    if magic!=0x32504d4e or not 1<=w<=4096 or not 1<=h<=4096 or not 0<=frame<n<=600 or not 0<=start<=1_000_000:
        raise ValueError('preview limits')
    ffmpeg,_=media_tools()
    raw=subprocess.check_output([str(Path(renderer).resolve()),'--rig-frame',str(Path(plan).resolve()),str(frame)],timeout=15)
    if len(raw)!=w*h*4:raise RuntimeError('rig frame size')
    result=subprocess.run([ffmpeg,'-hide_banner','-loglevel','error','-nostdin','-filter_complex_threads','1',
        '-f','rawvideo','-pix_fmt','rgba','-s',f'{w}x{h}','-r','30','-i','pipe:0','-i',str(Path(source).resolve()),
        '-filter_complex',video_filter(w,h,1,start+frame),'-map','[video]','-frames:v','1','-pix_fmt','rgba','-f','rawvideo','pipe:1'],
        input=raw,capture_output=True,check=True,timeout=30).stdout
    if len(result)!=w*h*4:raise RuntimeError('composited frame size')
    return result

def export(plan,renderer,source,voice,output,backend='cpu',encoder='libx264',start=0,cancel=None):
    output=Path(output);cancel=Path(cancel) if cancel else None
    if output.exists():raise FileExistsError('output exists')
    if type(start)!=int or not 0<=start<=1_000_000:raise ValueError('start frame')
    if backend not in ('cpu','gpu') or encoder not in ENCODERS:raise ValueError('backend/encoder')
    if cancel and cancel.exists():raise RuntimeError('cancelled')
    with Path(plan).open('rb') as f:magic,w,h,n,*_=struct.unpack('<8I',f.read(32))
    if magic!=0x32504d4e or not 1<=w<=4096 or not 1<=h<=4096 or not 1<=n<=600 or w%2 or h%2:raise ValueError('plan header')
    ffmpeg,ffprobe=media_tools();t0=time.perf_counter()
    length=n*1600
    filters=(video_filter(w,h,n,start)+';'+
             f'[1:a]aresample=48000,aformat=channel_layouts=stereo,atrim=start_sample={start*1600}:end_sample={(start+n)*1600},asetpts=PTS-STARTPTS,apad,atrim=end_sample={length}[a];'
             f'[2:a]aresample=48000,aformat=channel_layouts=stereo,asetpts=PTS-STARTPTS,apad,atrim=end_sample={length}[b];'
             f'[a][b]amix=inputs=2:weights=0.7 0.3:normalize=0,atrim=end_sample={length}[audio]')
    with tempfile.TemporaryDirectory(prefix='.nymi-media-',dir=output.parent) as temp:
        candidate=Path(temp)/'video.mp4'
        with tempfile.TemporaryFile() as diag,tempfile.TemporaryFile() as progress:
            r=subprocess.Popen([str(Path(renderer).resolve()),'--rig' if backend=='cpu' else '--rig-gpu',str(Path(plan).resolve())],stdout=subprocess.PIPE,stderr=diag)
            enc=None
            try:
                args=[ffmpeg,'-hide_banner','-loglevel','error','-nostdin','-n','-filter_complex_threads','1',
                      '-f','rawvideo','-pix_fmt','rgba','-s',f'{w}x{h}','-r','30','-i','pipe:0',
                      '-threads','1','-i',str(Path(source).resolve()),'-threads','1','-i',str(Path(voice).resolve()),'-filter_complex',filters,
                      '-map','[video]','-map','[audio]','-c:v',encoder,'-pix_fmt','yuv420p',
                      '-c:a','aac','-b:a','192k','-threads:a','1','-fflags','+bitexact','-flags:v','+bitexact','-flags:a','+bitexact','-video_track_timescale','30000','-progress','pipe:2']
                args+=['-preset','veryfast','-crf','18','-threads:v','1','-x264-params','threads=1:lookahead-threads=1:sliced-threads=0:sync-lookahead=0'] if encoder=='libx264' else ['-b:v','12M']
                enc=subprocess.Popen(args+[str(candidate)],stdin=r.stdout,stdout=subprocess.DEVNULL,stderr=progress)
                r.stdout.close()
                while enc.poll() is None:
                    if cancel and cancel.exists():raise RuntimeError('cancelled')
                    if time.perf_counter()-t0>180:raise TimeoutError('media timeout')
                    time.sleep(.02)
                if enc.returncode!=0 or r.wait(timeout=5)!=0:raise RuntimeError('renderer or selected encoder failed; no fallback')
            finally:
                for child in (enc,r):
                    if child is not None and child.poll() is None:child.kill();child.wait()
                if r.stdout and not r.stdout.closed:r.stdout.close()
            progress.seek(0)
            if b'progress=end' not in progress.read():raise RuntimeError('missing completion event')
        def probe(*args):return json.loads(subprocess.check_output([ffprobe,'-v','error',*args,'-of','json',str(candidate)],timeout=60))
        streams=probe('-count_frames','-show_streams')['streams'];v=next(s for s in streams if s['codec_type']=='video');a=next(s for s in streams if s['codec_type']=='audio')
        if (v['width'],v['height'],v['avg_frame_rate'],int(v['nb_read_frames']))!=(w,h,'30/1',n) or a['sample_rate']!='48000' or a['channels']!=2:raise RuntimeError('media validation failed')
        if abs(float(v['duration'])-n/30)>1/30 or abs(float(a['duration'])-n/30)>.05:raise RuntimeError('duration mismatch')
        timestamps=probe('-select_streams','v:0','-show_frames','-show_entries','frame=best_effort_timestamp')['frames']
        if v['time_base']!='1/30000' or [int(f['best_effort_timestamp']) for f in timestamps]!=list(range(0,n*1000,1000)):raise RuntimeError('non-CFR timestamps')
        if cancel and cancel.exists():raise RuntimeError('cancelled')
        with candidate.open('rb') as stream:sha=hashlib.file_digest(stream,'sha256').hexdigest()
        output.hardlink_to(candidate)
    return {'backend':backend,'encoder':encoder,'frames':n,'pts_step':1000,'audio_rate':48000,'audio_channels':2,'source_start_frame':start,'elapsed_seconds':round(time.perf_counter()-t0,4),'bytes':output.stat().st_size,'sha256':sha}

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__)
    for name in ('plan','renderer','source','voice','output'):p.add_argument('--'+name,type=Path,required=True)
    p.add_argument('--backend',choices=['cpu','gpu'],default='cpu');p.add_argument('--encoder',choices=ENCODERS,default='libx264')
    p.add_argument('--start',type=int,default=0);p.add_argument('--cancel',type=Path)
    print(json.dumps(export(**vars(p.parse_args())),indent=2))
