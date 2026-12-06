<p align="center">
  <img src="docs/assets/banner-zh.png" width="100%" alt="Antigravity 账号助手">
</p>

<p align="center">
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest" title="最新发布版本"><img src="https://img.shields.io/github/v/release/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=%E7%89%88%E6%9C%AC&amp;color=3674D9&amp;logo=github&amp;logoColor=white" alt="最新发布版本"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/releases" title="所有 Release 附件的累计下载次数（含校验文件）"><img src="https://img.shields.io/github/downloads/9Killer/antigravity-account-assistant/total?style=flat&amp;labelColor=334155&amp;label=%E9%99%84%E4%BB%B6%E4%B8%8B%E8%BD%BD&amp;color=138769" alt="所有 Release 附件的累计下载次数（含校验文件）"></a>
  <a href="#start" title="支持 macOS 13 及以上的 Apple Silicon Mac"><img src="https://img.shields.io/badge/%E5%B9%B3%E5%8F%B0-macOS%2013%2B%20%C2%B7%20Apple%20Silicon-8253CE?style=flat&amp;labelColor=334155&amp;logo=apple&amp;logoColor=white" alt="支持 macOS 13 及以上的 Apple Silicon Mac"></a>
  <a href="LICENSE" title="MIT 开源协议"><img src="https://img.shields.io/badge/%E8%AE%B8%E5%8F%AF-MIT-C24686?style=flat&amp;labelColor=334155" alt="MIT 开源协议"></a>
  <a href="https://github.com/9Killer/antigravity-account-assistant/stargazers" title="GitHub Star 数量"><img src="https://img.shields.io/github/stars/9Killer/antigravity-account-assistant?style=flat&amp;labelColor=334155&amp;label=Stars&amp;color=BE650E&amp;logo=github&amp;logoColor=white" alt="GitHub Star 数量"></a>
</p>

<p align="center"><strong>在菜单栏比较 Antigravity CLI 账号的剩余额度，为下一次对话选择账号。</strong></p>

<p align="center"><a href="https://github.com/9Killer/antigravity-account-assistant/releases/latest">下载与校验</a> &nbsp;·&nbsp; <a href="#ai-setup">AI 安装</a> &nbsp;·&nbsp; <a href="#start">快速开始</a> &nbsp;·&nbsp; <a href="#guide">操作演示</a> &nbsp;·&nbsp; <a href="docs/development.zh-CN.md">开发指南</a> &nbsp;·&nbsp; <a href="README.en.md">English</a></p>

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/menu-switch-zh.png">
    <img src="docs/assets/menu-switch-zh.gif" width="560" alt="从菜单栏预览第二个账号的额度，确认后绿色勾选移到这个账号">
  </picture>
</p>

<p align="center"><sub>蓝框表示正在预览，绿色勾选表示新会话将使用的账号。所有演示均使用示例数据。</sub></p>

点菜单栏图标，选一个邮箱查看缓存额度和更新时间。确认后点 **切换到此账号**。只想比较额度时，点面板外部即可关闭。**已打开的对话继续使用原账号。**

<a id="ai-setup"></a>

## 让 AI 帮你安装与配置

展开后，点击代码块右上角的复制按钮，把整段提示词交给能操作你 Mac 的 AI 助手。它会先检查环境，再安装、自签、配置终端并验证。**密码和 Google 授权码只在本机对应窗口输入。**

下载包已有临时签名。这个提示词会另外配置专用的本机自签证书，适合希望后续更新沿用同一签名身份的用户。普通安装可直接看[快速开始](#start)。

<details>
<summary><strong>复制中文提示词 · 安装、证书自签、配置和验收</strong></summary>

```text
请在我的 Mac 上实际安装并配置 Antigravity 账号助手，完成本机证书自签和验收。
项目 https://github.com/9Killer/antigravity-account-assistant
先阅读项目 README 和开发指南。没有本机操作权限时，改为逐步指导我，不要声称已安装。

1. 检查 macOS 13+、Apple Silicon、Xcode Command Line Tools 和 /usr/bin/python3。
检查 /opt/homebrew/bin/agy 或 /usr/local/bin/agy 是否为可执行的官方 Antigravity CLI。
缺依赖时用官方安装方式。若 agy 只在其他位置，先核实来源，征得同意再创建无冲突的链接。
不要覆盖原有 agy、修改代理或输出密钥。平台不匹配时停止并说明原因。

2. 从该仓库最新正式 Release 下载匹配的 arm64 ZIP 和 .zip.sha256 到同一空目录。
确认校验文件只指向该 ZIP，执行 shasum -a 256 -c AgyDesk-*-arm64.zip.sha256。
只有通过才解压到临时目录。核对应用标识 local.agydesk.launcher，并执行
codesign --verify --deep --strict --verbose=2 "$APP"
其中 APP 是临时目录内 Antigravity 账号助手.app 的绝对路径。任何校验失败都停止。
如已有安装，先确认退出并备份应用和要修改的 shell 配置，保留账号、历史和现有偏好。

3. 先用 security find-identity -v -p codesigning 检查专用于此助手的本机自签身份。
没有时，指导我在“钥匙串访问 → 证书助理 → 创建证书”中创建专用的自签名根证书，
证书类型选“代码签名”，保存在登录钥匙串。如需信任，只由我确认该证书的代码签名用途。
不要全局设为始终信任，不要导出私钥或使用其他项目的证书。由我处理密码和系统弹窗。
确认身份有效后，将其 SHA-1 指纹赋给 IDENTITY，仅对临时副本执行
codesign --force --sign "$IDENTITY" --timestamp=none "$APP"
然后复验签名，核对签名者。不要用 --sign - 代替证书自签。无法完成时说明缺什么。
不要关闭 Gatekeeper、移除隔离属性或绕过安全警告。自签不等于 Apple 公证。

4. 验证成功后安装到 /Applications/Antigravity 账号助手.app，再次验签。
识别实际使用的 shell，备份其启动文件。对 zsh 或 bash 仅添加一次以下函数：
agydesk() {
  /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
}
其他 shell 用等效语法。遇到同名命令先问我。在新终端检查 agydesk 和原 agy 均可解析。

5. 启动助手。新安装默认跟随系统语言，升级保留原选择。指导我在浏览器完成 Google 授权，
由我直接把一次性授权码填入助手，绝不发到聊天。刷新并确认套餐、额度和重置时间。
如需多账号，带我添加第二个账号、预览并确认切换。让助手自动维护独立档案和备份，
不要手写账号映射、复制令牌、读取对话或更改 CLI 权限。未经同意不要发送模型请求。

6. 经我同意，在测试目录用 agydesk 启动会话，正常退出后用 agydesk -c 验证续聊，
在“会话备份”里确认快照。若 CLI 未上报会话 ID 或我尚未登录，列为待验证。
最后报告安装路径、版本、校验、自签、终端入口和各项测试结果，给出回滚步骤。
只列脱敏结果，不展示邮箱、令牌、密码或对话内容。
```

</details>

<a id="start"></a>

## 快速开始

下载包适用于 **Apple Silicon · macOS 13 及以上**。请先安装 Antigravity CLI 和 Xcode Command Line Tools。Intel Mac 尚未验证。

**1. 校验并安装**

在[最新发布页](https://github.com/9Killer/antigravity-account-assistant/releases/latest)的 **Assets** 下载应用 ZIP 和同名的 `.sha256` 文件。把两者放进同一个空目录，在该目录执行以下命令。

```sh
shasum -a 256 -c AgyDesk-*-arm64.zip.sha256
```

看到 `OK` 后解压，将 **Antigravity 账号助手** 移到「应用程序」。下载包采用临时签名，未经 Apple 公证。如遇系统拦截，可按[开发指南](docs/development.zh-CN.md)从源码构建。

**2. 登录并选择账号**

打开助手，点击 **Google 登录**。在浏览器中授权，把一次性授权码粘贴回助手，点击 **完成登录** → **刷新**。需要第二个账号时，点 **添加账号**。核对绿色勾选所在的邮箱。

**3. 从终端启动对话**

在终端中定义下面的函数，再进入项目目录执行 `agydesk`。函数只在当前 shell 中生效。要长期使用，可将它保存到 shell 配置文件。

```sh
agydesk() {
  /usr/bin/python3 -B "/Applications/Antigravity 账号助手.app/Contents/Resources/engine.py" terminal "$@"
}
```

> [!IMPORTANT]
> 通过 `agydesk` 启动的会话才会读取助手中的账号选择。直接运行 `agy` 会沿用 CLI 原有的启动方式。

<a id="guide"></a>

## 查看额度与重置时间

选中邮箱，点 **刷新**。左列是五小时额度，右列是本周额度。每张卡片分别显示 Gemini 或第三方模型的剩余比例、重置倒计时和具体时间。若 CLI 没有返回数据，卡片会显示缺失提示，额度仍可能有剩余。

<p align="center">
  <picture>
    <source type="image/apng" srcset="docs/assets/refresh-zh.png">
    <img src="docs/assets/refresh-zh.gif" width="560" alt="刷新后，Gemini 五小时剩余额度从 78% 变为 72%，更新时间从 10:20 变为 10:25">
  </picture>
</p>

## 更多操作演示

选择下方的操作查看步骤和动图。登录框、系统菜单、终端和访达画面为操作示意。

### 账号与菜单栏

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

### 终端与会话备份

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

## 贡献者

**ChatGPT（Codex）** 协助编写开发文档、构建脚本和版本说明。
