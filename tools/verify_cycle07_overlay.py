"""Check actual overlapping video preview/export and interval boundaries."""
import json
import subprocess
import sys
from pathlib import Path
cli, ff, base, overlay = sys.argv[1:]
def run(args):
    return subprocess.check_output(args, timeout=120)
def preview(project, f):
    return run([cli, "av-preview", project, ff, str(f)])
def patch(data, x=740, y=200, w=260, h=140):
    return b"".join(data[(j*1920+x)*4:(j*1920+x+w)*4] for j in range(y,y+h))
def mean_error(a,b):
    return sum(abs(x-y) for x,y in zip(a,b))/len(a)
for f in [14,45]:
    assert patch(preview(base,f)) == patch(preview(overlay,f)), f
expected = patch(preview(overlay,30))
difference = mean_error(expected,patch(preview(base,30)))
assert difference > 5, difference
decoded = run([ff,"-v","error","-ss","1","-i","overlay.mp4","-frames:v","1","-pix_fmt","rgba","-f","rawvideo","pipe:1"])
assert len(decoded)==1920*1080*4
error=mean_error(expected,patch(decoded))
assert error<20,error
Path("overlay-validation.json").write_text(json.dumps({"previewDifference":difference,"previewVsEncodedMeanByteError":error,"interval":[15,45],"fps":30},indent=2),encoding="utf-8")
