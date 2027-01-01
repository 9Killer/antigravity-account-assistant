<p align="center">
  <img src="docs/assets/banner-zh.png" width="100%" alt="Antigravity 账号助手">
</p>

<p align="center">
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest" title="最新发布版本"><img src="https://img.shields.io/github/v/release/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=%E7%89%88%E6%9C%AC&amp;color=3674D9&amp;logo=github&amp;logoColor=white" alt="最新发布版本"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/actions/workflows/release.yml" title="查看 main 分支的 macOS 自动构建与发布状态"><img src="https://img.shields.io/github/actions/workflow/status/9Killer/antigravity-account-assistant/release.yml?branch=main&amp;style=flat&amp;labelColor=334155&amp;label=%E8%87%AA%E5%8A%A8%E6%9E%84%E5%BB%BA&amp;logo=githubactions&amp;logoColor=white" alt="查看 main 分支的 macOS 自动构建与发布状态"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases" title="所有 Release 附件的累计下载次数（含校验文件）"><img src="https://img.shields.io/github/downloads/9Killer/antigravity-account-assistant/total?style=flat&amp;labelColor=334155&amp;label=%E9%99%84%E4%BB%B6%E4%B8%8B%E8%BD%BD&amp;color=138769" alt="所有 Release 附件的累计下载次数（含校验文件）"></a>
  <a href="#start"><img src="https://img.shields.io/badge/Platform-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux-8253CE?style=flat&amp;labelColor=334155" alt="macOS · Windows · Linux"></a>
  <a href="LICENSE" title="MIT 开源协议"><img src="https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF-MIT-C24686?style=flat&amp;labelColor=334155" alt="MIT 开源协议"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/stargazers" title="GitHub Star 数量"><img src="https://img.shields.io/github/stars/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=Stars&amp;color=BE650E&amp;logo=github&amp;logoColor=white" alt="GitHub Star 数量"></a>
</p>

<p align="center"><strong>用一个窗口管理多个 Antigravity CLI 账号，查看额度与重置时间，切换账号后继续本地项目。</strong></p>

<p align="center"><a href="README.en.md">English</a> · <a href="#start">快速开始</a> · <a href="docs/install.zh.md">Mac 安装</a> · <a href="docs/development.zh-CN.md">开发指南</a></p>

![Rust 桌面版 · 示例账号](docs/assets/rust-zh.png)

<a id="start"></a>

## 快速开始

安装提供 `agy login --status` 和 `agy usage --json` 的 Antigravity CLI，并确认终端能找到它。选择对应平台的构建，核对同名 SHA-256 文件后解压。macOS 发布包在 Releases，其他平台构建由 [Rust desktop](https://github.com/9Killer/antigravity-account-assistant/actions/workflows/desktop.yml) 工作流生成。

| 系统 | 启动方式 | 环境 |
| --- | --- | --- |
| macOS arm64 | 将应用移到「应用程序」并打开 | macOS 13+，本地签名 |
| Windows x86-64 | 运行 `agydesk.exe` | `agy.exe` 在 PATH 中。共享配置需要符号链接权限 |
| Linux x86-64 | 执行 `chmod +x agydesk && ./agydesk` | 图形桌面和 OpenGL。托盘需要 StatusNotifier 支持 |

Windows 和 Linux 已内置 Inter 和 Noto Sans SC，无需安装字体。macOS 沿用系统字体。

1. **登录与刷新**　已有 CLI 登录可先点「刷新」。用「添加账号」打开浏览器登录另一个账号。刷新时按钮旋转，标题下方显示进度。点击刷新失败提示即可重试。只展示 CLI 真实返回的额度，刷新失败时保留同账号上一次的结果。右击账号可添加本地订阅备注。
2. **预览与切换**　点账号标签预览缓存，点「切换到此账号」生效。托盘中点击账号会直接切换。正在运行的终端保持原账号。
3. **继续项目**　切换时，助手会把最近项目的本地会话复制到目标账号目录，同名副本保留原内容。只在允许共享对话和代码的账号之间使用。在原项目目录运行 `agydesk terminal -c`。macOS 下可用下方命令，已接入旧版终端函数的用户可继续使用原命令。
4. **备份与显示**　助手启动的交互会话退出时对更改过的会话库做本机备份，每个会话保留三份。点「会话备份」打开目录。点击左上角应用图标打开设置，可选择语言或减少动态效果。

```sh
"/Applications/Antigravity 账号助手.app/Contents/MacOS/AgyDesk" terminal -c
```

## 一句话让 AI 安装

> 请阅读 https://github.com/9Killer/antigravity-account-assistant/blob/main/docs/install.zh.md ，按指南在我的 Mac 上安装并验证账号助手，保留现有数据，登录由我完成。

<details>
<summary>旧版 macOS 操作动图存档（界面与当前版不同）</summary>

<a id="guide"></a>

## Antigravity CLI 额度查询与重置时间

选中邮箱，点 **刷新**。主窗口和菜单栏会按 Antigravity CLI 返回的额度自动排版。每张卡片标明模型和周期，显示剩余比例或数量及可用的重置时间。只有 Gemini 周额度时会显示一张宽卡。超过四项时可滚动查看。未上报的额度不会显示为零。

**Google 订阅和 CLI 额度档位可能不同。** 例如，Google AI Plus 账号的 CLI 可能返回 `Antigravity Starter Quota`。右键点击邮箱即可添加本机订阅备注，选择 **不添加备注** 可清除。备注只用于识别账号，不会更改权限或额度。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/refresh-zh.png">
    <img src="docs/assets/refresh-zh.gif" width="560" alt="刷新后，Gemini 五小时剩余额度从 78% 变为 72%，更新时间从 10:20 变为 10:25">
  </picture>
</p>

## 更多操作演示

选择下方的操作查看步骤和动图。登录框、系统菜单、终端和访达画面为操作示意。

### 多账号管理与菜单栏切换

<details>
<summary><strong>首次登录或重新授权</strong></summary>

点 **Google 登录**，确认浏览器中的 Google 账号，完成授权后将一次性授权码粘贴回助手。若看到 **重新登录**，请从新的授权页面取得新码。完成后刷新以核对邮箱和套餐。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/signin-zh.png">
    <img src="docs/assets/signin-zh.gif" width="560" alt="在登录窗口粘贴一次性授权码并刷新">
  </picture>
</p>

</details>

<details>
<summary><strong>为另一个账号建立独立档案</strong></summary>

点 **添加账号**，助手会创建档案并打开登录窗口。在浏览器里选择另一个账号，完成授权后刷新。新标签会显示该账号的额度，原账号仍有绿色勾选。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/add-zh.png">
    <img src="docs/assets/add-zh.gif" width="560" alt="添加第二个账号并预览额度">
  </picture>
</p>

</details>

<details>
<summary><strong>在主窗口比较并切换账号</strong></summary>

依次点选邮箱标签，对照套餐与剩余额度。确认要使用的邮箱后，点 **切换到此账号**。绿色勾选移动后，再启动新对话。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/preview-zh.png">
    <img src="docs/assets/preview-zh.gif" width="560" alt="在主窗口确认切换，已有会话不受影响">
  </picture>
</p>

</details>

<details>
<summary><strong>从菜单栏查看完整重置时间</strong></summary>

在面板选中邮箱，点 **查看用量详情**，主窗口会显示这个账号的重置时间，也可以手动刷新。点 **打开助手** 则直接返回主窗口。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/details-zh.png">
    <img src="docs/assets/details-zh.gif" width="560" alt="从面板跳转到所选账号的额度卡片">
  </picture>
</p>

</details>

### 终端会话隔离与自动备份

<details>
<summary><strong>用不同账号在同一项目中工作</strong></summary>

在项目目录运行 `agydesk`。保留这个终端，在助手里切换账号，再打开一个已定义该函数的终端，在同一目录运行 `agydesk`。两个账号分别保存对话历史。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/new-zh.png">
    <img src="docs/assets/new-zh.gif" width="560" alt="核对当前账号后启动项目会话">
  </picture>
</p>

</details>

<details>
<summary><strong>继续上次对话或指定会话</strong></summary>

选回原账号，进入原项目目录，运行 `agydesk -c` 或 `agydesk --continue`。找不到有效记录时会开启新对话。已知会话 ID 时，运行 `agydesk -r <会话ID>`，由助手核对会话归属。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/resume-zh.png">
    <img src="docs/assets/resume-zh.gif" width="560" alt="在原项目目录执行 agydesk -c">
  </picture>
</p>

</details>

<details>
<summary><strong>在访达中查找本地快照</strong></summary>

通过助手启动的会话正常退出后，点 **会话备份**，按账号、项目和会话逐级查找。每组最多保留三份经过校验的 SQLite 快照。若尚无备份，检查会话是否已退出、CLI 是否已上报会话 ID。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/backup-zh.png">
    <img src="docs/assets/backup-zh.gif" width="560" alt="打开备份目录，查看最近的快照">
  </picture>
</p>

</details>

### 界面语言

<details>
<summary><strong>切换中英文或跟随系统</strong></summary>

首次运行时，助手读取 macOS 的首选语言。中文使用简体中文，其他语言使用英文。让助手成为前台应用，在屏幕顶部的 **语言** 菜单选择 **简体中文** 或 **English**。选择立即生效并保存在本机。选 **跟随系统** 可恢复自动识别。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/language-zh.png">
    <img src="docs/assets/language-zh.gif" width="560" alt="在语言菜单中切换界面语言">
  </picture>
</p>

</details>

## 隐私与项目说明

账号标识、额度缓存和备份保存在本机。登录与刷新额度时，CLI 仍需连接服务提供商。账号档案可能包含令牌，备份可能包含完整对话。请勿分享 `~/Library/Application Support/AgyDesk/`、CLI 配置、钥匙串导出文件或带真实账号的截图。

助手依次查找 `/opt/homebrew/bin/agy` 和 `/usr/local/bin/agy`。发行包不包含 Antigravity CLI。本项目独立开发，与 Google 无隶属关系，采用 [MIT 许可证](LICENSE)。


</details>

## 贡献者

**ChatGPT（Codex）** 协助编写开发文档、构建脚本和版本说明。
