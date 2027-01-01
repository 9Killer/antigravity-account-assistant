"""Build a portable ZIP from an explicit list of public files."""
from pathlib import Path
import hashlib
import plistlib
import sys
import zipfile

root = Path(__file__).resolve().parents[1]
platform, binary = sys.argv[1:]
if platform not in ('windows', 'linux'):
    raise SystemExit('expected windows or linux')
version = plistlib.loads((root / 'src/Info.plist').read_bytes())['CFBundleShortVersionString']
name = 'agydesk.exe' if platform == 'windows' else 'agydesk'
archive = root / 'build' / f'AgyDesk-{version}-{platform}-x86_64.zip'
archive.parent.mkdir(exist_ok=True)
path = Path(binary)
with path.open('rb') as stream:
    if not stream.read(4).startswith(b'MZ' if platform == 'windows' else b'\x7fELF'):
        raise SystemExit('wrong executable format')
with zipfile.ZipFile(archive, 'w', compression=zipfile.ZIP_DEFLATED) as z:
    z.write(path, name)
    for notice in ('LICENSE','THIRD_PARTY_NOTICES.md'):
        z.write(root / notice, notice)
    for notice in ('inter-OFL.txt','notosanssc-OFL.txt'):
        z.write(root / 'src/assets/fonts' / notice, 'licenses/' + notice)
with zipfile.ZipFile(archive) as z:
    if z.testzip() or z.read(name) != path.read_bytes():
        raise SystemExit('bad archive')
digest = hashlib.sha256(archive.read_bytes()).hexdigest()
archive.with_suffix('.zip.sha256').write_bytes(f'{digest}  {archive.name}\n'.encode())
print(archive)
