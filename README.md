<p align="center">
  <img src="docs/assets/banner-zh.png" width="100%" alt="Antigravity 账号助手">
</p>

<p align="center">
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest" title="最新发布版本"><img src="https://img.shields.io/github/v/release/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=%E7%89%88%E6%9C%AC&amp;color=3674D9&amp;logo=github&amp;logoColor=white" alt="最新发布版本"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/actions/workflows/release.yml" title="查看 main 分支的 三端自动构建与发布状态"><img src="https://img.shields.io/github/actions/workflow/status/9Killer/antigravity-account-assistant/release.yml?branch=main&amp;style=flat&amp;labelColor=334155&amp;label=%E8%87%AA%E5%8A%A8%E6%9E%84%E5%BB%BA&amp;logo=githubactions&amp;logoColor=white" alt="查看 main 分支的 三端自动构建与发布状态"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases" title="所有 Release 附件的累计下载次数（含校验文件）"><img src="https://img.shields.io/github/downloads/9Killer/antigravity-account-assistant/total?style=flat&amp;labelColor=334155&amp;label=%E9%99%84%E4%BB%B6%E4%B8%8B%E8%BD%BD&amp;color=138769" alt="所有 Release 附件的累计下载次数（含校验文件）"></a>
  <a href="#start"><img src="https://img.shields.io/badge/Platform-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-8253CE?style=flat&amp;labelColor=334155" alt="macOS · Windows · Linux"></a>
  <a href="LICENSE" title="MIT 开源协议"><img src="https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF-MIT-C24686?style=flat&amp;labelColor=334155" alt="MIT 开源协议"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/stargazers" title="GitHub Star 数量"><img src="https://img.shields.io/github/stars/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=Stars&amp;color=BE650E&amp;logo=github&amp;logoColor=white" alt="GitHub Star 数量"></a>
</p>

<p align="center"><strong>在菜单栏或系统托盘预览多个 Antigravity CLI 账号的额度和重置时间，确认后再切换。</strong></p>

<p align="center"><a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest">下载</a> · <a href="#start">安装</a> · <a href="#tray">托盘切换</a> · <a href="#labels">右键菜单</a> · <a href="#resume">备份与续聊</a> · <a href="docs/development.zh-CN.md">开发指南</a> · <a href="README.en.md">English</a></p>

<p align="center"><img src="docs/assets/refresh-zh.gif" width="560" alt="刷新额度，查看剩余百分比和重置时间"></p>

<a id="start"></a>

## 快速开始

先安装 [Antigravity CLI](https://antigravity.google/docs/cli-getting-started)，确认终端可以运行 `agy login --status` 和 `agy usage --json`。从 **[最新发布页](https://github.com/9Killer/antigravity-account-assistant/releases/latest)** 下载对应 ZIP 和同名的 `.zip.sha256`，校验通过后解压。

| 系统 | 选择文件 | 启动方式 |
| --- | --- | --- |
| macOS 13+ · Apple Silicon | `*-arm64.zip` | 将应用移到「应用程序」。发布包使用临时签名，未公证，详见 [Mac 安装指南](docs/install.zh.md) |
| Windows · x64 | `*-windows-x86_64.zip` | 运行 `agydesk.exe`。共享配置需要符号链接权限 |
| Linux · x64 | `*-linux-x86_64.zip` | 在图形桌面运行 `chmod +x agydesk && ./agydesk`。需要 OpenGL，托盘需支持 StatusNotifier |

**图形环境** · Linux 需要图形桌面。精简版 Ubuntu 或 Debian 使用 X11 时，可运行 `sudo apt install libxkbcommon0 libxkbcommon-x11-0` 补齐键盘运行库。Windows 版使用支持 DirectX 12 的 wgpu 渲染，无需 OpenGL 驱动。

<details>
<summary>如何核对 SHA-256？</summary>

将这一对文件放在单独的目录中，在该目录运行对应命令。Windows 需将输出与校验文件中的第一串字符比对，忽略大小写。如果不一致，请停止安装。

- macOS · `shasum -a 256 -c *.zip.sha256`
- Windows PowerShell · `(Get-FileHash *.zip -Algorithm SHA256).Hash`
- Linux · `sha256sum -c *.zip.sha256`

</details>

### 让 AI 帮你安装（Mac）

> 请阅读 https://github.com/9Killer/antigravity-account-assistant/blob/main/docs/install.zh.md ，按指南在我的 Mac 上安装并验证账号助手，保留现有数据，登录由我完成。

## 使用指南

以下动图均使用示例账号和模拟额度。

### 刷新额度

点击「刷新」后图标旋转，标题下显示进度。刷新失败时保留当前账号的缓存，点击失败提示可重试。卡片只展示 CLI 返回的额度，周额度用尽时会单独提示。

### 添加账号

已有 CLI 登录时先点「刷新」。添加其他账号时，点「添加账号」，在浏览器完成 Google 授权后回到助手。

<p align="center"><img src="docs/assets/add-zh.gif" width="560" alt="添加第二个账号"></p>

### 预览和切换

点击账号标签预览缓存额度，点击「切换到此账号」才会生效。绿色勾选标记新会话使用的账号。已打开的终端继续使用原账号。

> 切换时会复用本机的 agy 配置，并尝试把最近项目的本地会话复制到目标账号。已有同名会话会保留并校验。若会话文件损坏，助手会停止切换，保留原账号和续聊记录。只在允许共享对话和代码的账号之间使用。

<p align="center"><img src="docs/assets/switch-zh.gif" width="560" alt="预览后确认切换"></p>

<a id="tray"></a>

### 菜单栏与系统托盘

点击菜单栏或托盘图标打开紧凑面板，查看各账号的缓存额度和重置倒计时。点击账号可预览，确认切换后绿色勾选才会移动。点「查看用量详情」可在主窗口查看预览账号。部分 Linux 桌面需从托盘菜单选择「账号与额度」。

点击 × 隐藏主窗口，助手继续在后台运行。通过菜单栏或托盘面板选择「打开助手」可返回，选择「退出助手」可结束运行。系统托盘不可用时，× 会最小化窗口。要完全退出，请点击右上角齿轮，选择「退出助手」。

<p align="center"><img src="docs/assets/tray-zh.gif" width="560" alt="在菜单栏面板中预览额度并确认切换"></p>

<a id="labels"></a>

### 右键菜单

| 右击位置 | 可以做什么 |
| --- | --- |
| 主窗口中已登录的账号标签 | 选择 Plus、Pro、Ultra、Workspace 或 Enterprise。勾选表示当前本地备注。点「清除备注」恢复 CLI 返回的套餐名称。 |
| 菜单栏或托盘图标 | 选「打开账号助手」回到主窗口，选「账号与额度」打开预览面板。分隔线下方的「退出」会关闭助手。 |

套餐备注仅保存在这台设备上。修改备注不会切换账号，也不会改变订阅或额度。账号旁的绿色勾选表示新会话会使用该账号。

<p align="center"><img src="docs/assets/details-zh.gif" width="560" alt="设置本地套餐备注并查看勾选状态"></p>

<a id="resume"></a>

### 备份与续聊

通过助手启动的交互会话退出后，助手会备份有变化的会话库，每个会话最多保留三份。点「会话备份」打开本机目录。将可执行文件加入 PATH 后，在原项目目录运行 `agydesk terminal -c` 继续。按 Mac 指南配置过终端函数的用户可直接运行 `agydesk -c`。

<p align="center"><img src="docs/assets/backup-zh.gif" width="560" alt="打开备份并在原项目续聊"></p>

### 语言与动效

点击右上角的齿轮打开设置。界面语言可跟随系统，也可指定为简体中文或英文。需要时可开启「减少动态效果」。窄窗口自动切换为单列。macOS 使用系统字体，Windows 和 Linux 内置 Inter 与 Noto Sans SC。

<p align="center"><img src="docs/assets/language-zh.gif" width="560" alt="切换界面语言"></p>

## 贡献者

**ChatGPT（Codex）** 协助编写开发文档、构建脚本和版本说明。

独立开源项目，与 Google 无隶属关系。采用 [MIT 许可证](LICENSE)。
