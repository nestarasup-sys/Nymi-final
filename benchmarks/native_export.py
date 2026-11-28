"""Synthetic native CPU renderer -> raw RGBA pipe -> FFmpeg, with probe validation."""
import argparse
import json
from pathlib import Path
import shutil
import subprocess
import time
import tempfile


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--renderer', type=Path, required=True)
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--frames', type=int, default=60, choices=range(30, 601, 30))
    args = parser.parse_args()
    if args.output.exists():
        raise SystemExit('Refusing to overwrite an existing output')
    ffmpeg, ffprobe = shutil.which('ffmpeg'), shutil.which('ffprobe')
    if not ffmpeg or not ffprobe:
        raise SystemExit('FFmpeg and ffprobe required')
    duration = args.frames // 30
    started = time.perf_counter()
    with tempfile.TemporaryDirectory(prefix='.nymi-export-', dir=args.output.parent) as folder:
        run(args, ffmpeg, ffprobe, duration, Path(folder) / 'candidate.mp4', started)


def run(args, ffmpeg, ffprobe, duration, temporary, started):
    renderer = subprocess.Popen([str(args.renderer.resolve()), str(args.frames)], stdout=subprocess.PIPE)
    try:
        command = [ffmpeg, '-hide_banner', '-loglevel', 'error', '-nostdin', '-n',
                   '-f', 'rawvideo', '-pix_fmt', 'rgba', '-s', '1920x1080', '-r', '30', '-i', 'pipe:0',
                   '-f', 'lavfi', '-i', f'sine=frequency=440:sample_rate=48000:duration={duration}',
                   '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '18', '-threads:v', '2', '-pix_fmt', 'yuv420p',
                   '-c:a', 'aac', '-ac', '2', '-b:a', '192k', str(temporary)]
        try:
            subprocess.run(command, stdin=renderer.stdout, check=True, timeout=180)
        finally:
            renderer.stdout.close()
        if renderer.wait(timeout=5):
            raise RuntimeError('Renderer failed')
        encode_seconds = time.perf_counter() - started
        probe = json.loads(subprocess.check_output([ffprobe, '-v', 'error', '-count_frames', '-show_streams', '-of', 'json', str(temporary)], timeout=60))
        video = next(s for s in probe['streams'] if s['codec_type'] == 'video')
        audio = next(s for s in probe['streams'] if s['codec_type'] == 'audio')
        if not (video['codec_name'] == 'h264' and video['width'] == 1920 and video['height'] == 1080 and
                video['avg_frame_rate'] == '30/1' and int(video['nb_read_frames']) == args.frames and
                abs(float(video['duration']) - duration) <= 1/30 and audio['codec_name'] == 'aac' and
                audio['sample_rate'] == '48000' and audio['channels'] == 2 and abs(float(audio['duration']) - duration) <= .05):
            raise RuntimeError('Output validation failed')
        # Exclusive publish: hard link fails if another process created the output.
        args.output.hardlink_to(temporary)
        print(json.dumps({'scope': 'synthetic native CPU render and encode only', 'frames': args.frames,
                          'sprites_per_frame': 48, 'resolution': [1920,1080], 'fps':30,
                          'render_encode_seconds': round(encode_seconds, 4),
                          'validated_seconds': round(time.perf_counter()-started, 4),
                          'output_bytes': args.output.stat().st_size}, indent=2))
    finally:
        if renderer.poll() is None:
            renderer.kill()
            renderer.wait()
        if renderer.stdout and not renderer.stdout.closed:
            renderer.stdout.close()


if __name__ == '__main__':
    main()
