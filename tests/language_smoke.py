"""Compile a fixture-only AppKit smoke test. Run on a Mac with Command Line Tools."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile
import uuid

repo = Path(__file__).resolve().parents[1]
with tempfile.TemporaryDirectory() as temp:
    tmp = Path(temp)
    src = (repo/'src/main.swift').read_text().split('let application = NSApplication.shared')[0]
    suite = 'AgyDeskFixture.' + uuid.uuid4().hex
    original = 'FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Application Support/AgyDesk")'
    assert original in src
    src = src.replace(original, 'URL(fileURLWithPath:ProcessInfo.processInfo.environment["AGY_FIXTURE"]!)')
    (tmp/'main.swift').write_text(src + (repo/'tests/LanguageSmoke.swift').read_text())
    # Keep AppKit lifecycle and layout normal, but never order this test window on screen.
    s = (tmp/'main.swift').read_text().replace('        showWindow()\n        refresh()', '        refresh()')
    (tmp/'main.swift').write_text(s)
    app = tmp/'Fixture.app/Contents'
    (app/'MacOS').mkdir(parents=True)
    (app/'Resources').mkdir()
    shutil.copy(repo/'src/assets/google-g.png',app/'Resources')
    from plistlib import dump
    with (app/'Info.plist').open('wb') as f:
        dump(dict(CFBundleIdentifier=suite,CFBundleExecutable='Test',CFBundlePackageType='APPL'),f)
    subprocess.run(['xcrun','swiftc','-swift-version','5',str(tmp/'main.swift'),str(repo/'src/Views.swift'),
                    str(repo/'src/Language.swift'),'-o',str(app/'MacOS/Test')],check=True)
    try:
        subprocess.run([str(app/'MacOS/Test')],check=True,env={**os.environ,'AGY_FIXTURE':str(tmp/'accounts')})
    finally:
        subprocess.run(['/usr/bin/defaults','delete',suite],capture_output=True)
