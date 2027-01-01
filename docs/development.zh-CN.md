# Rust 桌面版开发指南

[English](development.en.md) · [项目首页](../README.md)

使用稳定版 Rust、Cargo 和本机 C 编译器。Windows 建议使用 MSVC，macOS 安装 Xcode Command Line Tools，Linux 安装构建工具、pkg-config 和桌面 OpenGL 环境。运行时需要支持结构化用量输出的 agy。

- `src/main.rs` 分派图形窗口、`refresh` 与 `terminal`。
- `src/core.rs` 管理本机账号、CLI 子进程、配置链接、SQLite 快照和缓存。切换会在账号间复制最近的本地会话。请用临时目录测试。
- `src/ui.rs` 管理双语界面、额度卡片与托盘。Linux 依赖 StatusNotifier，缺失时仍可使用主窗口。
- `scripts/engine.py` 仅兼容旧版 Mac 终端入口。旧 Swift 和 Python 实现只供回归对照，不打入新版。

```sh
cargo fmt --check
cargo test --locked
cargo build --release --locked
cargo run --locked
```

| OS | Package |
| --- | --- |
| macOS | `./scripts/package.sh` |
| Windows | `python scripts/portable.py windows target/release/agydesk.exe` |
| Linux | `python3 scripts/portable.py linux target/release/agydesk` |

<details>
<summary>旧版开发记录</summary>

# 开发指南

[English](development.en.md) · [项目首页](../README.md)

## 维护项目简介和搜索关键词

功能、平台支持或产品名称变化时，同步检查 GitHub 仓库的 **About**、**Topics** 和中英文 README 开头。

- 简介先写产品名和平台，再说明用户能完成的操作。用自然的中英文描述同一组功能，例如「多账号切换」和「account switching」。
- Topics 优先覆盖产品、用途、平台和技术栈。使用小写英文，多个单词用连字符连接。移除过时标签，避免堆砌同义词或加入无关品牌。
- 对照实际界面核实描述。菜单栏预览显示缓存额度，切换只影响新会话。保留独立项目声明。
- 保存后在 GitHub 仓库首页核对简介和标签，检查两份 README 的导航、徽章和演示。单独更新这些内容无需发版。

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
3. 新档案使用各自的 HOME 和 CLI 文件凭据。兼容已有主账号时，`keychain-account.json` 可指向使用系统 HOME 和钥匙串的账号。助手不会替新用户从钥匙串导出令牌。启动时，各档案读取 macOS 用户的 agy 设置，并复用已有的 MCP、插件和技能配置。查找配置时无需设置钥匙串账号映射。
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

### 自动发布

1. 在 `main` 同步最新改动，运行下面的命令。第一项检查会核对远端标签和公开版本。最后一条命令会更新 `src/Info.plist`、在本机构建并校验安装包。预览时给最后一条加上 `--dry-run`。

   ```sh
   git fetch --tags
   /usr/bin/python3 -B scripts/release.py --check-published
   /usr/bin/python3 -B scripts/release.py
   ```

2. 将应用改动、版本文件和 `docs/releases/vX.Y.md` 一起提交并推送到 `main`。版本说明用 `## 中文` 和 `## English` 两节，只列本次变化。工作流会从 [发布页头模板](../.github/release-header.md) 自动添加横幅、六枚徽章、下载与校验链接、构建源码链接和语言导航。只需写中英文更新内容，省略项目介绍、安装步骤和重复页头。如缺少说明文件或某种语言的内容，工作流会在创建草稿前停止。补齐说明后可在 Actions 中对 `main` 手动运行发布流程。小版本从 0 递增到 9，再进位到下一主版本，如 `v1.9` → `v2.0`。
3. [GitHub Actions](https://github.com/9Killer/antigravity-account-assistant/actions/workflows/release.yml) 在 Apple 芯片的 macOS 环境运行测试，重新构建并进行本地临时签名，解压检查文件清单、签名和架构。工作流先将 ZIP 与 SHA-256 文件上传到草稿，核对两份附件的摘要后再发布。GitHub 在发布时为本次提交创建同名标签。无需手动推送标签、上传附件或配置个人令牌。
4. 等待工作流成功，检查版本页的两个附件和标签指向，再运行前两条命令复核。若上传中断，在 Actions 中重新运行原任务，复用同一提交的草稿。遇到标签冲突或版本不匹配时先排查，避免重新递增版本或移动标签。

只改文档不会发版。修改发布脚本或工作流会触发验证，已发布的版本会跳过上传。可在 Actions 中选择 `main` 手动运行，若当前版本尚未发布且符合规则，此操作会正式发布该版本。

### 本机验证

运行 `./scripts/package.sh` 可按当前版本重新打包。Apple 芯片 Mac 可运行 `/usr/bin/python3 -B scripts/publish.py --verify-only` 检查 `build/` 中的压缩包和校验文件，整个过程不会上传。使用 `/usr/bin/python3 -B tests/release_version.py` 和 `/usr/bin/python3 -B tests/publish.py` 测试版本进位、发布和重试。公开下载以对应的 GitHub Release 附件为准，两个 README 都指向最新发布页。

所有运行数据都应留在发布树之外。特别注意独立档案里的 OAuth 文件、包含邮箱的身份缓存、可能包含完整对话的数据库及备份、用户偏好、shell 配置和日志。报告问题时请提供版本、架构、操作步骤和脱敏错误信息。公开包包含演示中的品牌图标，并直接调用 Python 和 CLI，不读取开发机私有的代理函数。

</details>
