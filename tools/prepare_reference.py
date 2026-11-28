"""Verify the pinned Nymi legacy ZIP; optionally unpack it without executing anything."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import shutil
import stat
import zipfile

ROOT = Path(__file__).resolve().parents[1]
ARCHIVE = ROOT / 'docs/native-gacha-editor-v6-source-d7266a28-20261127.zip'
EXPECTED = '739dfced3cf9fcba0efeda1c4b081e4516b197ab2260db013d5fdf560fdcac5b'
PREFIX = 'Native-Gacha-Editor-V6'


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def git_blob(data):
    data = data.replace(b'\r\n', b'\n')
    return hashlib.sha1(b'blob ' + str(len(data)).encode() + b'\0' + data).hexdigest()


def prepare(archive, manifest, output=None, expected=EXPECTED):
    archive = Path(archive)
    if digest(archive) != expected:
        raise ValueError('Archive SHA-256 does not match pinned reference')
    files = {}
    seen = set()
    with zipfile.ZipFile(archive) as z:
        infos = z.infolist()
        if len(infos) > 10000 or sum(i.file_size for i in infos) > 512 * 1024**2:
            raise ValueError('Archive exceeds limits')
        for i in infos:
            name = i.filename
            parts = PurePosixPath(name).parts
            folded = name.rstrip('/').casefold()
            if (not parts or parts[0] != PREFIX or '\\' in name or '\x00' in name
                    or '..' in parts or any(':' in p or p.endswith(('.', ' ')) for p in parts)
                    or folded in seen or stat.S_ISLNK(i.external_attr >> 16) or i.flag_bits & 1):
                raise ValueError('Unsafe archive member')
            seen.add(folded)
            if not i.is_dir():
                if len(parts) < 2:
                    raise ValueError('Missing relative filename')
                files['/'.join(parts[1:])] = i
        if z.testzip() is not None:
            raise ValueError('Archive CRC failed')
        for name, sha in manifest.items():
            if name not in files or git_blob(z.read(files[name])) != sha:
                raise ValueError('Legacy reference hash mismatch: ' + name)
        if output is not None:
            output = Path(output)
            output.mkdir(parents=True, exist_ok=False)
            try:
                for name, info in files.items():
                    dest = output.joinpath(*PurePosixPath(name).parts)
                    dest.parent.mkdir(parents=True, exist_ok=True)
                    with z.open(info) as src, dest.open('xb') as dst:
                        shutil.copyfileobj(src, dst)
            except BaseException:
                shutil.rmtree(output)
                raise
    return {'sha256': expected, 'files': len(files),
            'bytes_uncompressed': sum(i.file_size for i in files.values()),
            'crc': 'passed', 'legacy_hashes_verified': len(manifest),
            'extracted': output is not None}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--archive', type=Path, default=ARCHIVE)
    parser.add_argument('--manifest', type=Path, default=ROOT / 'reference/legacy/manifest.json')
    parser.add_argument('--output', type=Path, help='New directory; omit for verification only')
    args = parser.parse_args()
    manifest = json.loads(args.manifest.read_text(encoding='utf-8'))['files']
    print(json.dumps(prepare(args.archive, manifest, args.output), indent=2))


if __name__ == '__main__':
    main()
