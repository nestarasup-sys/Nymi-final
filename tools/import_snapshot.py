"""Prepare the pinned legacy source for Git; do not execute legacy code."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import tempfile
from prepare_reference import ARCHIVE, EXPECTED, ROOT, prepare

CREDENTIAL = re.compile(r'''(?ix)-----BEGIN\s+(?:[A-Z0-9 ]+\s+)?PRIVATE\s+KEY-----|\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,}|AKIA[A-Z0-9]{16}|ASIA[A-Z0-9]{16}|sk-(?:proj-)?[A-Za-z0-9_-]{32,}|AIza[A-Za-z0-9_-]{35}|xox[baprs]-[A-Za-z0-9-]{20,})\b|https?://[^\s/@"<>]+:[^\s/@"<>]+@|\b(?:password|passwd|api[_-]?key|client[_-]?secret|access[_-]?token|refresh[_-]?token|secret[_-]?key|authorization)\b["']?\s*[:=]\s*["'][^"'\r\n]{8,}["']''')
PROFILE = re.compile(r'(?i)(?:[A-Z]:[\\/]+Users[\\/]+[^\\/\s"<>]+|/home/[^/\s"<>]+|/Users/[^/\s"<>]+)')
BLOCKED_SUFFIXES = {'.pem','.key','.pfx','.p12','.kdbx','.sqlite','.sqlite3','.db','.log'}
BLOCKED_NAMES = {'.git','.ssh','.aws','.npmrc','.netrc','credentials.json','secrets.json','id_rsa','id_ed25519'}

def exclusion(name, data):
    p = PurePosixPath(name)
    if any(x.lower() in BLOCKED_NAMES or x.lower().startswith('.env') for x in p.parts) or p.suffix.lower() in BLOCKED_SUFFIXES:
        return 'sensitive filename or log'
    try:
        content = data.decode('utf-8')
    except UnicodeDecodeError:
        return None if p.suffix.lower() in {'.gif','.png','.ico','.gz'} else 'unreviewed binary'
    if CREDENTIAL.search(content):
        return 'possible credential or URL userinfo'
    if p.parts[0] == 'docs' and PROFILE.search(content):
        return 'local profile in documentation'
    return None

def import_snapshot(archive, manifest, dest, report, expected=EXPECTED):
    dest, report = Path(dest), Path(report)
    if dest.exists() or report.exists():
        raise FileExistsError('Destination or report already exists')
    with tempfile.TemporaryDirectory(prefix='nymi-reference-') as temp:
        original = Path(temp) / 'original'
        result = prepare(archive, manifest, original, expected)
        included, excluded = {}, {}
        for p in sorted(original.rglob('*')):
            if not p.is_file():
                continue
            name = p.relative_to(original).as_posix()
            data = p.read_bytes()
            reason = exclusion(name, data)
            if reason:
                excluded[name] = reason
            else:
                included[name] = hashlib.sha256(data).hexdigest()
        dest.mkdir(parents=True)
        for name in included:
            p = dest.joinpath(*PurePosixPath(name).parts)
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_bytes((original / name).read_bytes())
        result.update({'published_files': len(included), 'excluded_files': len(excluded), 'included_sha256': included, 'excluded': excluded})
        report.parent.mkdir(parents=True, exist_ok=True)
        report.write_text(json.dumps(result, indent=2, sort_keys=True)+'\n', encoding='utf-8')
    return {k:v for k,v in result.items() if k not in {'included_sha256','excluded'}}

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--archive', type=Path, default=ARCHIVE)
    ap.add_argument('--manifest', type=Path, default=ROOT/'reference/legacy/manifest.json')
    ap.add_argument('--dest', type=Path, default=ROOT/'reference/source')
    ap.add_argument('--report', type=Path, default=ROOT/'reference/source-manifest.json')
    a=ap.parse_args()
    manifest=json.loads(a.manifest.read_text(encoding='utf-8'))['files']
    print(json.dumps(import_snapshot(a.archive,manifest,a.dest,a.report),indent=2))

if __name__=='__main__':
    main()
