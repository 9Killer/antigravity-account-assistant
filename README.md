# Antigravity 账号助手

[English](README.en.md) · [中文开发指南](docs/development.zh-CN.md) · [Developer guide](docs/development.en.md)

在 macOS 菜单栏查看 Antigravity CLI 的账号、套餐和剩余额度。你可以先查看另一个账号的状态，再决定下次终端会话使用哪个账号。已经打开的会话会继续使用启动时的账号。

| 功能 | 使用方式 |
| --- | --- |
| 添加与登录 | 点击「添加账号」，在 Google 官方页面授权，将一次性授权码填入助手窗口。 |
| 查看用量 | 点击「刷新」。界面显示 CLI 上报的额度、重置时间和更新时间。缺少数据时显示占位符。 |
| 切换与继续 | 选中账号，点击「切换到此账号」，然后用下方终端入口启动新会话。加上 `-c` 可继续该账号在当前目录的上次会话。 |
| 查找备份 | 通过助手入口正常结束会话后，点击「会话备份」在 Finder 查看 SQLite 快照。每个账号、项目和会话的组合最多保留三份。 |

## 安装与首次使用

1. 准备 macOS 13 或更高版本、提供 `/usr/bin/python3` 的 Xcode Command Line Tools，以及单独安装并可执行的 Antigravity CLI。助手会在 `/opt/homebrew/bin/agy` 和 `/usr/local/bin/agy` 查找 CLI。
2. Apple Silicon 用户可下载 [4.7 应用压缩包](downloads/AgyDesk-4.7-arm64.zip?raw=1) 和 [SHA-256 校验文件](downloads/AgyDesk-4.7-arm64.zip.sha256?raw=1)。在下载目录运行 `shasum -a 256 -c AgyDesk-4.7-arm64.zip.sha256`。此包采用本地临时签名，未经 Apple 公证。若系统拦截，可按[开发指南](docs/development.zh-CN.md)自行构建。Intel Mac 需自行构建，尚未验证。
3. 解压，将应用移到「应用程序」，打开助手并登录，点击「刷新」。本版本界面为简体中文。
4. 在项目目录运行以下命令。直接调用原生 CLI 会沿用它自己的环境。助手不会修改 shell 启动文件，也不会替换系统里的 `agy`。

```sh
/usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal
```

可将这条命令定义为个人快捷命令，例如在当前 shell 中运行：

```sh
agydesk() { /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"; }
agydesk -c
```

## 隐私与许可

助手将账号标识、用量缓存和会话备份保存在本机。独立档案中的 CLI 登录令牌可能以文件形式保存。不要分享 `~/Library/Application Support/AgyDesk/`、CLI 配置、钥匙串导出、真实会话或带账号信息的截图。Google 登录和用量查询仍需要 CLI 连接相关服务。

本项目是独立开发的第三方工具，与 Google 无隶属关系。项目源码采用 [MIT 许可证](LICENSE)。Antigravity CLI 单独安装，未包含在发行包中。
