<p align="center">
  <img src="docs/assets/banner-en.png" width="100%" alt="Antigravity Account Assistant">
</p>

<p align="center">
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest" title="Latest release"><img src="https://img.shields.io/github/v/release/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=Release&amp;color=3674D9&amp;logo=github&amp;logoColor=white" alt="Latest release"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/actions/workflows/release.yml" title="View the macOS build and release status on main"><img src="https://img.shields.io/github/actions/workflow/status/9Killer/antigravity-account-assistant/release.yml?branch=main&amp;style=flat&amp;labelColor=334155&amp;label=Build&amp;logo=githubactions&amp;logoColor=white" alt="View the macOS build and release status on main"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases" title="Total release asset downloads including checksums"><img src="https://img.shields.io/github/downloads/9Killer/antigravity-account-assistant/total?style=flat&amp;labelColor=334155&amp;label=Asset%20downloads&amp;color=138769" alt="Total release asset downloads including checksums"></a>
  <a href="#start"><img src="https://img.shields.io/badge/Platform-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-8253CE?style=flat&amp;labelColor=334155" alt="macOS · Windows · Linux"></a>
  <a href="LICENSE" title="MIT License"><img src="https://img.shields.io/badge/License-MIT-C24686?style=flat&amp;labelColor=334155" alt="MIT License"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/stargazers" title="GitHub stars"><img src="https://img.shields.io/github/stars/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=Stars&amp;color=BE650E&amp;logo=github&amp;logoColor=white" alt="GitHub stars"></a>
</p>

<p align="center"><strong>Manage Antigravity CLI accounts, check quotas and reset times, and resume local projects after switching accounts.</strong></p>

<p align="center"><a href="README.md">简体中文</a> · <a href="#start">Quick start</a> · <a href="docs/install.en.md">Mac setup</a> · <a href="docs/development.en.md">Development</a></p>

![Rust desktop with sample accounts](docs/assets/rust-en.png)

<a id="start"></a>

## Quick start

Install Antigravity CLI with `agy login --status` and `agy usage --json` on PATH. Verify the SHA-256 file before extracting the build for your system. Releases contain the Mac package. The [Rust desktop](https://github.com/9Killer/antigravity-account-assistant/actions/workflows/desktop.yml) workflow builds the other platforms.

| System | Open | Requirements |
| --- | --- | --- |
| macOS arm64 | Move the app to Applications | macOS 13+, local signing |
| Windows x86-64 | Run `agydesk.exe` | `agy.exe` on PATH and symlink permission for shared configuration |
| Linux x86-64 | Run `chmod +x agydesk && ./agydesk` | Graphical desktop and OpenGL. Tray integration requires StatusNotifier |

Windows and Linux include Inter and Noto Sans SC. macOS uses native system fonts.

1. **Connect and refresh.** Try Refresh with an existing CLI login. Add account opens browser sign-in for another profile. During refresh the button spins and a progress indicator replaces the timestamp. Click a refresh error to retry. Only reported limits appear. A failed refresh keeps the last data for the same account. Right-click an account to add a local plan note.
2. **Preview and switch.** Select a chip to preview cached quota and choose Use this account to confirm. Tray selections switch immediately. Existing terminals keep their account.
3. **Resume work.** Switching copies the most recent indexed local conversation to the target profile without replacing an existing copy. Only switch between accounts allowed to share code and conversation content. Run `agydesk terminal -c` from the original project. On Mac use the command below or your existing terminal integration.
4. **Backups and display.** Exiting an interactive session started through the assistant snapshots changed databases and retains three copies per conversation. Open Backups to see them. Click the app icon in the upper left for language and reduced motion settings.

```sh
"/Applications/Antigravity 账号助手.app/Contents/MacOS/AgyDesk" terminal -c
```

## AI-assisted Mac setup

> Read https://github.com/9Killer/antigravity-account-assistant/blob/main/docs/install.en.md and follow it to install and verify the assistant on my Mac. Preserve my data and leave sign-in to me.

<details>
<summary>Archived Mac demos of the previous interface</summary>

<a id="guide"></a>

## Check Antigravity CLI quotas and reset times

Select an email and click **Refresh**. The window and menu bar adapt to the quotas reported by Antigravity CLI. Cards show the model, period, remaining percentage or amount, and reset time when available. A single weekly Gemini quota fills one wide card. Scroll to see more than four quotas. Missing quotas are never shown as zero.

**Your Google subscription and CLI quota tier may differ.** For example, the CLI may report `Antigravity Starter Quota` for a Google AI Plus account. Right-click an email to add a local subscription note or choose **No note** to clear it. The note helps identify the account and has no effect on access or quota.

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/refresh-en.png">
    <img src="docs/assets/refresh-en.gif" width="560" alt="Refresh changes the five-hour Gemini balance from 78% to 72% and the update time from 10:20 to 10:25">
  </picture>
</p>

## More walkthroughs

Expand a task for instructions and a GIF. The sign-in sheet, system menus, Terminal and Finder sequences illustrate the workflow.

### Manage multiple accounts and switch from the menu bar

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

### Session isolation and automatic backups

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


</details>

## Contributors

**ChatGPT (Codex)** helped write the developer documentation, build scripts and release notes.
