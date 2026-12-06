![AgyDesk · Antigravity CLI 菜单栏账号助手](docs/assets/agydesk.svg)

# Antigravity 账号助手

如果你用多个账号运行 Antigravity CLI，AgyDesk 可以在 macOS 菜单栏显示每个账号的剩余额度，并为下一次终端会话选择账号。切换后，已打开的对话继续使用原账号。

**[下载 v1.0 · Apple Silicon](https://github.com/9Killer/antigravity-account-assistant/releases/download/v1.0/AgyDesk-1.0-arm64.zip)**　·　[版本说明](https://github.com/9Killer/antigravity-account-assistant/releases/tag/v1.0)　·　[从源码构建](docs/development.zh-CN.md)　·　[English](README.en.md)

适用于 macOS 13 及以上版本。需要单独安装 Antigravity CLI 和 Xcode Command Line Tools。应用界面为简体中文。

### 在主窗口刷新额度

<img src="docs/assets/agydesk-v1-refresh.gif" width="560" alt="点击刷新后，Gemini 五小时剩余额度从 78% 更新到 72%，上次更新时间从 10:20 变为 10:25。">

*账号、邮箱和额度均为示例数据。两段演示使用本机版自带的图标；公开下载包的部分图标外观不同。*

### 从菜单栏切换账号

<img src="docs/assets/agydesk-v1-menu-switch.gif" width="440" alt="从菜单栏选择示例账号，预览额度，然后确认切换。">

点选账号可以先查看额度，点击「切换到此账号」后，勾选标记才会移到该账号。已打开的会话继续使用原账号。动图中的邮箱和额度均为示例。

## 主要功能

| 想做什么 | 怎么操作 |
| --- | --- |
| 查看额度 | 点账号标签预览，再点「刷新」查看 CLI 上报的套餐、剩余额度和重置时间。预览不会切换账号。 |
| 换账号工作 | 点「切换到此账号」，在项目目录用下方命令启动会话。不同账号各自保留对话历史。 |
| 接着上次聊 | 用 `agydesk -c` 继续当前目录下该账号的上次会话。 |
| 找回会话快照 | 通过助手启动的会话正常结束后，点「会话备份」在 Finder 查看。每个账号、项目、会话组合最多保留三份。 |

## 安装与首次运行

1. **准备环境。** 安装提供 `/usr/bin/python3` 的 Xcode Command Line Tools，并单独安装 Antigravity CLI。助手依次查找 `/opt/homebrew/bin/agy` 和 `/usr/local/bin/agy`。
2. **下载并校验。** 从上方下载应用，再将 [SHA-256 文件](https://github.com/9Killer/antigravity-account-assistant/releases/download/v1.0/AgyDesk-1.0-arm64.zip.sha256) 存到同一目录，运行以下命令。看到 `OK` 后，解压并将应用移到「应用程序」。

   ```sh
   shasum -a 256 -c AgyDesk-1.0-arm64.zip.sha256
   ```
3. **登录。** 打开助手，点「Google 登录」，在 Google 页面授权，把一次性授权码填回助手，再点「刷新」。要增加另一个账号，点「添加账号」。
4. **启动会话。** 在项目目录的终端定义以下快捷命令，然后执行 `agydesk`。它只在当前 shell 有效，原有 `agy` 命令保持不变。

   ```sh
   agydesk() {
     /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
   }
   agydesk
   ```

> 下载包仅适用于 Apple Silicon，界面为简体中文。应用采用临时签名，未经 Apple 公证。若系统拦截，可按[开发指南](docs/development.zh-CN.md)从源码构建。Intel Mac 尚未验证。

## 隐私与许可

账号标识、额度缓存和会话备份保存在本机。独立档案中可能包含 CLI 登录令牌，备份中可能包含完整对话。请勿分享 `~/Library/Application Support/AgyDesk/`、CLI 配置、钥匙串导出或带账号信息的截图。登录和刷新额度仍需要 CLI 连接提供商。

这是独立开发的第三方工具，与 Google 无隶属关系。源码采用 [MIT 许可证](LICENSE)，发行包不包含 Antigravity CLI。

## 贡献者

**ChatGPT（Codex）** 协助编写了本项目的开发文档、构建脚本和版本说明。
