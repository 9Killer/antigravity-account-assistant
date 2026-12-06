# Antigravity Account Assistant

[简体中文](README.md) · [Developer guide](docs/development.en.md) · [中文开发指南](docs/development.zh-CN.md)

A macOS menu bar app for people who use more than one Antigravity CLI account. Preview an account’s plan and remaining quota before choosing it for your next terminal session. Sessions already open keep the account they started with. The interface is in Simplified Chinese.

| Task | In the app |
| --- | --- |
| Add an account | Choose 添加账号, authorize on Google's own page, and paste the one-time code into the assistant. |
| Check usage | Choose 刷新 to read the plan, quota buckets, reset times and last update reported by the CLI. Missing values appear as a dash. |
| Switch or resume | Select an account, choose 切换到此账号, and start a session through the terminal entry point below. Pass `-c` to resume that account’s last session in the current project. |
| Find backups | After a managed chat exits normally, choose 会话备份 to open its local SQLite snapshots in Finder. The assistant keeps up to three per account, project and conversation. |

## Install and run

1. Use macOS 13 or later with Xcode Command Line Tools supplying `/usr/bin/python3`. Install the Antigravity CLI separately. The assistant checks `/opt/homebrew/bin/agy`, then `/usr/local/bin/agy`.
2. On Apple Silicon, download the [4.7 application](downloads/AgyDesk-4.7-arm64.zip?raw=1) and its [SHA-256 checksum](downloads/AgyDesk-4.7-arm64.zip.sha256?raw=1). In the download directory, run `shasum -a 256 -c AgyDesk-4.7-arm64.zip.sha256`. The bundle is ad-hoc signed and has no Apple notarization. If Gatekeeper blocks it, [build from source](docs/development.en.md). Intel Macs require a local build and have not been tested.
3. Unzip the application into Applications. Open it, sign in, then choose 刷新 to fetch usage.
4. From your project directory, run the following command. Calling the original CLI directly uses its own environment. The assistant leaves your shell startup files and the installed CLI untouched.

```sh
/usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal
```

For a shorter command in the current shell, define a function. This example resumes a chat.

```sh
agydesk() { /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"; }
agydesk -c
```

## Privacy and license

Account identifiers, usage caches and conversation backups stay on the Mac. The CLI may store login tokens as files inside isolated profiles. Keep `~/Library/Application Support/AgyDesk/`, CLI settings, keychain exports, real conversations and account screenshots private. Google sign-in and usage checks still require the CLI to contact its providers.

This independent project is unaffiliated with Google. Its source is available under the [MIT License](LICENSE). The Antigravity CLI is a separate dependency and is excluded from the download.
