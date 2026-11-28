"""Synthetic FFmpeg harness smoke test; not an editor or GPU benchmark."""
import argparse
import json
import platform
import shutil
import statistics
import subprocess
import tempfile
import time
from pathlib import Path


def run(args):
    return subprocess.check_output(args, text=True, stderr=subprocess.PIPE, timeout=120)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--runs', type=int, default=3, choices=range(1, 11))
    parser.add_argument('--seconds', type=int, default=2, choices=range(1, 21))
    args = parser.parse_args()
    ffmpeg, ffprobe = shutil.which('ffmpeg'), shutil.which('ffprobe')
    if not ffmpeg or not ffprobe:
        raise SystemExit('FFmpeg and ffprobe are required on PATH')
    samples = []
    with tempfile.TemporaryDirectory(prefix='nymi-smoke-') as folder:
        for index in range(args.runs):
            path = Path(folder) / f'synthetic-{index}.mp4'
            command = [ffmpeg, '-hide_banner', '-loglevel', 'error', '-nostdin',
                       '-f', 'lavfi', '-i', f'testsrc2=size=1920x1080:rate=30:duration={args.seconds}',
                       '-f', 'lavfi', '-i', f'sine=frequency=440:sample_rate=48000:duration={args.seconds}',
                       '-c:v', 'libx264', '-preset', 'veryfast', '-crf', '18', '-threads:v', '2',
                       '-pix_fmt', 'yuv420p', '-c:a', 'aac', '-b:a', '192k', '-ac', '2', str(path)]
            start = time.perf_counter()
            run(command)
            encode_seconds = time.perf_counter() - start
            probe = json.loads(run([ffprobe, '-v', 'error', '-count_frames', '-show_streams', '-show_format', '-of', 'json', str(path)]))
            video = next(s for s in probe['streams'] if s['codec_type'] == 'video')
            audio = next(s for s in probe['streams'] if s['codec_type'] == 'audio')
            if not (video['codec_name'] == 'h264' and video['width'] == 1920 and video['height'] == 1080
                    and video['avg_frame_rate'] == '30/1' and int(video['nb_read_frames']) == args.seconds * 30
                    and audio['codec_name'] == 'aac' and audio['sample_rate'] == '48000' and audio['channels'] == 2
                    and abs(float(video['duration']) - args.seconds) <= 1/30
                    and abs(float(audio['duration']) - args.seconds) <= 0.05):
                raise RuntimeError('Synthetic media validation failed')
            samples.append({'encode_seconds': round(encode_seconds, 4), 'validated_seconds': round(time.perf_counter()-start, 4), 'frames': int(video['nb_read_frames'])})
    print(json.dumps({'scope': 'synthetic CPU media harness only', 'platform': platform.system(),
                      'ffmpeg': run([ffmpeg, '-version']).splitlines()[0], 'source_seconds': args.seconds,
                      'samples': samples, 'median_validated_seconds': statistics.median(s['validated_seconds'] for s in samples)}, indent=2))


if __name__ == '__main__':
    main()
