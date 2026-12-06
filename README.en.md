<p align="center">
  <img src="docs/assets/banner-en.png" width="100%" alt="Antigravity Account Assistant">
</p>

<p align="center">
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest" title="Latest release"><img src="https://img.shields.io/github/v/release/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=Release&amp;color=3674D9&amp;logo=github&amp;logoColor=white" alt="Latest release"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases" title="Total release asset downloads including checksums"><img src="https://img.shields.io/github/downloads/9Killer/antigravity-account-assistant/total?style=flat&amp;labelColor=334155&amp;label=Asset%20downloads&amp;color=138769" alt="Total release asset downloads including checksums"></a>
  <a href="#start" title="macOS 13 or later on Apple Silicon"><img src="https://img.shields.io/badge/Platform-macOS%2013%2B%20%C2%B7%20Apple%20Silicon-8253CE?style=flat&amp;labelColor=334155&amp;logo=apple&amp;logoColor=white" alt="macOS 13 or later on Apple Silicon"></a>
  <a href="LICENSE" title="MIT License"><img src="https://img.shields.io/badge/License-MIT-C24686?style=flat&amp;labelColor=334155" alt="MIT License"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/stargazers" title="GitHub stars"><img src="https://img.shields.io/github/stars/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=Stars&amp;color=BE650E&amp;logo=github&amp;logoColor=white" alt="GitHub stars"></a>
</p>

<p align="center"><strong>Compare Antigravity CLI quotas in the macOS menu bar and choose an account for your next chat.</strong></p>

<p align="center"><a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest">Download &amp; verify</a> &nbsp;·&nbsp; <a href="#ai-setup">AI setup</a> &nbsp;·&nbsp; <a href="#start">Quick start</a> &nbsp;·&nbsp; <a href="#guide">Walkthroughs</a> &nbsp;·&nbsp; <a href="docs/development.en.md">Developer guide</a> &nbsp;·&nbsp; <a href="README.md">简体中文</a></p>

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/menu-switch-en.png">
    <img src="docs/assets/menu-switch-en.gif" width="560" alt="The menu bar shows the second account’s quota before the green checkmark moves to it">
  </picture>
</p>

<p align="center"><sub>A blue outline indicates the preview. The green checkmark identifies the active account. All demos use fictional data.</sub></p>

Click the menu bar icon and select an email to see cached quota and the last update. Choose **Use account** to confirm, or click outside the panel to keep your selection unchanged. **Open chats keep their original account.**

<a id="ai-setup"></a>

## Install with an AI assistant

Expand the prompt and use the copy button in the code block. Paste it into an AI assistant that can operate your Mac. It will check prerequisites, install and sign the app, configure your shell and verify the setup. **Enter passwords and Google codes only in their local prompts.**

The ZIP already has an ad-hoc signature. This prompt sets up a dedicated local certificate that you can reuse for updates. For a standard installation, go to [Quick start](#start).

<details>
<summary><strong>Copy the English prompt · Install, sign, configure and verify</strong></summary>

```text
Install and configure Antigravity Account Assistant on my Mac. Use a dedicated
local self-signed code signing certificate and verify the result.
Project https://github.com/9Killer/antigravity-account-assistant
Read the README and developer guide first. If you cannot operate this Mac,
guide me step by step and do not claim that installation is complete.

1. Check for macOS 13+, Apple Silicon, Xcode Command Line Tools and /usr/bin/python3.
Check for the official executable at /opt/homebrew/bin/agy or /usr/local/bin/agy.
Use official installers for missing dependencies. If agy is elsewhere, verify its
origin and ask before adding a non-conflicting symlink. Preserve agy and network
settings. Never print secrets. Stop and explain any platform mismatch.

2. Download the arm64 ZIP and matching .zip.sha256 from the latest stable GitHub
Release into an empty folder. Check that the checksum references only this ZIP.
Run shasum -a 256 -c AgyDesk-*-arm64.zip.sha256 before extracting to a staging folder.
Set APP to the absolute path of the staged Antigravity 账号助手.app.
Confirm the bundle ID is local.agydesk.launcher and run
codesign --verify --deep --strict --verbose=2 "$APP"
Stop on any failed check. Before replacing an existing app, confirm it has quit,
back it up and preserve all accounts, history and preferences.

3. Run security find-identity -v -p codesigning locally to look for a valid
self-signed identity dedicated to this app. If none exists, guide me through
Keychain Access → Certificate Assistant → Create a Certificate. Choose Self Signed
Root and Code Signing, and use the login keychain. If trust is needed, let me
approve only code signing for that certificate. Never grant blanket trust,
export a private key or borrow an unrelated identity. Let me handle system
prompts and passwords. Set IDENTITY to the confirmed identity’s SHA-1 fingerprint.
Sign only the staged copy with
codesign --force --sign "$IDENTITY" --timestamp=none "$APP"
Repeat verification and check the signer. Do not substitute --sign - for
certificate signing. Report any blocker. Keep Gatekeeper and quarantine intact.
Respect macOS warnings. Local self-signing does not provide Apple notarization.

4. Install the verified app at /Applications/Antigravity 账号助手.app and verify again.
Identify my interactive shell and back up its startup file. For zsh or bash,
add this function once, using equivalent syntax for other shells:
agydesk() {
  /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
}
Ask before replacing a conflicting command. Verify that a new shell resolves
both agydesk and the original agy.

5. Open the app. Follow the system language on first install and keep existing
preferences on upgrade. Guide me through Google authorization in my browser.
I will paste the one-time code directly into the app, never into chat.
Refresh and confirm plan, quota and reset times. If needed, guide me through
adding a second account, previewing it and confirming the switch. Let the app
manage isolated profiles and backups. Do not edit account mappings, copy tokens,
read chats, change CLI permissions or send model requests without consent.

6. With my permission, start agydesk in a test directory, exit normally, check
resume with agydesk -c and confirm a snapshot in Backups. Mark checks as pending
if I am signed out or the CLI did not report a conversation ID. Report the install
path, version, checksum, signer status, shell setup, test results and rollback
steps. Redact email addresses, credentials and conversations.
```

</details>

<a id="start"></a>

## Quick start

The download supports **Apple Silicon · macOS 13 or later**. Install Antigravity CLI and Xcode Command Line Tools first. Intel Macs are untested.

**1. Verify and install**

Under **Assets** on the [latest release](https://github.com/9Killer/antigravity-account-assistant/releases/latest), download the app ZIP and its matching `.sha256` file. Save both in an empty folder and run this command there.

```sh
shasum -a 256 -c AgyDesk-*-arm64.zip.sha256
```

Once you see `OK`, unzip the app and move it to Applications. The app is ad-hoc signed and has no Apple notarization. If macOS blocks it, follow the [source build guide](docs/development.en.md).

**2. Sign in and choose an account**

Choose **Sign in**, authorize in your browser and paste the one-time code into the assistant. Choose **Finish sign-in** → **Refresh**. Use **Add account** for another profile. Check which email has the green checkmark.

**3. Start a chat in Terminal**

Define this function in your shell, then run `agydesk` in your project directory. The function lasts for the current shell session. Save it in your shell profile to use it in new terminals.

```sh
agydesk() {
  /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
}
```

> [!IMPORTANT]
> Start chats with `agydesk` to use the account selected in the assistant. Running `agy` directly keeps the CLI’s usual behavior.

<a id="guide"></a>

## Check quota and reset times

Select an email and click **Refresh**. The left column shows five-hour limits and the right shows weekly limits. Each Gemini or third-party card shows the percentage remaining, a countdown and the reset time. A missing value means the CLI did not report a balance.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/refresh-en.png">
    <img src="docs/assets/refresh-en.gif" width="560" alt="Refresh changes the five-hour Gemini balance from 78% to 72% and the update time from 10:20 to 10:25">
  </picture>
</p>

## More walkthroughs

Expand a task for instructions and a GIF. The sign-in sheet, system menus, Terminal and Finder sequences illustrate the workflow.

### Accounts and menu bar

<details>
<summary><strong>Sign in or renew authorization</strong></summary>

Choose **Sign in** and check the Google account in your browser. Paste the one-time code into the assistant. If you see **Sign in again**, use a fresh code from the new authorization page. Refresh to check the email and plan.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/signin-en.png">
    <img src="docs/assets/signin-en.gif" width="560" alt="Paste a one-time code in the sign-in sheet and refresh">
  </picture>
</p>

</details>

<details>
<summary><strong>Add a separate profile</strong></summary>

Choose **Add account** to create a profile and open the sign-in sheet. Select another account in your browser, authorize it and refresh. The new tab shows that account’s quota while the original account keeps the checkmark.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/add-en.png">
    <img src="docs/assets/add-en.gif" width="560" alt="Add a second account and preview its quota">
  </picture>
</p>

</details>

<details>
<summary><strong>Compare and switch in the main window</strong></summary>

Select email tabs to compare plans and balances. Choose **Use account** on the profile you want. Check that the green checkmark moves before starting your next chat.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/preview-en.png">
    <img src="docs/assets/preview-en.gif" width="560" alt="Confirm the account switch without interrupting running chats">
  </picture>
</p>

</details>

<details>
<summary><strong>Open usage details from the menu bar</strong></summary>

Select an email in the panel and choose **Usage details** to see its reset times or refresh the data. **Open app** takes you straight back to the main window.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/details-en.png">
    <img src="docs/assets/details-en.gif" width="560" alt="Go from the panel to the selected account’s quota cards">
  </picture>
</p>

</details>

### Terminal and backups

<details>
<summary><strong>Use two accounts in the same project</strong></summary>

Run `agydesk` in the project directory. Keep that terminal open, switch accounts in the assistant and run `agydesk` in the same directory in another shell with the function defined. Each account keeps its own chat history.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/new-en.png">
    <img src="docs/assets/new-en.gif" width="560" alt="Check the active account and start a project chat">
  </picture>
</p>

</details>

<details>
<summary><strong>Resume the last chat or a specific conversation</strong></summary>

Select the original account and run `agydesk -c` or `agydesk --continue` in the original project directory. If no valid record exists, a new chat starts. Use `agydesk -r <conversation-id>` to open a specific chat. The assistant checks that it belongs to the selected account.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/resume-en.png">
    <img src="docs/assets/resume-en.gif" width="560" alt="Run agydesk -c in the original project directory">
  </picture>
</p>

</details>

<details>
<summary><strong>Find local snapshots in Finder</strong></summary>

After a managed session exits normally, choose **Backups**. Browse by account, project and conversation. Each combination keeps up to three verified SQLite snapshots. If none appear, check that the session exited and the CLI reported its conversation ID.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/backup-en.png">
    <img src="docs/assets/backup-en.gif" width="560" alt="Open the backup folder and locate recent snapshots">
  </picture>
</p>

</details>

### Interface language

<details>
<summary><strong>Choose English, Simplified Chinese or the system preference</strong></summary>

On first launch, a Chinese macOS language preference selects Simplified Chinese. Other preferences select English. With the app in front, open **Language** and choose **English** or **简体中文**. The setting takes effect immediately and stays on this Mac. Choose **Follow System** to restore automatic selection.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/language-en.png">
    <img src="docs/assets/language-en.gif" width="560" alt="Change the interface language in the macOS menu bar">
  </picture>
</p>

</details>

## Privacy and project information

Account identifiers, cached quota and backups stay on this Mac. Sign-in and quota checks require the CLI to contact its providers. Profiles may contain tokens and backups may contain entire conversations. Keep `~/Library/Application Support/AgyDesk/`, CLI settings, keychain exports and account screenshots private.

The assistant looks for `/opt/homebrew/bin/agy` and then `/usr/local/bin/agy`. Antigravity CLI is distributed separately. This independent project is unaffiliated with Google and uses the [MIT License](LICENSE).

## Contributors

**ChatGPT (Codex)** helped write the developer documentation, build scripts and release notes.
