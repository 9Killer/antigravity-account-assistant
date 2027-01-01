"""Run on an isolated CI runner after building the native package."""
from pathlib import Path
import hashlib
import plistlib
import subprocess
import sys
import tempfile
import zipfile

root = Path(__file__).resolve().parents[1]
version = plistlib.loads((root / 'src/Info.plist').read_bytes())['CFBundleShortVersionString']
suffix, executable = {
    'darwin': ('arm64', 'Antigravity 账号助手.app/Contents/MacOS/AgyDesk'),
    'linux': ('linux-x86_64', 'agydesk'),
    'win32': ('windows-x86_64', 'agydesk.exe'),
}[sys.platform]
archive = root / 'build' / f'AgyDesk-{version}-{suffix}.zip'
expected = hashlib.sha256(archive.read_bytes()).hexdigest() + '  ' + archive.name
if archive.with_suffix('.zip.sha256').read_text().strip() != expected:
    raise SystemExit('Invalid package checksum')
with tempfile.TemporaryDirectory() as tmp:
    if sys.platform == 'darwin':
        subprocess.run(['ditto', '-x', '-k', str(archive), tmp], check=True)
    else:
        with zipfile.ZipFile(archive) as z:
            z.extract(executable, tmp)
            if sys.platform == 'linux':
                (Path(tmp) / executable).chmod(z.getinfo(executable).external_attr >> 16 & 0o777)
    actual = subprocess.check_output([str(Path(tmp) / executable), '--version'], timeout=30, text=True)
    if actual.strip() != 'AgyDesk ' + version:
        raise SystemExit('Wrong executable version')
    print(actual.strip(), sys.platform, 'OK')
