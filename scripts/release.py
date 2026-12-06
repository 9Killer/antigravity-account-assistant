#!/usr/bin/env python3
"""Prepare the next numbered release. Reruns before tagging reuse that version."""
from pathlib import Path
import argparse
import os
import plistlib
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
PLIST = ROOT / "src/Info.plist"


def next_version(version):
    match = re.fullmatch(r"([0-9]+)\.([0-9])", version)
    if not match:
        raise ValueError("Expected a major number and a single minor digit")
    major, minor = map(int, match.groups())
    carry, digit = divmod(minor + 1, 10)
    return f"{major + carry}.{digit}"


def prepare(tags, info):
    versions = [tag[1:] for tag in tags if re.fullmatch(r"v[0-9]+\.[0-9]", tag)]
    if not versions:
        raise ValueError("Fetch release tags with git fetch --tags first")
    latest = max(versions, key=lambda v: tuple(map(int, v.split("."))))
    target = next_version(latest)
    current = info["CFBundleShortVersionString"]
    if current == target:
        return info
    if current != latest:
        raise ValueError("Check the current version and fetch the latest release tags")
    return dict(info, CFBundleShortVersionString=target,
                CFBundleVersion=str(int(info["CFBundleVersion"]) + 1))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    tags = subprocess.check_output(["git", "tag", "--list"], cwd=ROOT, text=True).splitlines()
    original = PLIST.read_bytes()
    info = plistlib.loads(original)
    result = prepare(tags, info)
    version = result["CFBundleShortVersionString"]
    print(f"v{version} (build {result['CFBundleVersion']})", flush=True)
    if args.dry_run:
        return
    if result != info:
        updated = original
        for key in ("CFBundleShortVersionString", "CFBundleVersion"):
            pattern = rb"(<key>" + key.encode() + rb"</key>\s*<string>)[0-9.]+(</string>)"
            updated = re.sub(pattern, lambda m: m[1]+result[key].encode()+m[2], updated)
        if plistlib.loads(updated) != result:
            raise ValueError("Unexpected Info.plist format")
        PLIST.write_bytes(updated)
    try:
        subprocess.run([str(ROOT / "scripts/package.sh")], cwd=ROOT, check=True)
        name = f"AgyDesk-{version}-{os.uname().machine}.zip"
        subprocess.run(["shasum", "-a", "256", "-c", name + ".sha256"],
                       cwd=ROOT / "build", check=True)
    except BaseException:
        PLIST.write_bytes(original)
        raise


if __name__ == "__main__":
    main()
