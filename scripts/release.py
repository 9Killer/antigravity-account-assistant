#!/usr/bin/env python3
"""Prepare the next numbered release. Reruns before tagging reuse that version."""
from pathlib import Path
import argparse
import json
import os
import plistlib
import re
import subprocess

ROOT = Path(__file__).resolve().parents[1]
PLIST = ROOT / "src/Info.plist"


def next_version(version, *, patch=False):
    match = re.fullmatch(r"(0|[1-9][0-9]*)\.([0-9])\.(0|[1-9][0-9]*)", version)
    if not match:
        raise ValueError("Expected X.Y.Z with a single minor digit")
    major, minor, revision = map(int, match.groups())
    if patch:
        return f"{major}.{minor}.{revision + 1}"
    carry, digit = divmod(minor + 1, 10)
    return f"{major + carry}.{digit}.0"


def validate_tags(tags):
    invalid = sorted(tag for tag in tags if not re.fullmatch(r"v(0|[1-9][0-9]*)\.[0-9]\.(0|[1-9][0-9]*)", tag))
    if invalid:
        raise ValueError("Only vX.Y.Z tags are allowed. Review: " + ", ".join(invalid))


def check_pairs(tags, releases, expected):
    validate_tags(tags)
    seen = set()
    for release in releases:
        if release["draft"]:
            continue
        tag = release["tag_name"]
        if release["prerelease"] or release["name"] != tag or tag in seen:
            raise ValueError(f"Expected one published Release titled {tag} for tag {tag}")
        seen.add(tag)
    if set(tags) != seen:
        raise ValueError(f"Tags without Releases: {sorted(set(tags) - seen)}. "
                         f"Releases without tags: {sorted(seen - set(tags))}")
    if expected not in seen:
        raise ValueError(f"Missing public tag and Release for {expected}")


def public_releases():
    url = "https://api.github.com/repos/9Killer/antigravity-account-assistant/releases"
    page = 1
    while True:
        rows = json.loads(subprocess.check_output([
            "curl", "-fsSL", "--max-time", "30", f"{url}?per_page=100&page={page}"]))
        yield from rows
        if len(rows) < 100:
            break
        page += 1


def prepare(tags, info, *, patch=False):
    validate_tags(tags)
    versions = [tag[1:] for tag in tags]
    if not versions and info["CFBundleShortVersionString"] == "1.0.0":
        return info
    if not versions:
        raise ValueError("Fetch release tags with git fetch --tags first")
    latest = max(versions, key=lambda v: tuple(map(int, v.split("."))))
    target = next_version(latest, patch=patch)
    current = info["CFBundleShortVersionString"]
    if current == target or (not patch and current == next_version(latest, patch=True)):
        return info
    if current != latest:
        raise ValueError("Check the current version and fetch the latest release tags")
    return dict(info, CFBundleShortVersionString=target,
                CFBundleVersion=str(int(info["CFBundleVersion"]) + 1))


def rust_version(content, version):
    pattern = rb'(?m)(^name *= *"agydesk"\r?\nversion *= *")[0-9]+\.[0-9]+\.[0-9]+(")'
    new, count = re.subn(pattern, lambda m: m[1] + version.encode() + m[2], content)
    if count != 1:
        raise ValueError("Expected exactly one agydesk package")
    return new


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--dry-run", action="store_true")
    mode.add_argument("--check-published", action="store_true",
                      help="Read-only check of origin tags and public GitHub Releases")
    parser.add_argument("--patch", action="store_true", help="Increment only the patch number for a maintenance release")
    args = parser.parse_args()
    tags = subprocess.check_output(["git", "tag", "--list"], cwd=ROOT, text=True).splitlines()
    original = PLIST.read_bytes()
    info = plistlib.loads(original)
    if args.check_published:
        refs = subprocess.check_output(
            ["git", "ls-remote", "--tags", "--refs", "origin"], cwd=ROOT, text=True)
        remote = [line.split("refs/tags/", 1)[1] for line in refs.splitlines()]
        check_pairs(remote, public_releases(), "v" + info["CFBundleShortVersionString"])
        print(f"PASS: {len(remote)} public tags, each paired with one matching Release")
        return
    result = prepare(tags, info, patch=args.patch)
    version = result["CFBundleShortVersionString"]
    print(f"v{version} (build {result['CFBundleVersion']})", flush=True)
    if args.dry_run:
        return
    cargo = {p: p.read_bytes() for p in (ROOT / "Cargo.toml", ROOT / "Cargo.lock")}
    changes = {p: rust_version(content, version) for p, content in cargo.items()}
    if result != info:
        updated = original
        for key in ("CFBundleShortVersionString", "CFBundleVersion"):
            pattern = rb"(<key>" + key.encode() + rb"</key>\s*<string>)[0-9.]+(</string>)"
            updated = re.sub(pattern, lambda m: m[1]+result[key].encode()+m[2], updated)
        if plistlib.loads(updated) != result:
            raise ValueError("Unexpected Info.plist format")
        PLIST.write_bytes(updated)
    try:
        for path, content in changes.items():
            if content != cargo[path]:
                path.write_bytes(content)
        subprocess.run([str(ROOT / "scripts/package.sh")], cwd=ROOT, check=True)
        name = f"AgyDesk-{version}-{os.uname().machine}.zip"
        subprocess.run(["shasum", "-a", "256", "-c", name + ".sha256"],
                       cwd=ROOT / "build", check=True)
    except BaseException:
        PLIST.write_bytes(original)
        for path, content in cargo.items():
            path.write_bytes(content)
        raise


if __name__ == "__main__":
    try:
        main()
    except (ValueError, subprocess.CalledProcessError) as exc:
        raise SystemExit(str(exc)) from exc
