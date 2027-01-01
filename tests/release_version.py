"""Run with /usr/bin/python3 -B tests/release_version.py."""
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
from release import check_pairs, next_version, prepare

version = "1.0.0"
for i in range(1, 101):
    version = next_version(version)
    assert version == f"{1 + i // 10}.{i % 10}.0"
tags = ["v1.9.0", "v1.8.0"]
old = dict(CFBundleShortVersionString="1.9.0", CFBundleVersion="12")
new = prepare(tags, old)
assert new == dict(CFBundleShortVersionString="2.0.0", CFBundleVersion="13")
assert prepare(tags, new) == new
assert prepare(tags + ["v2.0.0"], new)["CFBundleShortVersionString"] == "2.1.0"

def reject(fn, *args):
    try:
        fn(*args)
    except ValueError:
        return
    raise AssertionError("Invalid release state accepted")


for tag in ("v1.0.0-build.3", "v3.0.0-rc1", "v01.0.0", "v1.10.0"):
    reject(prepare, tags + [tag], old)

release = dict(tag_name="v1.9.0", name="v1.9.0", draft=False, prerelease=False)
check_pairs(["v1.9.0"], [release], "v1.9.0")
reject(check_pairs, ["v1.9.0"], [], "v1.9.0")
reject(check_pairs, [], [release], "v1.9.0")
reject(check_pairs, ["v1.9.0"], [release, release], "v1.9.0")
reject(check_pairs, ["v1.9.0"], [release], "v2.0.0")
for changes in (dict(draft=True), dict(prerelease=True), dict(name="Build 12")):
    reject(check_pairs, ["v1.9.0"], [dict(release, **changes)], "v1.9.0")
print("PASS: version rollover, repeat packaging, tag policy and Release pairing")

from release import rust_version, ROOT
for f in ("Cargo.toml", "Cargo.lock"):
    data = (ROOT / f).read_bytes()
    new = rust_version(data, "2.0.0")
    assert rust_version(new, "2.0.0") == new
    assert b'"2.0.0"' in new

base = dict(CFBundleShortVersionString="1.0.0", CFBundleVersion="8")
patch = prepare(["v1.0.0"], base, patch=True)
assert patch == dict(CFBundleShortVersionString="1.0.1", CFBundleVersion="9")
assert prepare(["v1.0.0"], patch, patch=True) == patch
assert prepare(["v1.0.0"], patch) == patch
assert next_version("1.0.9", patch=True) == "1.0.10"
assert next_version("1.0.1") == "1.1.0"
assert next_version("1.9.1") == "2.0.0"
