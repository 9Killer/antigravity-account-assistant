"""Publish the checked-out desktop version from main. No personal token required."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import re
import subprocess
import tempfile
import zipfile

from release import PLIST, ROOT, check_pairs, next_version, validate_tags

REPO = "9Killer/antigravity-account-assistant"
APP = "Antigravity 账号助手.app"


def require(ok, message):
    if not ok:
        raise ValueError(message)


def command(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True).strip()


def api(path, **fields):
    args = ["gh", "api", f"repos/{REPO}/{path}"]
    if fields:
        args.extend(["--method", fields.pop("method", "POST"), "--input", "-"])
        return json.loads(subprocess.check_output(args, input=json.dumps(fields), text=True))
    return json.loads(command(*args))


def pages(path):
    data = command("gh", "api", "--paginate", "--slurp", f"repos/{REPO}/{path}?per_page=100")
    return [row for page in json.loads(data) for row in page]


def verify_package(info):
    version = info["CFBundleShortVersionString"]
    validate_tags(["v" + version])
    archive = ROOT / "build" / f"AgyDesk-{version}-arm64.zip"
    checksum = archive.with_suffix(".zip.sha256")
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    require(checksum.read_text() == f"{digest}  {archive.name}\n", "Invalid SHA-256 file")
    resources = ("engine.py "
                 "Agy.icns menu-mark.svg google-g.png gemini-color.png claude-color.png "
                 "openai.png LICENSE.txt THIRD_PARTY_NOTICES.md en.lproj/InfoPlist.strings "
                 "zh-Hans.lproj/InfoPlist.strings").split()
    allowed = {"Info.plist", "MacOS/AgyDesk", "_CodeSignature/CodeResources"}
    allowed.update("Resources/" + name for name in resources)
    prefix = APP + "/Contents/"
    with zipfile.ZipFile(archive) as z, tempfile.TemporaryDirectory() as tmp:
        # macOS zip -X may write UTF-8 names without the UTF-8 flag.
        def filename(f):
            return f.filename if f.flag_bits & 0x800 else f.filename.encode("cp437").decode()
        files = [filename(f) for f in z.infolist() if not f.is_dir()]
        require(sorted(files) == sorted(prefix + name for name in allowed), "Unexpected ZIP contents")
        for f in z.infolist():
            require(f.external_attr >> 28 != 10, "ZIP contains a symlink")
            if f.is_dir():
                require(any(name.startswith(filename(f)) for name in files), "Unexpected directory")
        require(plistlib.loads(z.read(next(f for f in z.infolist() if filename(f) == prefix + "Info.plist"))) == info, "Incorrect bundle version")
        command("ditto", "-x", "-k", str(archive), tmp)
        command("codesign", "--verify", "--deep", "--strict", str(Path(tmp) / APP))
        binary = Path(tmp) / APP / "Contents/MacOS/AgyDesk"
        require(command("lipo", "-archs", str(binary)) == "arm64", "Expected an arm64 executable")
    files = [archive, checksum]
    for platform in ("windows", "linux"):
        files.extend(verify_portable(version, platform))
    return files


def verify_portable(version, platform):
    archive = ROOT / "build" / f"AgyDesk-{version}-{platform}-x86_64.zip"
    checksum = archive.with_suffix(".zip.sha256")
    digest = hashlib.sha256(archive.read_bytes()).hexdigest()
    require(checksum.read_text() == f"{digest}  {archive.name}\n", "Invalid portable checksum")
    exe = "agydesk.exe" if platform == "windows" else "agydesk"
    notices = {"LICENSE", "THIRD_PARTY_NOTICES.md",
               "licenses/inter-OFL.txt", "licenses/notosanssc-OFL.txt"}
    with zipfile.ZipFile(archive) as z:
        require(sorted(z.namelist()) == sorted(notices | {exe}), "Unexpected portable ZIP contents")
        require(all(f.external_attr >> 28 != 10 for f in z.infolist()), "Symlink in ZIP")
        binary = z.read(exe)
        if platform == "windows":
            offset = int.from_bytes(binary[60:64], "little")
            require(binary.startswith(b"MZ") and binary[offset:offset+6] == b"PE\0\0\x64\x86", "Expected Windows x64")
        else:
            require(binary.startswith(b"\x7fELF\x02") and binary[18:20] == b"\x3e\0"
                    and z.getinfo(exe).external_attr >> 16 & 0o111, "Expected executable Linux x64")
        for name in notices:
            source = ROOT / name.replace("licenses/", "src/assets/fonts/")
            require(z.read(name).replace(b"\r\n", b"\n") == source.read_bytes(), "Unexpected notice")
        for font in (ROOT / "src/assets/fonts").glob("*.ttf"):
            require(font.read_bytes() in binary, "Missing bundled font")
    return [archive, checksum]


def plan(tags, releases, tag, sha):
    validate_tags([tag, *tags])
    drafts = [r for r in releases if r["draft"] and r["tag_name"] == tag]
    require(len(drafts) <= 1, "Duplicate drafts")
    if tag in tags:
        check_pairs(tags, releases, tag)
        require(not drafts, "Unexpected draft for published version")
        return "skip"
    if not tags:
        require(tag == "v1.0.0" and releases == drafts, "Expected a clean initial release")
        if drafts:
            require(drafts[0]["target_commitish"] == sha and drafts[0]["name"] == tag
                    and not drafts[0]["prerelease"], "Conflicting initial draft")
        return None
    latest = max(tags, key=lambda t: tuple(map(int, t[1:].split("."))))
    check_pairs(tags, releases, latest)
    allowed = {next_version(latest[1:]), next_version(latest[1:], patch=True)}
    require(tag[1:] in allowed, "Expected the next patch or minor version")
    if drafts:
        draft = drafts[0]
        require(draft["target_commitish"] == sha and draft["name"] == tag
                and not draft["prerelease"], "Conflicting draft. Inspect it before retrying.")
    return latest


NOTES = ROOT / "docs" / "releases"
HEADER = ROOT / ".github" / "release-header.md"


def notes(tag, sha, archive):
    path = NOTES / (tag + ".md")
    require(path.is_file(), f"Missing bilingual changes in {path}")
    text = path.read_text(encoding="utf-8").strip()
    headings = re.findall(r"^#{1,2}[ \t]+.*$", text, re.MULTILINE)
    require(text.startswith("## 中文\n") and headings == ["## 中文", "## English"],
            "Provide only ## 中文 followed by ## English")
    zh, en = text[len("## 中文"):].split("\n## English", 1)
    require(zh.strip() and en.strip(), "Both languages need release changes")
    require("img.shields.io/" not in text and "docs/assets/banner" not in text,
            "The release header is added automatically")
    header = HEADER.read_text(encoding="utf-8").strip().format(
        repo=REPO, tag=tag, sha=sha, archive=archive, version=tag[1:])
    return f"{header}\n\n## 简体中文\n\n{zh.strip()}\n\n## English\n\n{en.strip()}"


def verify_assets(release, files):
    expected = {p.name: "sha256:" + hashlib.sha256(p.read_bytes()).hexdigest() for p in files}
    actual = {a["name"]: a.get("digest") for a in release["assets"] if a["state"] == "uploaded"}
    require(len(release["assets"]) == len(files) == 6 and actual == expected, "Remote asset verification failed")


def publish(info, files):
    sha = os.environ["GITHUB_SHA"]
    require(os.environ["GITHUB_REPOSITORY"] == REPO and os.environ["GITHUB_REF"] == "refs/heads/main"
            and sha == command("git", "rev-parse", "HEAD"), "Expected the main workflow checkout")
    tag = "v" + info["CFBundleShortVersionString"]
    tags = {t["name"]: t["commit"]["sha"] for t in pages("tags")}
    releases = pages("releases")
    previous = plan(tags, releases, tag, sha)
    if previous == "skip":
        print(f"{tag} already published. No tag or Release changed.")
        return
    before = os.environ.get("BEFORE_SHA")
    if before and set(before) != {"0"}:
        old = plistlib.loads(command("git", "show", before + ":src/Info.plist").encode())
        require(old["CFBundleShortVersionString"] != tag[1:], "No version bump. Retry the original run.")
    if previous:
        prev_info = plistlib.loads(command("git", "show", tags[previous] + ":src/Info.plist").encode())
        require(int(info["CFBundleVersion"]) == int(prev_info["CFBundleVersion"]) + 1,
                "Increment the internal build number once")
    body = notes(tag, sha, files[0].name)
    draft = next((r for r in releases if r["draft"] and r["tag_name"] == tag), None)
    if not draft:
        draft = api("releases", tag_name=tag, target_commitish=sha, draft=True,
                    name=tag, prerelease=False, body=body)
    path = f"releases/{draft['id']}"
    require(draft["draft"] and draft["target_commitish"] == sha, "Unexpected release target")
    require((draft.get("body") or "").replace("\r\n", "\n").strip() == body,
            "Draft notes differ from the release commit. Review before retrying.")
    require({a["name"] for a in draft["assets"]} <= {p.name for p in files}, "Unexpected draft assets")
    command("gh", "release", "upload", tag, *map(str, files), "--repo", REPO, "--clobber")
    uploaded = api(path)
    verify_assets(uploaded, files)
    require((uploaded.get("body") or "").replace("\r\n", "\n").strip() == body,
            "Draft notes changed during upload")
    require(uploaded["draft"] and uploaded["tag_name"] == uploaded["name"] == tag
            and uploaded["target_commitish"] == sha and not uploaded["prerelease"],
            "Draft changed during upload")
    require(tag not in {t["name"] for t in pages("tags")}, "Tag appeared during upload")
    # Publishing the draft creates its tag at target_commitish. Never push a separate tag.
    result = api(path, method="PATCH", draft=False)
    verify_assets(result, files)
    remote = {t["name"]: t["commit"]["sha"] for t in pages("tags")}
    check_pairs(remote, pages("releases"), tag)
    require(remote[tag] == sha, "Published tag points to an unexpected commit")
    print(result["html_url"])


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--verify-only", action="store_true")
    args = parser.parse_args()
    info = plistlib.loads(PLIST.read_bytes())
    files = verify_package(info)
    print("Verified Mac signature, three desktop archives and SHA-256 files")
    if not args.verify_only:
        publish(info, files)
