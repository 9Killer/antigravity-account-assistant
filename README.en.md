<p align="center">
  <img src="docs/assets/banner-en.png" width="100%" alt="Antigravity Account Assistant">
</p>

<p align="center">
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest" title="Latest release"><img src="https://img.shields.io/github/v/release/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=Release&amp;color=3674D9&amp;logo=github&amp;logoColor=white" alt="Latest release"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/actions/workflows/release.yml" title="View the desktop build and release status on main"><img src="https://img.shields.io/github/actions/workflow/status/9Killer/antigravity-account-assistant/release.yml?branch=main&amp;style=flat&amp;labelColor=334155&amp;label=Build&amp;logo=githubactions&amp;logoColor=white" alt="View the desktop build and release status on main"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases" title="Total release asset downloads including checksums"><img src="https://img.shields.io/github/downloads/9Killer/antigravity-account-assistant/total?style=flat&amp;labelColor=334155&amp;label=Asset%20downloads&amp;color=138769" alt="Total release asset downloads including checksums"></a>
  <a href="#start"><img src="https://img.shields.io/badge/Platform-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-8253CE?style=flat&amp;labelColor=334155" alt="macOS · Windows · Linux"></a>
  <a href="LICENSE" title="MIT License"><img src="https://img.shields.io/badge/License-MIT-C24686?style=flat&amp;labelColor=334155" alt="MIT License"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/stargazers" title="GitHub stars"><img src="https://img.shields.io/github/stars/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=Stars&amp;color=BE650E&amp;logo=github&amp;logoColor=white" alt="GitHub stars"></a>
</p>

<p align="center"><strong>Preview Antigravity CLI quotas and reset times across accounts from your menu bar or system tray. Switch when you’re ready.</strong></p>

<p align="center"><a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest">Download</a> · <a href="#start">Setup</a> · <a href="#tray">Tray panel</a> · <a href="#labels">Right-click menus</a> · <a href="#resume">Resume a chat</a> · <a href="docs/development.en.md">Development</a> · <a href="README.md">简体中文</a></p>

<p align="center"><img src="docs/assets/refresh-en.gif" width="560" alt="Refresh quotas and check reset times"></p>

<a id="start"></a>

## Quick start

Install [Antigravity CLI](https://antigravity.google/docs/cli-getting-started) and check that your terminal can run `agy login --status` and `agy usage --json`. Download the ZIP for your system and its matching `.zip.sha256` from the **[latest release](https://github.com/9Killer/antigravity-account-assistant/releases/latest)**. Verify the ZIP before extracting it.

| System | Choose | Launch |
| --- | --- | --- |
| macOS 13+ · Apple Silicon | `*-arm64.zip` | Move the app to Applications. The bundle is ad-hoc signed and unnotarized. See [Mac setup](docs/install.en.md) |
| Windows · x64 | `*-windows-x86_64.zip` | Run `agydesk.exe`. Sharing settings requires symlink permission |
| Linux · x64 | `*-linux-x86_64.zip` | Run `chmod +x agydesk && ./agydesk` on a desktop with OpenGL. The tray requires StatusNotifier support |

**Linux dependencies** · The GUI needs a graphical session. On minimal Ubuntu or Debian desktops using X11, install the keyboard libraries with `sudo apt install libxkbcommon0 libxkbcommon-x11-0`. Windows uses wgpu with DirectX 12 support and no longer requires an OpenGL driver.

<details>
<summary>How do I check SHA-256?</summary>

Place just the two files in a folder and run the command for your system there. On Windows, compare the output with the first value in the checksum file, ignoring case. Stop if the values differ.

- macOS · `shasum -a 256 -c *.zip.sha256`
- Windows PowerShell · `(Get-FileHash *.zip -Algorithm SHA256).Hash`
- Linux · `sha256sum -c *.zip.sha256`

</details>

### Ask AI to set up your Mac

> Read https://github.com/9Killer/antigravity-account-assistant/blob/main/docs/install.en.md and follow it to install and verify the assistant on my Mac. Preserve my data and leave sign-in to me.

## Using the assistant

All demos use fictional accounts and sample quotas.

### Refresh quotas

Click **Refresh** to update the selected account. The icon spins and a progress bar appears under the title. If a refresh fails, the app keeps that account’s cached values. Click the error to retry. Cards show limits reported by the CLI and distinguish exhausted weekly quotas from missing data.

### Add an account

If you already signed in through the CLI, try Refresh first. To add another account, click Add account, complete Google sign-in in your browser and return to the app.

<p align="center"><img src="docs/assets/add-en.gif" width="560" alt="Add a second account"></p>

### Preview and switch

Click an account to preview its cached quotas. Choose **Use this account** to switch. The green check marks the account for new sessions. Running terminals keep their original account.

> The assistant reuses local agy settings and tries to copy the latest indexed project conversation into the destination profile on switch. The assistant checks existing copies and leaves them in place. If a conversation is corrupt, the switch stops and the previous account and resume entry stay selected. Only switch between accounts allowed to share conversations and code.

<p align="center"><img src="docs/assets/switch-en.gif" width="560" alt="Preview quotas and confirm the switch"></p>

<a id="tray"></a>

### Menu bar and system tray

Click the tray icon to check cached quotas and reset countdowns. Select an account to preview it, then choose **Use account** to move the green check. Choose **Usage details** to inspect the previewed account in the main window. On some Linux desktops, choose **Accounts and quotas** from the tray menu.

Click × to hide the main window. The assistant keeps running in the menu bar or system tray. Choose **Open app** to return or **Quit** to exit. If the tray is unavailable, × minimizes the window. To exit, open the gear menu and choose **Quit AgyDesk**.

<p align="center"><img src="docs/assets/tray-en.gif" width="560" alt="Preview quotas and confirm the account switch in the tray panel"></p>

<a id="labels"></a>

### Right-click menus

| Right-click | Actions |
| --- | --- |
| A signed-in account in the main window | Choose Plus, Pro, Ultra, Workspace or Enterprise. A check marks the saved label. Choose **Clear label** to restore the plan reported by the CLI. |
| The menu bar or tray icon | Choose **Open AgyDesk** for the main window or **Accounts and quotas** for a preview. **Quit** sits below the divider. |

Labels stay on this device. Changing a label leaves your active account, subscription and limits unchanged. The green check on an account identifies the profile used for new sessions.

<p align="center"><img src="docs/assets/details-en.gif" width="560" alt="Choose a local plan label and check the selection"></p>

<a id="resume"></a>

### Back up and resume

When an interactive session launched through the assistant exits, the app backs up changed conversation databases and keeps up to three copies per session. Click Backups to open the local folder. With the executable on PATH, run `agydesk terminal -c` in the original project folder to resume. If you set up the Mac shell function, use `agydesk -c`.

<p align="center"><img src="docs/assets/backup-en.gif" width="560" alt="Locate backups and resume in the original project"></p>

### Language and motion

Click the Settings gear in the upper right to follow the system language, select Chinese or English, or reduce motion. Narrow windows use one column. macOS uses system fonts. Windows and Linux include Inter and Noto Sans SC.

<p align="center"><img src="docs/assets/language-en.gif" width="560" alt="Change the interface language"></p>

## Contributors

**ChatGPT (Codex)** helped write the developer documentation, build scripts and release notes.

Independent project unaffiliated with Google. Released under the [MIT License](LICENSE).
