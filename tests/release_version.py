"""Run with /usr/bin/python3 -B tests/release_version.py."""
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from release import next_version, prepare

version = "1.0"
for i in range(1, 101):
    version = next_version(version)
    assert version == f"{1 + i // 10}.{i % 10}"
tags = ["v1.9", "v1.0-build.3", "v1.8", "v3.0-rc1"]
old = dict(CFBundleShortVersionString="1.9", CFBundleVersion="12")
new = prepare(tags, old)
assert new == dict(CFBundleShortVersionString="2.0", CFBundleVersion="13")
assert prepare(tags, new) == new
assert prepare(tags + ["v2.0"], new)["CFBundleShortVersionString"] == "2.1"
print("PASS: 100 increments, tag filtering, build increment and repeat packaging")
