"""Validate actual decoded audio and visual timing, not just container metadata."""
import json, subprocess, sys, math, array
from pathlib import Path
cli, ff, project = sys.argv[1:]
def run(args):
    return subprocess.check_output(args, timeout=120)
def frame(file, n, fps):
    return run([ff,"-v","error","-ss",str(n/fps),"-i",file,"-frames:v","1","-pix_fmt","rgba","-f","rawvideo","pipe:1"])
def patch(data, x, y, w, h):
    return b"".join(data[(j*1920+x)*4:(j*1920+x+w)*4] for j in range(y,y+h))
def diff(a,b):
    return sum(abs(x-y) for x,y in zip(a,b))/len(a)
results={}
for file, fps, count, report in [("out30.mp4",30,60,"report30.json"),("out24.mp4",24,48,"report24.json"),("range.mp4",30,30,"report-range.json")]:
    r=json.loads(Path(report).read_text(encoding="utf-8-sig"))
    assert r["frames"]==count and r["audio_samples"]==count*48000//fps
    audio=array.array("h",run([ff,"-v","error","-i",file,"-map","0:a:0","-f","s16le","-ac","2","-ar","48000","pipe:1"]))
    rms=math.sqrt(sum(x*x for x in audio)/len(audio))
    assert rms>100, (file,rms)
    assert abs(len(audio)//2-r["audio_samples"])<=2048, (file,len(audio))
    results[file]={"frames":count,"audioRms":rms,"decodedSamples":len(audio)//2,"wallMs":r["wall_ms"]}
a=frame("out30.mp4",0,30);b=frame("out30.mp4",30,30);c=frame("out30.mp4",59,30)
assert len(a)==len(b)==len(c)==1920*1080*4
region=(400,820,1100,160)
assert diff(patch(a,*region),patch(b,*region))>20
assert diff(patch(b,*region),patch(c,*region))>20
preview=run([cli,"av-preview",project,ff,"30"])
error=diff(patch(b,*region),patch(preview,*region))
assert error<12, error
results["caption"]={"previewVsH264MeanAbsoluteByteError":error,"visibleAtFrame30":True}
Path("av-validation.json").write_text(json.dumps(results,indent=2),encoding="utf8")
print(json.dumps(results,indent=2))
