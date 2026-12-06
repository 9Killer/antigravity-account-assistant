# Antigravity Account Assistant · Mac setup guide

[简体中文](install.zh.md) · [Project](https://github.com/9Killer/antigravity-account-assistant) · [Developer guide](development.en.md)

For an AI assistant with access to the user's Mac. Read the full guide first. Install the public app, sign it with a dedicated local certificate, configure the shell and verify each step. If you cannot operate the Mac, guide the user and explicitly identify unfinished steps.

## 1. Check the environment and protect existing work

- Verify Apple Silicon, macOS 13 or later, Xcode Command Line Tools and a working `/usr/bin/python3`. Stop and explain any platform mismatch.
- Check for the official executable at `/opt/homebrew/bin/agy` or `/usr/local/bin/agy`. Install missing prerequisites from Apple or [Google's official CLI instructions](https://antigravity.google/docs/cli-getting-started). If the CLI is elsewhere, verify its origin and get consent before creating a non-conflicting symlink. Preserve the original `agy`, proxy and network settings.
- Check for an existing installation, an `agydesk` command and active sign-ins or sessions. Keep accounts, history, preferences and custom launch settings intact. Reuse working configuration. Ask before replacing a custom build or conflicting setup.
- The user handles passwords, certificate trust, keychain prompts and Google authorization locally. Never request, copy or upload secrets, private keys, codes or chats. Keep Gatekeeper and quarantine intact. Respect security warnings.

## 2. Download and verify the original application

Use only `9Killer/antigravity-account-assistant`. Default to its [latest stable release](https://github.com/9Killer/antigravity-account-assistant/releases/latest). If the user requests a version, use only the matching `releases/tag/<tag>` in that repository. Confirm the actual tag and filenames.

Download the arm64 application ZIP and its matching `.zip.sha256` file into a new empty directory. Check that there is just one pair and the checksum file contains a single SHA-256 entry for the exact ZIP filename with no path components. Run this in that directory.

```sh
shasum -a 256 -c AgyDesk-*-arm64.zip.sha256
```

Require both exit status zero and `OK`. Check archive paths before extracting with `ditto -x -k` into a separate staging directory. Set `APP` to the absolute path of the staged `Antigravity 账号助手.app`. Check the bundle ID against `local.agydesk.launcher` and the version against the release tag. Record the original signature type.

```sh
plutil -extract CFBundleIdentifier raw "$APP/Contents/Info.plist"
plutil -extract CFBundleShortVersionString raw "$APP/Contents/Info.plist"
codesign --verify --deep --strict --verbose=2 "$APP"
codesign -dv --verbose=4 "$APP"
```

Stop on any failed check. The original bundle is ad-hoc signed. SHA-256 verifies the downloaded ZIP. Local signing changes the app, so keep the original ZIP and checksum.

## 3. Sign with a dedicated local certificate

1. Run `security find-identity -v -p codesigning` locally. Reuse the app's dedicated valid self-signed identity if available. Do not disclose or borrow unrelated identities.
2. If missing, guide the user through Keychain Access → Certificate Assistant → Create a Certificate. Use a unique name such as `Antigravity Assistant Local`, Self Signed Root, Code Signing and the login keychain. If trust is required, let the user approve only code signing for this certificate. Never grant blanket trust. [Apple Certificate Assistant guide](https://support.apple.com/en-mide/guide/keychain-access/kyca8916/mac)
3. Check again for a valid identity with a private key. Set `IDENTITY` to the confirmed identity's SHA-1 fingerprint. Sign only the verified staging copy.

```sh
codesign --force --sign "$IDENTITY" --timestamp=none "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"
codesign -dv --verbose=4 "$APP"
```

Confirm the signer matches the chosen identity. If the identity is unavailable or verification fails, stop before replacing anything and explain the blocker. Do not substitute ad-hoc signing with `--sign -`. Local signing does not provide Apple notarization.

## 4. Install and configure the terminal

Confirm the existing app has quit normally. Back it up with `ditto` to a separate, recoverable location. Avoid merging files into an older bundle. Install the verified copy at `/Applications/Antigravity 账号助手.app`, verify its signature again at the final path and confirm `Contents/Resources/engine.py` exists. Let the user handle any administrator prompts.

Identify the actual interactive shell and back up the startup file before changes. For zsh, check `~/.zshrc`. For bash, verify how the login and interactive files are loaded. Add this function once. Ask before replacing a conflicting definition. Use equivalent syntax for other shells.

```sh
agydesk() {
  /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
}
```

Check the startup file syntax, then verify `command -v agydesk` and `command -v agy` in a new interactive shell. Running `agy` directly retains its original behavior.

## 5. Sign in and test

- Open the app. Check the menu bar icon and main window. Follow the system language on fresh installs and preserve preferences on upgrades. The Language menu offers Simplified Chinese and English.
- Let the user authorize Google in their browser and enter the one-time code directly into the app. Refresh and check the plan, remaining quota and reset times without recording emails or authorization data. If requested, guide the user through adding, previewing and switching accounts. The green checkmark identifies the account for new chats.
- Let the app manage isolated profiles, status callbacks, cached quota and backups. Do not edit account mappings, import tokens, change CLI permissions or designate trusted workspaces for the user.
- With consent, run `agydesk` in a test directory, exit normally, try `agydesk -c` and check Backups for the corresponding snapshot. Never send model requests without consent. Mark checks as pending if login is incomplete, no valid conversation exists or the CLI did not report a conversation ID.

## 6. Report and roll back

Report the path, version, SHA-256, signing status, shell integration, login, quota, resume and backup results. Distinguish completed checks from pending user actions and unverified steps. Redact private data and include backup locations.

To roll back, quit normally, move the new app aside, restore the previous app and shell configuration, then recheck signing and command resolution. For a fresh install, undo only the app and function added here. Preserve accounts, backups and the keychain. Never delete certificates or private keys without consent.
