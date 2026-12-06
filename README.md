![AgyDesk · Antigravity CLI 账号助手](docs/assets/banner.png)

# Antigravity 账号助手

AgyDesk 是一款常驻 macOS 菜单栏的 Antigravity CLI 账号助手。你可以先比较各个账号的额度，再决定下一段对话用哪个账号。已经打开的终端可以继续工作，每个账号的历史记录与备份独立保存。

**[下载应用与校验文件](https://github.com/9Killer/antigravity-account-assistant/releases/latest)**　·　[开发指南](docs/development.zh-CN.md)　·　[English](README.en.md)

[安装](#install)　·　[账号与额度](#accounts)　·　[菜单栏](#panel)　·　[终端与备份](#terminal)　·　[语言](#language)

<a id="install"></a>

## 安装与准备

1. 在运行 macOS 13 或更新系统的 Apple Silicon Mac 上，安装 Xcode Command Line Tools 和 Antigravity CLI。助手依次查找 `/opt/homebrew/bin/agy` 和 `/usr/local/bin/agy`。
2. 在[最新发布页](https://github.com/9Killer/antigravity-account-assistant/releases/latest)的 **Assets** 中下载应用 ZIP 和同名的 `.sha256` 文件。将它们放进同一个空目录，在该目录运行下面的命令。确认输出为 `OK` 后再解压，将应用移到「应用程序」。
3. 双击助手即可管理账号。要让终端会话使用助手选中的账号，在当前 shell 中定义下方的 `agydesk` 函数。每次打开新 shell 都需要重新定义，也可以自行将函数保存到 shell 配置文件。直接运行 `agy` 仍使用 CLI 原有的启动方式。

```sh
shasum -a 256 -c AgyDesk-*-arm64.zip.sha256
```

```sh
agydesk() {
  /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
}
```

> 应用采用临时签名，未经 Apple 公证。如遇系统拦截，可按[开发指南](docs/development.zh-CN.md)从源码构建。Intel Mac 尚未验证。

所有动图均使用虚构邮箱和模拟额度。登录框、系统菜单、终端与访达的操作以示意方式呈现，未使用真实授权码或对话。

<a id="accounts"></a>

## 账号与额度

### 登录第一个 Google 账号

打开助手，点击 **Google 登录**。在浏览器中确认账号并授权，将 Google 提供的一次性授权码粘贴回助手，点 **完成登录**。再点 **刷新**，核对邮箱和套餐。如果提示重新登录，请从新的授权页面获取新码。

<img src="docs/assets/signin-zh.gif" width="560" alt="登录第一个 Google 账号">

### 添加其他账号

点击 **添加账号**，助手会建立独立档案并自动打开登录窗口。在浏览器里选择另一个 Google 账号，完成授权后刷新。新标签显示该账号的用量，绿色勾选仍留在原账号上。

<img src="docs/assets/add-zh.gif" width="560" alt="添加其他账号">

### 查看额度与重置时间

选中账号后点 **刷新**。左列显示五小时额度，右列显示本周额度。每列分别列出 Gemini 和第三方模型的剩余比例、重置倒计时和具体时间。示例中 Gemini 五小时额度从 78% 变为 72%，更新时间从 10:20 变为 10:25。若 CLI 没有返回某项数据，卡片会显示缺失提示，不能据此判断额度已用完。

<img src="docs/assets/refresh-zh.gif" width="560" alt="查看额度与重置时间">

### 在主窗口比较账号

点击不同的邮箱标签，对照套餐与剩余额度。蓝色边框表示正在查看的账号，绿色勾选表示新会话将使用的账号。决定切换后，点 **切换到此账号**，确认绿色勾选移动。已打开的会话继续使用原账号。

<img src="docs/assets/preview-zh.gif" width="560" alt="在主窗口比较账号">

<a id="panel"></a>

## 菜单栏

### 从菜单栏快速切换

点 macOS 菜单栏中的助手图标，选择要预览的邮箱。面板会显示缓存的额度和上次更新时间。点 **切换到此账号** 确认，或者直接点面板外部关闭。只查看面板不会改变当前选择。

<img src="docs/assets/menu-switch-zh.gif" width="440" alt="从菜单栏快速切换">

### 从面板打开用量详情

在面板选中一个账号，点 **查看用量详情**，主窗口会定位到该账号，方便查看完整重置时间或手动刷新。点右上角 **打开助手** 则直接回到主窗口。

<img src="docs/assets/details-zh.gif" width="560" alt="从面板打开用量详情">

<a id="terminal"></a>

## 终端与备份

### 在项目中开启独立会话

先按上方说明定义终端快捷命令，再进入项目目录执行 `agydesk`。助手在启动时读取带绿色勾选的账号。即使两个账号使用同一个项目目录，它们的对话历史也分别保存。你可以让原来的终端继续运行，在新终端用另一个账号工作。

<img src="docs/assets/new-zh.gif" width="560" alt="在项目中开启独立会话">

### 继续上次的对话

选回原账号，进入原项目目录，执行 `agydesk -c` 或 `agydesk --continue`。助手会查找该账号在此目录最近使用的会话。找不到有效记录时会启动新对话。已知会话 ID 时可执行 `agydesk -r <会话ID>`，助手会先检查该会话是否属于当前账号。

<img src="docs/assets/resume-zh.gif" width="560" alt="继续上次的对话">

### 查找会话备份

用助手启动会话并正常退出后，点 **会话备份** 在访达中打开备份目录。按账号、项目、会话逐级查找。助手会校验 SQLite 快照，每组最多保留最近三份。首次使用时如果尚无备份，请确认会话已退出，且 CLI 已上报会话 ID。

<img src="docs/assets/backup-zh.gif" width="560" alt="查找会话备份">

<a id="language"></a>

## 界面语言

### 切换界面语言

首次打开时，助手会读取 macOS 的首选语言。中文对应简体中文，其他语言对应英文。让助手成为前台应用，在屏幕顶部的 **语言** 菜单选择 **English** 或 **简体中文**，界面立即更新并记住选择。选 **跟随系统** 即可恢复自动识别。

<img src="docs/assets/language-zh.gif" width="560" alt="切换界面语言">

## 隐私与许可

账号标识、额度缓存和会话备份保存在本机。独立档案中可能包含 CLI 登录令牌，备份中可能包含完整对话。请勿分享 `~/Library/Application Support/AgyDesk/`、CLI 配置、钥匙串导出或带账号信息的截图。登录和刷新额度仍需要 CLI 连接提供商。

这是独立开发的第三方工具，与 Google 无隶属关系。源码采用 [MIT 许可证](LICENSE)，发行包不包含 Antigravity CLI。

## 贡献者

**ChatGPT（Codex）** 协助编写了本项目的开发文档、构建脚本和版本说明。
