![AgyDesk · Antigravity CLI Account Assistant](docs/assets/banner.png)

# Antigravity Account Assistant

AgyDesk is a macOS menu bar app for people who use multiple Antigravity CLI accounts. Compare remaining quota before choosing an account for your next chat. Open terminals keep running, and each account has its own conversation history and local backups.

**[Download the app and checksum](https://github.com/9Killer/antigravity-account-assistant/releases/latest)** · [Developer guide](docs/development.en.md) · [简体中文](README.md)

[Install](#install) · [Accounts and quota](#accounts) · [Menu bar](#panel) · [Terminal and backups](#terminal) · [Language](#language)

<a id="install"></a>

## Install and prepare your shell

1. On an Apple Silicon Mac running macOS 13 or later, install Xcode Command Line Tools and Antigravity CLI. The assistant looks for `/opt/homebrew/bin/agy` and then `/usr/local/bin/agy`.
2. Under **Assets** on the [latest release](https://github.com/9Killer/antigravity-account-assistant/releases/latest), download the application ZIP and its matching `.sha256` file into an empty folder. Run the verification command below in that folder. Once it prints `OK`, unzip the app and move it to Applications.
3. Open the app to manage accounts. To use the selected account in Terminal, define the `agydesk` function below in your current shell. Repeat this in each new shell or save the function in your shell profile. Running `agy` directly retains the CLI’s usual behavior.

```sh
shasum -a 256 -c AgyDesk-*-arm64.zip.sha256
```

```sh
agydesk() {
  /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
}
```

> The app is ad-hoc signed and is not notarized by Apple. If macOS blocks the download, follow the [source build guide](docs/development.en.md). Intel Macs are untested.

All email addresses and quotas are fictional. The sign-in sheet, system menus, terminal and Finder sequences illustrate the steps without using real authorization codes or chats.

<a id="accounts"></a>

## Accounts and quota

### Sign in with Google

Choose **Sign in** and confirm the Google account in your browser. After authorization, paste the one-time code into the assistant and choose **Finish sign-in**. Click **Refresh** to check the email and plan. If the app asks you to sign in again, get a fresh code from the new authorization page.

<img src="docs/assets/signin-en.gif" width="560" alt="Sign in with Google">

### Add another account

Choose **Add account** to create a separate profile and open the sign-in sheet. Select a different Google account in your browser, finish signing in and refresh. The new tab previews its quota. The original account keeps the green checkmark.

<img src="docs/assets/add-en.gif" width="560" alt="Add another account">

### Read quota and reset times

Select an account and click **Refresh**. The two columns show five-hour and weekly allowances for Gemini and third-party models. Each card shows the remaining percentage, a countdown and the reset time. In the demo, the five-hour Gemini balance changes from 78% to 72% and the timestamp advances from 10:20 to 10:25. A missing value means the CLI did not report it.

<img src="docs/assets/refresh-en.gif" width="560" alt="Read quota and reset times">

### Compare accounts in the main window

Click an email to preview its plan and quota. A blue outline marks the preview. The green checkmark marks the account for new sessions. Choose **Use account** and check that the checkmark moves. Existing chats continue with their original accounts.

<img src="docs/assets/preview-en.gif" width="560" alt="Compare accounts in the main window">

<a id="panel"></a>

## Menu bar

### Switch from the menu bar

Click the assistant icon in the macOS menu bar. Pick an email to preview cached allowances and the last update time. Choose **Use account** to confirm, or click outside the panel to dismiss it and keep the active account.

<img src="docs/assets/menu-switch-en.gif" width="440" alt="Switch from the menu bar">

### Open usage details

Select an account in the panel and click **Usage details**. The main window opens on that account so you can inspect reset times or refresh its data. **Open app** takes you directly back to the main window.

<img src="docs/assets/details-en.gif" width="560" alt="Open usage details">

<a id="terminal"></a>

## Terminal and backups

### Start an isolated project chat

Define the shell shortcut above, enter a project directory and run `agydesk`. The helper reads the checked account at launch. Accounts keep separate histories even when they share a project directory. Leave one terminal running and open another with a different account.

<img src="docs/assets/new-en.gif" width="560" alt="Start an isolated project chat">

### Resume a conversation

Select the original account, return to the same project directory and run `agydesk -c` or `agydesk --continue`. The helper opens that account’s latest available chat for the directory. If there is no valid record, a new chat starts. To open a specific conversation, run `agydesk -r <conversation-id>`. The helper checks that the conversation belongs to the active account.

<img src="docs/assets/resume-en.gif" width="560" alt="Resume a conversation">

### Find a conversation backup

After a managed session exits normally, choose **Backups** to open Finder. Browse by account, project and conversation. The helper checks each SQLite snapshot and keeps the three most recent copies for each combination. If the folder is missing, confirm that the session exited and the CLI reported a conversation ID.

<img src="docs/assets/backup-en.gif" width="560" alt="Find a conversation backup">

<a id="language"></a>

## Interface language

### Choose your interface language

On first launch, the assistant reads the first preferred language in macOS. Chinese selects Simplified Chinese. Other preferences select English. With the app in front, open **Language** in the menu bar. Select **English** or **简体中文** to switch immediately and save the choice. Select **Follow System** to restore automatic selection.

<img src="docs/assets/language-en.gif" width="560" alt="Choose your interface language">

## Privacy and license

Account identifiers, cached quota data and conversation backups stay on your Mac. Isolated profiles can contain CLI login tokens, and backups can contain complete conversations. Keep `~/Library/Application Support/AgyDesk/`, CLI settings, keychain exports and account screenshots private. Sign-in and quota checks still require the CLI to contact its providers.

This independent project is unaffiliated with Google. The source uses the [MIT License](LICENSE). The Antigravity CLI is distributed separately.

## Contributors

**ChatGPT (Codex)** helped write the developer documentation, build scripts, and release notes.
