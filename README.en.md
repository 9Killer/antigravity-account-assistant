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

<p align="center"><strong>Manage Antigravity CLI accounts, check quotas and reset times, and resume local projects after switching accounts.</strong></p>

<p align="center"><a href="README.md">简体中文</a> · <a href="#start">Quick start</a> · <a href="docs/install.en.md">Mac setup</a> · <a href="docs/development.en.md">Development</a></p>

<p align="center"><img src="docs/assets/refresh-en.gif" width="560" alt="Refresh quotas and check reset times"></p>

<a id="start"></a>

## Quick start

Install [Antigravity CLI](https://antigravity.google/docs/cli-getting-started) and check that your terminal can run `agy login --status` and `agy usage --json`. Download the ZIP for your system and its matching `.zip.sha256` from the **[latest release](https://github.com/9Killer/antigravity-account-assistant/releases/latest)**. Verify the ZIP before extracting it.

| System | Choose | Launch |
| --- | --- | --- |
| macOS 13+ · Apple Silicon | `*-arm64.zip` | Move the app to Applications. The bundle is ad-hoc signed and unnotarized. See [Mac setup](docs/install.en.md) |
| Windows · x64 | `*-windows-x86_64.zip` | Run `agydesk.exe`. Sharing settings requires symlink permission |
| Linux · x64 | `*-linux-x86_64.zip` | Run `chmod +x agydesk && ./agydesk` on a desktop with OpenGL. The tray requires StatusNotifier support |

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

All demos use fictional accounts and sample quotas. The animation above shows Refresh in action. The icon spins and a progress bar appears under the title. If a refresh fails, the app keeps that account’s cached values. Click the error to retry. Cards show limits reported by the CLI and distinguish exhausted weekly quotas from missing data.

### Add an account

If you already signed in through the CLI, try Refresh first. To add another account, click Add account, complete Google sign-in in your browser and return to the app.

<p align="center"><img src="docs/assets/add-en.gif" width="560" alt="Add a second account"></p>

### Preview and switch

Click an account to preview its cached quotas. Choose **Use this account** to switch. The green check marks the account for new sessions. Running terminals keep their original account.

> The assistant reuses local agy settings and tries to copy the latest indexed project conversation into the destination profile on switch. Existing copies are preserved. Only switch between accounts allowed to share conversations and code.

<p align="center"><img src="docs/assets/switch-en.gif" width="560" alt="Preview quotas and confirm the switch"></p>

### Menu bar and system tray

Click the tray icon to check cached quotas and reset countdowns. Select an account to preview it, then choose **Use account** to move the green check. Choose **Usage details** to inspect the previewed account in the main window. On some Linux desktops, choose **Accounts and quotas** from the tray menu.

<p align="center"><img src="docs/assets/tray-en.gif" width="560" alt="Preview quotas and confirm the account switch in the tray panel"></p>

### Label a plan

Right-click an account to set or clear a local plan note. The label only changes what you see. Your subscription and limits stay the same.

<p align="center"><img src="docs/assets/details-en.gif" width="560" alt="Set a local plan note"></p>

### Back up and resume

When an interactive session launched through the assistant exits, the app backs up changed conversation databases and keeps up to three copies per session. Click Backups to open the local folder. With the executable on PATH, run `agydesk terminal -c` in the original project folder to resume. If you set up the Mac shell function, use `agydesk -c`.

<p align="center"><img src="docs/assets/backup-en.gif" width="560" alt="Locate backups and resume in the original project"></p>

### Language and motion

Click the app icon at the top left to follow the system language, select Chinese or English, or reduce motion. Narrow windows use one column. macOS uses system fonts. Windows and Linux include Inter and Noto Sans SC.

<p align="center"><img src="docs/assets/language-en.gif" width="560" alt="Change the interface language"></p>

## Contributors

**ChatGPT (Codex)** helped write the developer documentation, build scripts and release notes.

Independent project unaffiliated with Google. Released under the [MIT License](LICENSE).
