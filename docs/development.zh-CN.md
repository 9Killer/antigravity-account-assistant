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

## 桌面冒烟测试

确保 PATH 中有 rustc，然后运行 `cargo test --locked`。测试会编译离线模拟 CLI，使用临时档案、示例额度和临时 SQLite 数据库。在 macOS 上另跑 `cargo test --locked --features portable-preview` 检查跨平台字体。

打包后运行 `python3 tests/package_smoke.py` 校验压缩包和可执行文件版本。CI 额外使用 `--gui`，等待八秒后验证主窗口。Windows 使用 wgpu 渲染，macOS 用 CoreGraphics 确认窗口可见，Linux 在 Xvfb 中测试 X11，并安装 x11-utils 和 libxkbcommon-x11-0。Linux 还会在没有显示器时检查命令行版本。测试无需真实 Google 账号。

## 发布流程

每个版本仅对应一个同名的 `vX.Y.Z` 标签和 Release。拉取远端标签后，在 Apple Silicon 上运行 `python3 -B scripts/release.py --check-published` 检查配对，再运行 `python3 -B scripts/release.py` 准备版本。修复版可使用 `python3 -B scripts/release.py --patch` 仅递增末位。次版本从 0 递增到 9 后进位。将中英文改动写入 `docs/releases/vX.Y.Z.md`，与版本文件一起提交。仅修改文档时无需升级版本。

三个系统分别运行 Rust 测试、构建压缩包并解压启动程序检查 `--version`。在 macOS 上将三份 ZIP 和对应的校验文件放到 `build/`，运行 `python3 -B scripts/publish.py --verify-only`。发布前核对摘要、架构、字体、Mac 签名和公开文件清单。首次三段式版本单独复核，后续版本从 main 自动发布。打包时禁止包含账号文件、令牌、私有配置、日志或会话。
