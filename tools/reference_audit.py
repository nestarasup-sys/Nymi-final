"""Read-only ZIP audit. Public output is aggregate only, never matched text or paths."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import stat
import zipfile

PATTERNS = {
    'private_key': r'-----BEGIN (?:[A-Z0-9 ]+ )?PRIVATE KEY-----',
    'service_token': r'\b(?:gh[pousr]_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{40,}|AKIA[A-Z0-9]{16}|sk-(?:proj-)?[A-Za-z0-9_-]{32,}|AIza[A-Za-z0-9_-]{35})\b',
    'local_profile': r'(?i)(?:[A-Z]:[\\/]+Users[\\/]+[^\\/\s"<>]+|/home/[^/\s"<>]+|/Users/[^/\s"<>]+)',
    'email_like': r'\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b',
    'url_userinfo': r'(?i)https?://[^\s/@"<>]+:[^\s/@"<>]+@',
}
MEDIA = {'.png', '.jpg', '.jpeg', '.gif', '.ico', '.webp', '.gz', '.mp4', '.wav', '.ttf', '.woff', '.woff2'}


def audit(path):
    with open(path, 'rb') as source:
        digest = hashlib.file_digest(source, 'sha256').hexdigest()
    counts, hits, licenses, groups = Counter(), Counter(), Counter(), Counter()
    seen = set()
    total = 0
    with zipfile.ZipFile(path) as z:
        infos = z.infolist()
        if len(infos) > 10000 or sum(i.file_size for i in infos) > 512 * 1024**2:
            raise ValueError('Archive exceeds audit limits')
        for i in infos:
            n = i.filename
            p = PurePosixPath(n)
            folded = n.rstrip('/').casefold()
            if (not n or '\\' in n or p.is_absolute() or '..' in p.parts
                    or any(':' in part for part in p.parts) or folded in seen
                    or stat.S_ISLNK(i.external_attr >> 16) or i.flag_bits & 1):
                raise ValueError('Unsafe or duplicate archive entry')
            seen.add(folded)
        for i in infos:
            if i.is_dir():
                continue
            counts['files'] += 1
            total += i.file_size
            data = z.read(i)  # verifies CRC
            p = PurePosixPath(i.filename)
            relative = p.parts[1:]
            top = relative[0] if len(relative) > 1 else '(root)'
            groups[top if top in {'src', 'electron', 'native', 'docs', 'tests', 'scripts', 'resources', '.github', '(root)'} else 'other'] += 1
            if p.suffix.lower() in MEDIA:
                counts['media_or_compressed'] += 1
            if p.suffix.lower() == '.log':
                counts['logs'] += 1
            try:
                content = data.decode('utf-8')
            except UnicodeDecodeError:
                counts['non_utf8'] += 1
                continue
            counts['utf8'] += 1
            for key, regex in PATTERNS.items():
                if re.search(regex, content):
                    hits[key] += 1
            if relative == ('package-lock.json',):
                for name, pkg in json.loads(content).get('packages', {}).items():
                    if name:
                        licenses[str(pkg.get('license', 'missing'))] += 1
    return {'sha256': digest, 'archive_entries': len(infos), 'bytes_uncompressed': total,
            'counts': dict(sorted(counts.items())), 'groups': dict(sorted(groups.items())),
            'files_matching_heuristic': {k: hits[k] for k in PATTERNS},
            'lockfile_license_metadata': dict(sorted(licenses.items())),
            'crc': 'passed', 'publication_clearance': False}


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('archive', type=Path)
    args = parser.parse_args()
    print(json.dumps(audit(args.archive), indent=2, sort_keys=True))
