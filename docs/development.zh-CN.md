# 开发指南

[English](development.en.md) · [项目首页](../README.md)

## 从源码构建

构建机需要 macOS、Xcode Command Line Tools、Swift 编译器和系统 Python 3.8 或更高版本。不依赖 pip 或 Swift Package Manager。构建和自动化测试都不需要 Google 账号或真实 CLI。以下命令从仓库根目录执行。

```sh
xcrun swiftc --version
/usr/bin/python3 --version
/usr/bin/python3 -B test_engine.py
/usr/bin/python3 -B tests/language_smoke.py
./scripts/build.sh
open "build/Antigravity 账号助手.app"
```

最后一步会启动应用并访问当前 macOS 用户的助手数据。如要测试首次启动或登录，请用独立的 macOS 测试用户。自动化测试可直接运行，它会创建临时目录和模拟 CLI。

## 代码结构

| 文件 | 职责 |
| --- | --- |
| `src/main.swift`、`src/Views.swift` | AppKit 窗口、菜单栏面板、账号选择，以及用量和重置时间的显示。 |
| `src/login_bridge.py` | 为一次登录启动独立的 `agy acp --login` 子进程，只打开来自 `accounts.google.com` 的 HTTPS 登录网址，通过标准输入传递授权码。 |
| `src/engine.py` | 解析账号 UUID，设置 CLI 环境，启动或恢复会话，用文件锁区分活动会话，调用 SQLite 备份接口。 |
| `src/statusline.py` | 接收 CLI 状态行事件，更新邮箱、套餐及额度缓存，并为当前终端记录需要备份的会话 ID。 |
| `src/probe.py` | 用临时伪终端等待一次 CLI 状态更新，不发送模型提示词。需要重新授权时返回退出码 20。 |
| `scripts/` | 复制图标、编译当前架构、组装并签名应用，生成 ZIP 和 SHA-256。 |

## 登录、切换和退出时发生什么

1. 界面为账号生成随机 UUID。登录窗口把一次性授权码通过管道交给相应 CLI 进程。登录成功后，再次刷新会重新取得身份和额度。
2. 点击账号标签只切换预览。点击应用按钮才会更新本机的 `selected.json`。终端入口在启动时读取这个选择。
3. 新档案使用各自的 HOME 和 CLI 文件凭据。兼容已有主账号时，`keychain-account.json` 可指向使用系统 HOME 和钥匙串的账号。助手不会替新用户从钥匙串导出令牌。存在主账号映射时，其他账号只继承其模型及备用屏幕偏好。权限和可信工作区仍由各档案管理。
4. 会话运行期间，状态行回调记录该终端见过的会话 ID。退出时，助手校验数据库归属，用 SQLite 在线备份生成快照并执行 `PRAGMA quick_check`。同一目录中并行的窗口分别保存各自的会话。

## 测试与排查

`test_engine.py` 使用模拟 CLI、随机 UUID 和临时 SQLite 数据库，覆盖同目录并发、跨账号恢复拒绝、旧版会话目录迁移、备份归属和配置覆盖。真实 Google OAuth、实时额度和旧版 macOS 兼容性需在独立环境人工验证。

| 现象 | 检查 |
| --- | --- |
| 切换后终端仍是旧账号 | 关闭旧会话，再用 README 中的助手入口启动。直接运行原生 CLI 不会读取助手选择。 |
| 刷新后没有额度 | 确认 CLI 可执行且登录有效。退出码 20 表示需重新授权。若 CLI 未上报额度，可在该账号的 CLI 内通过 `/usage` 核对。 |
| 没有会话备份 | 检查会话是否经助手入口启动、是否正常退出，以及 CLI 是否上报了会话 ID。 |
| 找不到解释器或 CLI | 检查 `/usr/bin/python3` 和 README 所列的两个 CLI 路径。常规用法支持系统终端；旧版独立终端登录入口另外依赖 Ghostty。 |

## 发布

**每个正式版本只对应一个 Git 标签和一个 GitHub Release。** 标签名、Release 选中的标签和标题都用 `vX.Y`，例如 `v1.1`。构建号 `CFBundleVersion` 仅在应用内部使用。禁止另建 `v1.1-build.2` 之类的构建标签，也不要为重试、预发布、重新打包或单独修改文档创建标签或 Release。

1. 准备新版本前和发布完成后，都运行 `/usr/bin/python3 -B scripts/release.py --check-published`，核对远端标签和已公开的 Release。检查失败时先排查原因，暂停发布下一版。
2. 将唯一的正式标签指向已验证的发布提交，在 GitHub 发布时选择这个标签，标题只写版本号。若创建标签后发布中断，先核对该标签指向的提交，再用原标签完成发布。保留已发布标签的指向。
3. 发布后确认新版本通过上述检查，并核对安装包和校验文件都属于该版本。

每次对外更新前先运行 `git fetch --tags`，再运行 `/usr/bin/python3 -B scripts/release.py`。脚本根据最新正式标签自动递增版本与构建号，完成打包并校验 SHA-256。小版本从 0 到 9，下一次主版本加一、小版本归零。加 `--dry-run` 可预览。发布标签创建前重复执行会复用待发布版本。使用 `/usr/bin/python3 -B tests/release_version.py` 测试进位。后续发布说明只列出与上一版相比的变化，分别用中英文撰写。

如需按当前版本重新打包，运行 `./scripts/package.sh`，它会从源码重新构建、校验签名、仅压缩应用目录，在 `build/` 生成 ZIP 和校验文件。在临时目录解压后，再用 `codesign --verify --deep --strict "Antigravity 账号助手.app"` 验证。对照清单检查 ZIP，仅应有可执行文件、Info.plist、签名、图标、五个 Python 模块、两份应用名称翻译、许可证和品牌标识说明。将验证过的 ZIP 和校验文件放入 `downloads/`，把两者附到对应标签的 GitHub Release，两份 README 均使用最新发布页的固定链接。

所有运行数据都应留在发布树之外。特别注意独立档案里的 OAuth 文件、包含邮箱的身份缓存、可能包含完整对话的数据库及备份、用户偏好、shell 配置和日志。报告问题时请提供版本、架构、操作步骤和脱敏错误信息。公开包包含演示中的品牌图标，并直接调用 Python 和 CLI，不读取开发机私有的代理函数。
