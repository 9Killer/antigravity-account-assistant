![AgyDesk · Antigravity CLI account assistant for the macOS menu bar](docs/assets/agydesk.svg)

# Antigravity Account Assistant

AgyDesk is a macOS menu bar app for people who use multiple Antigravity CLI accounts. Check each account’s remaining quota and choose one for your next terminal session. Open conversations keep using their original account.

**[Download v1.0 for Apple Silicon](https://github.com/9Killer/antigravity-account-assistant/releases/download/v1.0/AgyDesk-1.0-arm64.zip)** · [Release notes](https://github.com/9Killer/antigravity-account-assistant/releases/tag/v1.0) · [Build from source](docs/development.en.md) · [简体中文](README.md)

Requires macOS 13 or later, Antigravity CLI, and Xcode Command Line Tools. The interface is in Simplified Chinese.

### Refresh quota in the main window

<img src="docs/assets/agydesk-v1-refresh.gif" width="560" alt="Refreshing updates the five-hour Gemini quota from 78% to 72% and the last update from 10:20 to 10:25.">

*The accounts, email addresses and quotas are fictional. Both demos use the icons bundled with the local build. Some icons in the public download look different.*

### Switch accounts from the menu bar

<img src="docs/assets/agydesk-v1-menu-switch.gif" width="440" alt="Previewing a demo account in the menu bar and confirming the switch.">

Select an account to preview its quota. Choose **切换到此账号** (Switch to this account) to move the checkmark and use that account for new sessions. Open chats keep their original account. All email addresses and quotas in this demo are fictional.

## Features

| To do this | Use this workflow |
| --- | --- |
| Check quota | Select an account to preview it. Choose 刷新 (Refresh) for its CLI-reported plan, remaining quota and reset times. Previewing leaves the active account unchanged. |
| Switch accounts | Choose 切换到此账号 (Switch to this account), then start a session in your project directory using the command below. Each account keeps its own chat history. |
| Resume work | Run `agydesk -c` to reopen that account’s last conversation in the current directory. |
| Find a snapshot | After a managed chat exits normally, choose 会话备份 (Chat backups) to open Finder. The assistant keeps up to three snapshots per account, project and conversation. |

## Install and run

1. **Prepare your Mac.** Install Xcode Command Line Tools for `/usr/bin/python3`, and install the Antigravity CLI separately. The assistant looks for `/opt/homebrew/bin/agy`, then `/usr/local/bin/agy`.
2. **Download and verify.** Save the application ZIP and its [SHA-256 file](https://github.com/9Killer/antigravity-account-assistant/releases/download/v1.0/AgyDesk-1.0-arm64.zip.sha256) in the same directory. Run the command below. After it prints `OK`, unzip the application and move it to Applications.

   ```sh
   shasum -a 256 -c AgyDesk-1.0-arm64.zip.sha256
   ```
3. **Sign in.** Open the assistant, choose Google 登录, authorize on Google's page, then paste the one-time code into the assistant and choose 刷新 (Refresh). To add another account, choose 添加账号.
4. **Start a chat.** Define this shortcut in a terminal in your project directory, then run `agydesk`. The function lasts for the current shell session and leaves the original `agy` command unchanged.

   ```sh
   agydesk() {
     /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
   }
   agydesk
   ```

> The download is for Apple Silicon and the interface is in Simplified Chinese. The app is ad-hoc signed and has no Apple notarization. If Gatekeeper blocks the download, follow the [source build instructions](docs/development.en.md). Intel Macs have not been tested.

## Privacy and license

Account identifiers, cached quota data and conversation backups stay on your Mac. Isolated profiles can contain CLI login tokens, and backups can contain complete conversations. Keep `~/Library/Application Support/AgyDesk/`, CLI settings, keychain exports and account screenshots private. Sign-in and quota checks still require the CLI to contact its providers.

This independent project is unaffiliated with Google. The source uses the [MIT License](LICENSE). The Antigravity CLI is distributed separately.

## Contributors

**ChatGPT (Codex)** helped write the developer documentation, build scripts, and release notes.
