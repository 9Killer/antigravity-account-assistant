# Rust desktop development

[简体中文](development.zh-CN.md) · [Home](../README.en.md)

Use stable Rust, Cargo and a native C compiler. Use MSVC on Windows, Xcode Command Line Tools on Mac or build tools, pkg-config and OpenGL on Linux. The installed agy must support structured usage output.

- `src/main.rs` dispatches the GUI, `refresh` and `terminal`.
- `src/core.rs` handles profiles, CLI child processes, config links, SQLite snapshots and caching. Switching copies the latest indexed local conversation across profiles. Test in temporary directories.
- `src/ui.rs` implements the bilingual desktop, cards and tray. The main window works without a Linux StatusNotifier host.
- `scripts/engine.py` forwards legacy Mac shell calls. The previous Swift and Python implementations remain as regression references outside the app.

```sh
cargo fmt --check
cargo test --locked
cargo build --release --locked
cargo run --locked
```

| OS | Package |
| --- | --- |
| macOS | `./scripts/package.sh` |
| Windows | `python scripts/portable.py windows target/release/agydesk.exe` |
| Linux | `python3 scripts/portable.py linux target/release/agydesk` |

<details>
<summary>Legacy development notes</summary>

# Developer guide

[简体中文](development.zh-CN.md) · [Project overview](../README.en.md)

## Maintain search keywords and the project description

When features, supported platforms or product names change, review GitHub **About**, **Topics** and the opening sections of both READMEs together.

- Name the product and platform, then explain what users can do. Describe the same tasks in natural English and Chinese, such as “account switching” and “多账号切换”.
- Choose lowercase, hyphenated topics for the product, use cases, platform and technology stack. Remove outdated terms and avoid keyword lists or unrelated brands.
- Check claims against the UI. The menu bar previews cached quota and switching affects only new sessions. Keep the independent project disclosure.
- Verify the public description and topics on GitHub, then check navigation, badges and demos in both READMEs. Metadata and documentation edits alone do not require a release.

## Build from a checkout

Use a Mac with Xcode Command Line Tools, a Swift compiler and system Python 3.8 or later. The project has no pip or Swift Package Manager dependencies. Compilation and automated tests work without a Google account or a real CLI. Run these commands from the repository root.

```sh
xcrun swiftc --version
/usr/bin/python3 --version
/usr/bin/python3 -B test_engine.py
/usr/bin/python3 -B tests/language_smoke.py
./scripts/build.sh
open "build/Antigravity 账号助手.app"
```

The last command starts the app under the current macOS user and can access that user's existing assistant data. Use a separate macOS test user for first-launch and login checks. The automated test creates its own temporary directories and fake CLI.

## Source map

| File | Responsibility |
| --- | --- |
| `src/main.swift`, `src/Views.swift` | AppKit window and menu bar panel, account selection, quota rendering and reset times. |
| `src/login_bridge.py` | Starts a dedicated `agy acp --login` process, opens HTTPS login URLs on `accounts.google.com`, and sends the one-time code over stdin. |
| `src/engine.py` | Resolves account UUIDs, prepares CLI environments, starts and resumes sessions, tracks workers with file locks and calls the SQLite backup API. |
| `src/statusline.py` | Receives CLI status events, updates the email and quota caches, and records the conversation IDs observed by a terminal. |
| `src/probe.py` | Waits for a CLI status update in a temporary pseudo-terminal without sending a model prompt. Exit code 20 signals that login is needed. |
| `scripts/` | Copies the bundled icons, compiles for the host architecture, assembles and signs the bundle, and produces the ZIP and checksum. |

## From login to backup

1. The UI allocates a random UUID per account. The login sheet passes the one-time code through a pipe to the corresponding CLI process. Refresh after login to retrieve identity and quota data.
2. Selecting an account chip changes the preview. Applying the account writes its ID to local `selected.json`. Each terminal launched through the helper reads that selection at startup.
3. New profiles use separate home directories and file-based CLI credentials. An existing primary-account mapping in `keychain-account.json` can point to the real home directory and keychain. The assistant does not export keychain tokens to initialize new profiles. At launch, each profile uses the Mac user’s agy settings and shares existing configuration entries for MCP, plugins and skills. Configuration discovery works independently of the keychain account mapping.
4. A status-line callback records conversation IDs seen by each managed terminal. On exit the worker checks database ownership, takes a SQLite snapshot and runs `PRAGMA quick_check`. Concurrent terminals in one project can therefore back up separate conversations.

## Test and troubleshoot

`test_engine.py` uses a fake CLI, generated UUIDs and temporary SQLite databases. It exercises concurrent chats in one directory, rejects cross-account resumes, migrates legacy conversation links, checks snapshot ownership and verifies settings precedence. Live Google OAuth, provider quota responses and compatibility with older macOS versions require separate manual checks.

| Symptom | What to check |
| --- | --- |
| The terminal still uses the old account | Start a fresh session using the helper command in the README. A direct invocation of the native CLI does not read the assistant’s selection. |
| Quota is missing after refresh | Confirm that the CLI is executable and the account is signed in. Exit code 20 calls for a new login. If the CLI reports no quota, check `/usage` in that account’s session. |
| A backup is missing | Confirm the session started through the helper, exited normally and reported its conversation ID. |
| Python or the CLI cannot be found | Verify `/usr/bin/python3` and the two CLI locations in the README. The standard workflow works from a regular terminal. The legacy separate-terminal login command also requires Ghostty. |

## Package a release

**Each public version has exactly one Git tag and one GitHub Release.** Use the same `vX.Y` value for the tag, the Release’s selected tag and its title, for example `v1.1`. Keep `CFBundleVersion` internal to the app. Never create build tags such as `v1.1-build.2`. Retries, prerelease builds, repackaging and documentation-only changes create no additional tags or Releases.

### Automated publication

1. Start from an up-to-date `main`. Check the public tags and Releases, then prepare the next version. The last command updates `src/Info.plist`, builds locally and checks the archive. Add `--dry-run` to that command for a preview.

   ```sh
   git fetch --tags
   /usr/bin/python3 -B scripts/release.py --check-published
   /usr/bin/python3 -B scripts/release.py
   ```

2. Commit the app changes, updated plist and `docs/releases/vX.Y.md` together and push to `main`. List only changes since the previous version under `## 中文` and `## English`. The [release header template](../.github/release-header.md) supplies the banner, six badges, ZIP, checksum, source links and language navigation. Omit repeated headers, product descriptions and setup instructions. A missing file or empty language section stops publication before draft creation. After committing the corrected notes, run the workflow manually on `main`. The minor digit rolls over after 9, for example `v1.9` → `v2.0`.
3. [GitHub Actions](https://github.com/9Killer/antigravity-account-assistant/actions/workflows/release.yml) runs the tests on Apple silicon, builds the app with an ad hoc signature and verifies the extracted files, signature and architecture. It uploads the ZIP and SHA-256 file to a draft and verifies both remote digests before publication. GitHub creates the matching tag on the workflow commit at publication. The workflow uses its built-in token and handles both assets and the tag.
4. Wait for success, inspect the two assets and tag target, then repeat the first two commands. If interrupted, rerun the original job on the same commit to resume its draft. Investigate any tag or version conflict before proceeding. Preserve the version and tag when retrying.

Documentation edits alone do not publish. Release tooling changes trigger validation and skip uploads for published versions. A manual run on `main` **will publish** an eligible pending version.

### Local verification

Run `./scripts/package.sh` to rebuild the current version. On Apple silicon, use `/usr/bin/python3 -B scripts/publish.py --verify-only` to inspect the archive and checksum in `build/` without uploading. Run `/usr/bin/python3 -B tests/release_version.py` and `/usr/bin/python3 -B tests/publish.py` to test rollover, publication and retries. Both READMEs point to the latest GitHub Release for downloads.

Keep runtime data outside the release tree. In particular, exclude profile OAuth files, cached email addresses, conversation databases and backups, user preferences, shell configuration and logs. Bug reports should include the version, architecture, reproduction steps and a redacted error. The public build includes the brand icons shown in the demos and invokes its helpers directly without a developer-specific shell proxy function.

</details>
