# Developer guide

[简体中文](development.zh-CN.md) · [Project overview](../README.en.md)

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
3. New profiles use separate home directories and file-based CLI credentials. An existing primary-account mapping in `keychain-account.json` can point to the real home directory and keychain. The assistant does not export keychain tokens to initialize new profiles. With a primary mapping, secondary accounts can inherit the model and alternate-screen preferences while retaining their own permissions and trusted workspaces.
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

1. Run `/usr/bin/python3 -B scripts/release.py --check-published` before preparing a version and again after publication. This compares remote tags with public Releases. Resolve any failure before advancing the version.
2. Tag the verified release commit once. Select that tag in GitHub and use only the version as the title. If publication stops after tagging, verify the tagged commit and finish publishing with that same tag. Keep published tags on their original commits.
3. After publication, confirm the new version passes the check and both the ZIP and checksum belong to that version.

Run `git fetch --tags` and then `/usr/bin/python3 -B scripts/release.py` for each new release. It increments the version and build number, packages the application and checks the SHA-256 file. The minor digit rolls over from 9 to 0 and increments the major number. Use `--dry-run` to preview. Repeating the command before tagging reuses the pending version. Run `/usr/bin/python3 -B tests/release_version.py` to check rollover. Subsequent release notes should list only changes since the previous release in both languages.

To rebuild the current version, run `./scripts/package.sh`. It rebuilds the bundle, checks the signature, and writes a ZIP containing only the app plus a separate SHA-256 file under `build/`. Extract it into a temporary directory and run `codesign --verify --deep --strict "Antigravity 账号助手.app"`. Inspect the archive listing. Expected contents are the executable, Info.plist, signature, icons, five Python modules, two localized app-name resources, license and artwork notices. Copy the verified ZIP and checksum into `downloads/`, attach both files to the GitHub Release for the matching tag. Both READMEs link to the latest release.

Keep runtime data outside the release tree. In particular, exclude profile OAuth files, cached email addresses, conversation databases and backups, user preferences, shell configuration and logs. Bug reports should include the version, architecture, reproduction steps and a redacted error. The public build includes the brand icons shown in the demos and invokes its helpers directly without a developer-specific shell proxy function.
