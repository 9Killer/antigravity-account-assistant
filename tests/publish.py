"""Exercise release creation and recovery without contacting GitHub."""
import hashlib
import os
from pathlib import Path
import plistlib
import sys
import tempfile
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "scripts"))
import publish as ci


class Publication(unittest.TestCase):
    def setUp(self):
        self.tags = {"v1.0.0": "old"}
        self.releases = [dict(name="v1.0.0", tag_name="v1.0.0", draft=False, prerelease=False)]
        self.info = dict(CFBundleShortVersionString="1.1.0", CFBundleVersion="4")
        tmp = tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.notes = Path(tmp.name) / "v1.1.0.md"
        self.notes.write_text("## 中文\n\n- 修复按钮文字截断。\n\n## English\n\n- Fix clipped button labels.")
        self.files = [Path(tmp.name) / (f"AgyDesk-1.1.0-{platform}.zip" + ext) for platform in ("arm64","windows-x86_64","linux-x86_64") for ext in ("", ".sha256")]
        for f in self.files:
            f.write_bytes(f.name.encode())
        self.interrupt = False
        self.corrupt = False
        self.created = 0
        self.uploads = 0
        mocks = [patch.object(ci, "NOTES", Path(tmp.name)),
                 patch.dict(os.environ, GITHUB_REF="refs/heads/main", GITHUB_SHA="new",
                            GITHUB_REPOSITORY=ci.REPO, BEFORE_SHA="old"),
                 patch.object(ci, "pages", self.pages), patch.object(ci, "command", self.command),
                 patch.object(ci, "api", self.api)]
        for mock in mocks:
            mock.start()
            self.addCleanup(mock.stop)

    def pages(self, name):
        if name == "tags":
            return [dict(name=k, commit=dict(sha=v)) for k, v in self.tags.items()]
        self.assertEqual(name, "releases")
        return self.releases

    def command(self, *args):
        if args == ("git", "rev-parse", "HEAD"):
            return "new"
        if args == ("git", "show", "old:src/Info.plist"):
            return plistlib.dumps(dict(CFBundleShortVersionString="1.0.0", CFBundleVersion="3")).decode()
        self.assertEqual(args[:4], ("gh", "release", "upload", "v1.1.0"))
        self.assertTrue(self.releases[-1]["draft"])
        self.uploads += 1
        if self.interrupt:
            raise RuntimeError("interrupted")
        self.releases[-1]["assets"] = [
            dict(name=f.name, state="uploaded", digest="sha256:" + hashlib.sha256(f.read_bytes()).hexdigest())
            for f in self.files]
        if self.corrupt:
            self.releases[-1]["assets"][0]["digest"] = "bad"

    def api(self, path, **data):
        if path == "releases":
            self.assertTrue(data["draft"])
            self.assertEqual(data["target_commitish"], "new")
            self.created += 1
            self.releases.append(dict(data, id=42, assets=[], html_url="mock release"))
        else:
            self.assertEqual(path, "releases/42")
            if data:
                self.assertEqual(data, dict(method="PATCH", draft=False))
                self.tags["v1.1.0"] = "new"
                self.releases[-1]["draft"] = False
        return self.releases[-1]

    def test_first_version(self):
        self.assertIsNone(ci.plan({}, [], "v1.0.0", "new"))
        with self.assertRaises(ValueError):
            ci.plan({}, [], "v1.1.0", "new")
        with self.assertRaises(ValueError):
            ci.plan({}, self.releases, "v1.0.0", "new")

    def test_sequential_patch(self):
        self.assertEqual(ci.plan(self.tags, self.releases, "v1.0.1", "new"), "v1.0.0")
        for tag in ("v1.0.2", "v1.1.1", "v1.0.01"):
            with self.assertRaises(ValueError):
                ci.plan(self.tags, self.releases, tag, "new")

    def test_publish_once(self):
        ci.publish(self.info, self.files)
        ci.publish(self.info, self.files)
        self.assertEqual(self.tags, {"v1.0.0": "old", "v1.1.0": "new"})
        self.assertEqual((self.created, self.uploads), (1, 1))

        body = self.releases[-1]["body"]
        self.assertEqual(body.count("img.shields.io/"), 6)
        self.assertIn("/new/docs/assets/banner.png", body)
        self.assertIn("/blob/v1.1.0/LICENSE", body)
        self.assertIn("/tree/v1.1.0", body)
        self.assertNotIn("v1.0.0", body)
        for f in self.files:
            self.assertIn("/releases/download/v1.1.0/" + f.name + '"', body)
        self.assertTrue(body.endswith(self.notes.read_text().replace("## 中文", "## 简体中文")))

    def test_require_bilingual_changes_before_creating_draft(self):
        self.notes.unlink()
        with self.assertRaises(ValueError):
            ci.publish(self.info, self.files)
        for text in ("## 中文\n\n## English\nFix", "## 中文\n改动\n## English",
                     "intro\n## 中文\n改动\n## English\nFix", "## 中文\n改动\n## English\nFix\n## Extra"):
            self.notes.write_text(text)
            with self.assertRaises(ValueError):
                ci.publish(self.info, self.files)
        self.assertEqual(self.created, 0)

    def test_retry(self):
        self.interrupt = True
        with self.assertRaises(RuntimeError):
            ci.publish(self.info, self.files)
        self.assertNotIn("v1.1.0", self.tags)
        self.interrupt = False
        self.releases[-1]["body"] = self.releases[-1]["body"].replace("\n", "\r\n")
        ci.publish(self.info, self.files)
        self.assertEqual(self.created, 1)
        self.assertEqual(self.releases[-1]["body"].count("docs/assets/banner.png"), 1)

    def test_bad_digest_and_conflict(self):
        self.corrupt = True
        with self.assertRaises(ValueError):
            ci.publish(self.info, self.files)
        self.assertNotIn("v1.1.0", self.tags)
        self.releases[-1]["target_commitish"] = "other"
        with self.assertRaises(ValueError):
            ci.publish(self.info, self.files)
        self.assertEqual(self.uploads, 1)

    def test_reject_skips_and_unpaired_tags(self):
        for tag in ("v1.2.0", "v1.1.0-build.1"):
            with self.assertRaises(ValueError):
                ci.plan(self.tags, self.releases, tag, "new")
        self.tags["v1.1.0"] = "other"
        with self.assertRaises(ValueError):
            ci.publish(self.info, self.files)
        self.assertEqual(self.created, 0)


if __name__ == "__main__":
    unittest.main()
