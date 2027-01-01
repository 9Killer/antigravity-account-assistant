"""Run on an isolated CI runner after building the native package."""
from pathlib import Path
import hashlib
import plistlib
import os
import subprocess
import sys
import tempfile
import zipfile

def window_visible(pid):
    """Check for an actual mapped application window, not just a live process."""
    if sys.platform == 'win32':
        result = subprocess.check_output([
            'powershell.exe', '-NoProfile', '-NonInteractive', '-Command',
            f'$p=Get-Process -Id {pid}; [bool]($p.MainWindowHandle -ne 0 -and $p.Responding)'
        ], text=True, timeout=15)
        return result.strip() == 'True'
    if sys.platform == 'darwin':
        script = """
import CoreGraphics
let windows = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]] ?? []
let visible = windows.contains { w in
    (w["kCGWindowOwnerPID"] as? Int) == Int(CommandLine.arguments[1]) &&
    (w["kCGWindowLayer"] as? Int) == 0 &&
    ((w["kCGWindowBounds"] as? [String:Any])?["Width"] as? Double ?? 0) >= 380
}
print(visible)
"""
        result = subprocess.check_output(['swift', '-', str(pid)], input=script, text=True, timeout=90)
        return result.strip() == 'true'
    windows = subprocess.check_output(['xwininfo', '-root', '-tree'], text=True, timeout=10)
    return any('Antigravity' in line or 'AgyDesk' in line for line in windows.splitlines())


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
    if '--gui' in sys.argv:
        # Only launch on disposable CI machines. Never start a real login or refresh.
        if sys.platform != 'darwin' and (os.getenv('GITHUB_ACTIONS') != 'true' or os.getenv('RUNNER_ENVIRONMENT') != 'github-hosted'):
            raise SystemExit('GUI launch requires an isolated GitHub-hosted runner')
        home = Path(tmp) / 'Test User 示例'
        home.mkdir()
        environment = dict(os.environ, HOME=str(home), XDG_DATA_HOME=str(home / 'data'))
        proc = subprocess.Popen([str(Path(tmp) / executable)], cwd=tmp, env=environment)
        try:
            code = proc.wait(timeout=8)
            raise SystemExit(f'Desktop exited during startup ({code})')
        except subprocess.TimeoutExpired:
            if not window_visible(proc.pid) or proc.poll() is not None:
                raise SystemExit('No visible main window after startup')
            print('Verified desktop window and eight seconds of startup')
        finally:
            if proc.poll() is None:
                proc.terminate()
                try:
                    proc.wait(timeout=5)
                except subprocess.TimeoutExpired:
                    proc.kill()
                    proc.wait()
