# Antigravity 账号助手 · Mac 安装与配置指南

[English](install.en.md) · [项目首页](https://github.com/9Killer/antigravity-account-assistant) · [开发指南](development.zh-CN.md)

供能操作用户 Mac 的 AI 助手执行。目标是安装公开版、用本机专用证书自签、接入终端，并逐项验证。先读完全文再操作。没有本机权限时改为引导用户操作，明确哪些步骤尚未完成。

## 1. 确认环境，保护现有安装

- 检查 Apple Silicon、macOS 13 或更高版本、Xcode Command Line Tools 和可用的 `/usr/bin/python3`。平台不匹配就停止，说明原因。
- 检查 `/opt/homebrew/bin/agy` 或 `/usr/local/bin/agy` 是否为可执行的官方 Antigravity CLI。缺少依赖时从 Apple 或 [Google 官方渠道](https://antigravity.google/docs/cli-getting-started)安装。若 CLI 在其他位置，核实来源并征得用户同意后再创建无冲突的符号链接。保留原有 `agy`、代理和网络设置。
- 检查旧应用、现有 `agydesk` 命令和正在进行的登录或会话。保留账号、历史、偏好和自定义启动方式。已配置且验证通过的项目直接复用。有冲突先询问，避免覆盖用户的定制版。
- 密码、证书信任、钥匙串提示及 Google 授权由用户在本机处理。不要索取、复制或上传凭据、私钥、授权码和对话。不要关闭 Gatekeeper、移除隔离属性或绕过系统警告。

## 2. 下载并验证原始应用

仅从 `9Killer/antigravity-account-assistant` 下载。默认使用[最新正式发布](https://github.com/9Killer/antigravity-account-assistant/releases/latest)。用户指定版本时只使用该仓库 `releases/tag/<标签>` 下的对应版本。确认实际发布标签和附件名称，切勿混用版本。

把同一版本的 arm64 应用 ZIP 和匹配的 `.zip.sha256` 文件下载到新建的空目录。确认只有这一对文件，校验文件仅有一条 SHA-256 记录，文件名准确匹配 ZIP 且不含路径。在该目录执行：

```sh
shasum -a 256 -c AgyDesk-*-arm64.zip.sha256
```

只有退出码为 0 且显示 `OK` 才继续。检查压缩包路径安全后用 `ditto -x -k` 解压到独立临时目录。将 `APP` 设为临时目录内 `Antigravity 账号助手.app` 的绝对路径。核对应用标识为 `local.agydesk.launcher`，版本与发布标签匹配，记录原始签名类型。

```sh
plutil -extract CFBundleIdentifier raw "$APP/Contents/Info.plist"
plutil -extract CFBundleShortVersionString raw "$APP/Contents/Info.plist"
codesign --verify --deep --strict --verbose=2 "$APP"
codesign -dv --verbose=4 "$APP"
```

任何校验失败都停止。原包使用临时签名。SHA-256 用于核对下载的 ZIP，本机重新签署会改变应用内容。保留原始 ZIP 和校验文件。

## 3. 使用专用的本机自签证书

1. 在本机执行 `security find-identity -v -p codesigning`，优先复用该助手原有的有效专用自签身份。不要披露其他身份，不要借用无关证书。
2. 若没有，请指导用户打开「钥匙串访问 → 证书助理 → 创建证书」，使用独立名称，例如 `Antigravity Assistant Local`。身份类型选「自签名根」，证书类型选「代码签名」，保存在登录钥匙串。需要信任时，仅由用户确认针对该证书的代码签名用途，不要全局设为始终信任。[Apple 证书助理说明](https://support.apple.com/en-mide/guide/keychain-access/kyca8916/mac)
3. 再次检查身份。确认其可用且有对应私钥，将该身份的 SHA-1 指纹设为 `IDENTITY`。仅签署已验证的临时副本：

```sh
codesign --force --sign "$IDENTITY" --timestamp=none "$APP"
codesign --verify --deep --strict --verbose=2 "$APP"
codesign -dv --verbose=4 "$APP"
```

检查签名者与所选身份一致。若证书不可用或验证失败，停止替换并说明原因。`--sign -` 是临时签名，不能代替证书自签。自签不等于 Apple 公证。

## 4. 安装和接入终端

确认旧应用已正常退出。用 `ditto` 将旧版备份到独立、可恢复的位置。不要在旧应用包上直接合并文件。将验证过的副本安装到 `/Applications/Antigravity 账号助手.app`，对最终路径重新验签，确认 `Contents/Resources/engine.py` 存在。需要管理员确认时交由用户完成。

识别用户实际使用的交互式 shell，先备份将修改的启动文件。zsh 通常使用 `~/.zshrc`，bash 需确认登录和交互启动文件的加载关系。只添加一次以下函数。遇到不同的同名定义，先询问用户。其他 shell 使用等效语法。

```sh
agydesk() {
  /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
}
```

检查配置文件语法，在新交互式终端中验证 `command -v agydesk` 和 `command -v agy`。直接运行 `agy` 会沿用原有行为。

## 5. 登录和验收

- 打开应用并确认菜单栏图标、主窗口正常。新安装默认跟随系统语言，升级保留原有偏好。可在「语言」中切换简体中文或 English。
- 请用户独立完成浏览器中的 Google 授权，将一次性授权码直接填入助手。验证刷新后的套餐、额度和重置时间，不记录邮箱或授权内容。需要多个账号时再引导添加、预览和切换。绿色勾选代表新会话的账号。
- 让应用自动维护独立档案、状态回调、额度缓存及备份。不要手写账号映射、导入令牌、修改 CLI 权限或替用户决定可信目录。
- 经用户同意后，在测试目录运行 `agydesk`，正常退出，再用 `agydesk -c` 验证续聊，检查「会话备份」中是否有对应快照。未经同意不发送模型请求。未登录、无有效会话或 CLI 未上报会话 ID 时，相应项目标记为待验证。

## 6. 报告与回滚

逐项报告安装路径、版本、SHA-256、签名状态、入口、登录、额度、续聊和备份的实际结果。区分已完成、待用户操作和未验证。只提供脱敏结果及备份位置。

如需回滚，正常退出应用，将本次安装移到独立位置，恢复旧应用和本次修改前的 shell 配置，再复验签名与命令。首次安装只撤回本次新增的应用和函数。保留账号数据、备份及钥匙串，未经用户同意不删除证书或私钥。
