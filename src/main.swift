import AppKit
import CryptoKit

struct Account: Codable {
    let id: String
    // The persisted UUID is stable even when Google changes the display address.
}

final class Controller: NSObject, NSApplicationDelegate, NSPopoverDelegate {
    private let defaults = UserDefaults.standard
    private var accounts: [Account] = []
    private var item: NSStatusItem!
    private let quickPanel = NSPopover()
    private var localPanelMonitor: Any?
    private var globalPanelMonitor: Any?
    private var quickIndex = 0
    private var window: NSWindow!
    private var index = 0
    private var activeID = ""
    private let applyButton = DeskButton()
    private var identities: [String:String] = [:]
    private var probing = Set<String>()
    private var quotaGroups: [(key:String,title:String)] { [(key:"gemini", title:"Gemini"), (key:"3p", title:L("第三方模型", "Third-party models"))] }

    // A Google subscription and the CLI quota tier can have different names.
    // Only an explicit, local note can label a subscription the CLI does not report.
    private func noteKey(_ id:String) -> String? {
        guard let email = identities[id], !email.isEmpty else { return nil }
        let digest = SHA256.hash(data:Data((id + "|" + email.lowercased()).utf8))
        return "subscription." + digest.map { String(format:"%02x",$0) }.joined()
    }

    private func shortPlan(_ name:String) -> String {
        let words = name.lowercased().split { !$0.isLetter && !$0.isNumber }
        for label in ["Ultra", "Pro", "Plus", "Starter", "Free"] where words.contains(Substring(label.lowercased())) {
            return label
        }
        return name
    }

    private func configurePlan(_ chip:AccountChip, id:String, tier:String) {
        let key = noteKey(id)
        let note = key.flatMap { defaults.string(forKey:$0) }
        chip.plan = chip.viewed ? shortPlan(note ?? tier) : ""
        guard let key else { return }
        let menu = NSMenu()
        menu.addItem(withTitle:L("订阅备注（仅本机）","Subscription note (local only)"),action:nil,keyEquivalent:"")
        for name in ["", "Google AI Plus", "Google AI Pro", "Google AI Ultra", "Google Workspace", "Gemini Enterprise"] {
            let item = menu.addItem(withTitle:name.isEmpty ? L("不添加备注","No note") : shortPlan(name),
                                    action:#selector(setNote(_:)),keyEquivalent:"")
            item.target = self
            item.representedObject = [key,name]
            item.state = (note ?? "") == name ? .on : .off
        }
        chip.menu = menu
        if !tier.isEmpty { chip.toolTip = tier }
        if let note {
            chip.toolTip = L("本机订阅备注：","Local subscription note: ") + note + (tier.isEmpty ? "" : " · CLI: " + tier)
        }
    }

    @objc private func setNote(_ sender:NSMenuItem) {
        guard let pair = sender.representedObject as? [String], pair.count == 2 else { return }
        if pair[1].isEmpty { defaults.removeObject(forKey:pair[0]) }
        else { defaults.set(pair[1],forKey:pair[0]) }
        rebuildPicker()
        if quickPanel.isShown { drawQuickPanel() }
    }

    private struct QuotaCard {
        let row: [String:String]
        let title: String
        let index: Int
        let provider: String
        let icons: [String]
    }

    private func quotaCards(_ rows:[[String:String]]) -> [QuotaCard] {
        let periods = [("-5h",L("5 小时","5 hours")),("-weekly",L("本周","Weekly")),
                       ("-daily",L("每日","Daily")),("-monthly",L("每月","Monthly"))]
        var seen = Set<String>()
        let cards = rows.compactMap { row -> QuotaCard? in
            guard let key = row["name"], !key.isEmpty, seen.insert(key).inserted else { return nil }
            let period = periods.first { key.hasSuffix($0.0) }
            let model = String(key.dropLast(period?.0.count ?? 0))
            let group = quotaGroups.firstIndex { $0.key == model }
            let label = group.map { $0 == 1 ? L("第三方模型","Third-party") : quotaGroups[$0].title } ?? model
            let title = label + (period.map { " · " + $0.1 } ?? "")
            let index = (group ?? 2)*2 + (period?.0 == "-weekly" ? 1 : 0)
            return QuotaCard(row:row,title:title,index:index,
                             provider:group == 0 ? "Google" : group == 1 ? "Claude / GPT" : "",
                             icons:group == 0 ? ["gemini-color"] : group == 1 ? ["claude-color","openai"] : [])
        }
        return cards.sorted { ($0.index,$0.title) < ($1.index,$1.title) }
    }

    // Keep the panel bounded even when the provider adds more quota buckets.
    private func installGrid(_ grid:Surface, in host:Surface, height:CGFloat) {
        if grid.frame.height <= height {
            host.addSubview(grid)
        } else {
            let scroll = NSScrollView()
            scroll.drawsBackground = false
            scroll.hasVerticalScroller = true
            scroll.scrollerStyle = .overlay
            put(scroll,in:host,0,0,grid.frame.width,height)
            scroll.documentView = grid
            grid.scroll(.zero)
        }
    }

    private func titleFor(_ account:Account) -> String {
        if let email = identities[account.id], !email.isEmpty { return email }
        return L("待识别的 Google 账号", "Unidentified Google account")
    }

    private func rebuildPicker() {
        chipRow.subviews.forEach { $0.removeFromSuperview() }
        var x: CGFloat = 0
        var selectedFrame = NSRect.zero
        for (position, account) in accounts.enumerated() {
            let chip = AccountChip(title:titleFor(account),target:self,action:#selector(pickAccount(_:)))
            chip.tag = position
            chip.isBordered = false
            chip.viewed = position == index
            chip.applied = account.id == activeID
            configurePlan(chip,id:account.id,tier:viewedPlan)
            chip.setAccessibilityLabel([chip.title, chip.plan, chip.viewed ? L("正在查看", "Previewing") : "", chip.applied ? L("已生效", "Active") : ""].filter { !$0.isEmpty }.joined(separator:L("，", ", ")))
            chip.toolTip = [chip.accessibilityLabel(),chip.toolTip].compactMap { $0 }.joined(separator:" · ")
            let width = chip.preferredWidth
            put(chip,in:chipRow,x,0,width,36)
            if chip.viewed { selectedFrame = chip.frame }
            x += width + 7
        }
        chipRow.frame.size = NSSize(width:max(1,x-7),height:36)
        chipRow.scrollToVisible(selectedFrame)

    }

    private var loginRequired = Set<String>()
    private var probeResults: [String:Int32] = [:]
    private var viewedUsageDate: Date?
    private var switchNotice: (title:String, detail:String)?
    private var switchNoticeTimer: Timer?
    private var loginAccount: String?

    @objc private func refreshUsage() {
        let id = selected.id
        guard loginAccount != id, probing.insert(id).inserted else { return }
        clearSwitchNotice()
        updateActiveBadge()
        run(["probe",id]) { code,message in
            self.finishUsageRefresh(for:id,code:code,message:message)
        }
    }

    private func finishUsageRefresh(for id:String, code:Int32, message:String) {
        if selected.id == id {
            // Read the new snapshot before revealing the timestamp.
            displayUsage(cachedUsage(for:id))
        }
        probing.remove(id)
        probeResults[id] = code
        if code == 20 { loginRequired.insert(id) }
        if code == 0 { loginRequired.remove(id) }
        if selected.id == id {
            feedback.stringValue = code == 20 ? L("此账号需要重新登录。请在浏览器授权后粘贴新的一次性授权码。", "Sign in again in your browser, then paste the new one-time code.") :
                code == 0 ? "" : message
        }
        updateActiveBadge()
        refresh()
    }

    private let chipRow = Surface()
    private let feedback = FooterLabel(labelWithString:"")
    private let status = FooterLabel(labelWithString:"")
    private var viewedPlan = ""
    private let accountStrip = NSScrollView()
    private var refreshHint = RefreshHint()
    private let updatedAt = NSTextField(labelWithString:"")
    private let updateIcon = NSImageView()
    private let updatedAtRow = NSStackView()
    private let usageRows = Surface()
    private var quotaResets: [(reset:QuotaReset, label:NSTextField)] = []
    private var panelQuotaResets: [(reset:QuotaReset, label:NSTextField)] = []
    private let sync = DeskButton()
    private var usageKey = ""
    private var refreshing = false
    private var selected: Account { accounts[index] }
    private let root = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Application Support/AgyDesk")

    func applicationDidFinishLaunching(_ notification: Notification) {
        if let data = defaults.data(forKey: "accounts"), let saved = try? JSONDecoder().decode([Account].self, from: data) {
            accounts = saved
        }
        if accounts.isEmpty {
            accounts = [Account(id: UUID().uuidString.lowercased())]
            persist()
        }
        item = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        if let url = Bundle.main.url(forResource:"menu-mark",withExtension:"svg"),
           let mark = NSImage(contentsOf:url) {
            mark.size = NSSize(width:18,height:18)
            mark.isTemplate = true
            mark.accessibilityDescription = L("Antigravity 账号助手", "Antigravity Account Assistant")
            item.button?.image = mark
        }
        if item.button?.image == nil { item.button?.title = "AG" }
        item.button?.toolTip = L("Antigravity 账号助手", "Antigravity Account Assistant")
        item.button?.target = self
        item.button?.action = #selector(toggleQuickPanel)
        quickPanel.behavior = .transient
        quickPanel.delegate = self
        quickPanel.animates = !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        quickPanel.contentViewController = NSViewController()
        installMenus()
        NotificationCenter.default.addObserver(self, selector:#selector(systemLanguageChanged),
            name:NSLocale.currentLocaleDidChangeNotification, object:nil)
        makeWindow()
        showWindow()
        refresh()
        Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { [weak self] _ in self?.refresh() }
        let resetTimer = Timer(timeInterval:10,repeats:true) { [weak self] _ in self?.updateResetLabels() }
        RunLoop.main.add(resetTimer,forMode:.common)
        RunLoop.main.add(resetTimer,forMode:.eventTracking)
    }

    private func installMenus() {
        let bar = NSMenu()
        let appItem = NSMenuItem(); bar.addItem(appItem)
        let appMenu = NSMenu(title:L("Antigravity 账号助手", "Antigravity Account Assistant")); appItem.submenu = appMenu
        appMenu.addItem(withTitle:L("打开账号助手", "Open Account Assistant"),action:#selector(showWindow),keyEquivalent:"0").target = self
        appMenu.addItem(withTitle:L("退出 Antigravity 账号助手", "Quit Account Assistant"),action:#selector(NSApplication.terminate(_:)),keyEquivalent:"q")
        let edit = NSMenuItem(); bar.addItem(edit)
        let edits = NSMenu(title:L("编辑", "Edit")); edit.submenu = edits
        for (title,action,key) in [(L("剪切", "Cut"),"cut:","x"),(L("拷贝", "Copy"),"copy:","c"),(L("粘贴", "Paste"),"paste:","v"),(L("全选", "Select All"),"selectAll:","a")] {
            edits.addItem(withTitle:title,action:NSSelectorFromString(action),keyEquivalent:key)
        }
        let langItem = NSMenuItem()
        let languages = NSMenu(title:L("语言", "Language"))
        langItem.title = languages.title
        bar.addItem(langItem)
        langItem.submenu = languages
        let choice = defaults.string(forKey:UILanguage.key) ?? "system"
        for (key, title) in [("system", L("跟随系统", "Follow System")), ("zh", "简体中文"), ("en", "English")] {
            let item = languages.addItem(withTitle:title, action:#selector(selectLanguage(_:)), keyEquivalent:"")
            item.target = self
            item.representedObject = key
            item.state = (key == choice) ? .on : .off
        }
        NSApp.mainMenu = bar
    }

    @objc private func selectLanguage(_ sender:NSMenuItem) {
        guard let key = sender.representedObject as? String,
              ["system","zh","en"].contains(key), window.attachedSheet == nil else { return }
        defaults.set(key, forKey:UILanguage.key)
        applyPreferredLanguage()
    }

    @objc private func systemLanguageChanged() {
        DispatchQueue.main.async { [weak self] in self?.applyPreferredLanguage() }
    }

    private func applyPreferredLanguage() {
        guard window.attachedSheet == nil else { return }
        let next = UILanguage.resolve(defaults.string(forKey:UILanguage.key), preferred:Locale.preferredLanguages)
        let changed = next != UILanguage.current
        UILanguage.current = next
        installMenus()
        guard changed else { return }
        item.button?.toolTip = L("Antigravity 账号助手","Antigravity Account Assistant")
        item.button?.image?.accessibilityDescription = item.button?.toolTip
        clearSwitchNotice()
        feedback.stringValue = ""
        status.stringValue = ""
        usageKey = ""
        refreshHint = RefreshHint()
        makeWindow(rebuild:true)
        if quickPanel.isShown { drawQuickPanel() }
        refresh()
    }

    private func persist() {
        defaults.set(try? JSONEncoder().encode(accounts), forKey: "accounts")
    }

    private func put(_ view: NSView, in parent: NSView, _ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat) {
        view.frame = NSRect(x:x,y:y,width:w,height:h)
        parent.addSubview(view)
    }

    private func text(_ title: String, _ size: CGFloat, _ weight: NSFont.Weight = .regular, _ color: NSColor = ink) -> NSTextField {
        let field = NSTextField(labelWithString:title)
        field.font = .systemFont(ofSize:size, weight:weight)
        field.textColor = color
        field.lineBreakMode = .byTruncatingTail
        return field
    }

    private func button(_ title: String, _ symbol: String, _ action: Selector, _ style: ButtonStyle = .neutral) -> DeskButton {
        let b = DeskButton(title:title,target:self,action:action)
        b.style = style; b.symbol = symbol; b.isBordered = false; b.setButtonType(.momentaryPushIn)
        return b
    }

    private func makeWindow(rebuild:Bool = false) {
        if !rebuild {
            window = NSWindow(contentRect:NSRect(x:0,y:0,width:720,height:483),styleMask:[.titled,.closable,.miniaturizable,.fullSizeContentView],backing:.buffered,defer:false)
        }
        window.title = L("Antigravity 账号助手", "Antigravity Account Assistant")
        window.titlebarAppearsTransparent = true
        window.isMovableByWindowBackground = true
        window.isReleasedWhenClosed = false
        if !rebuild { window.center() }
        let page = Surface(); page.fill = canvas; window.contentView = page
        let logo = NSImageView(); logo.image = NSApp.applicationIconImage
        logo.imageScaling = .scaleProportionallyUpOrDown
        put(logo,in:page,27,43,52,52)
        put(text(L("Google 账号", "Accounts"),22,.semibold),in:page,92,42,149,31)
        sync.style = .google; sync.isBordered = false; sync.title = L("刷新", "Refresh")
        sync.symbol = "arrow.triangle.2.circlepath"
        sync.iconTint = adaptive(0x2469D7,0x80B2FF)
        sync.target = self; sync.action = #selector(refreshUsage)
        let backup = button(L("会话备份", "Backups"),"archivebox.fill",#selector(backups),.google)
        backup.iconTint = adaptive(0x21804D,0x83D6A4)
        let add = button(L("添加账号", "Add account"),"google-add",#selector(addAccount),.google)
        let signIn = button(L("Google 登录", "Sign in"),"google-g",#selector(login),.google)
        let controls = [sync, backup, add, signIn]
        let widths = controls.map { $0.minimumTitleWidth }
        let free = 436 - 3 * 8 - widths.reduce(0, +)
        var x: CGFloat = 252
        for (i, control) in controls.enumerated() {
            let width: CGFloat = UILanguage.current == "zh" ? [84,100,108,120][i] :
                (i == 3 ? 688 - x : widths[i] + floor(free/4))
            put(control,in:page,x,51,width,36)
            x += width + 8
        }
        accountStrip.drawsBackground = false; accountStrip.hasHorizontalScroller = true
        accountStrip.scrollerStyle = .overlay; accountStrip.autohidesScrollers = true
        put(accountStrip,in:page,32,111,515,42); accountStrip.documentView = chipRow
        applyButton.style = .primary; applyButton.isBordered = false; applyButton.target = self
        applyButton.action = #selector(accountAction); put(applyButton,in:page,558,111,130,36)
        if !rebuild {
            let file = root.appendingPathComponent("selected.json")
            activeID = (try? Data(contentsOf:file)).flatMap { try? JSONDecoder().decode(String.self,from:$0) } ?? defaults.string(forKey:"selected") ?? accounts[0].id
            index = accounts.firstIndex(where:{$0.id == activeID}) ?? 0
            if !FileManager.default.fileExists(atPath:file.path) { applyAccount() }
        }
        updateSelection()
        let rule = NSBox()
        rule.boxType = .separator
        put(rule,in:page,32,162,655,1)
        let icon = NSImageView()
        icon.image = NSImage(systemSymbolName:"chart.bar.fill",accessibilityDescription:nil)
        icon.contentTintColor = accentInk
        put(icon,in:page,32,178,20,20)
        put(text(L("剩余额度","Remaining quota"),14,.semibold),in:page,60,176,162,24)
        put(usageRows,in:page,32,209,656,262)
        updatedAt.font = quotaTimeFont
        updatedAt.textColor = muted
        updateIcon.contentTintColor = muted
        updatedAtRow.orientation = .horizontal
        updatedAtRow.alignment = .centerY
        updatedAtRow.spacing = 6
        if updatedAtRow.arrangedSubviews.isEmpty {
            updatedAtRow.addArrangedSubview(updateIcon)
            updatedAtRow.addArrangedSubview(updatedAt)
        }
        put(updatedAtRow,in:page,92,73,150,21)
        put(refreshHint,in:page,92,74,116,19)
        updateUsageHeader()
        for label in [status,feedback] {
            label.font = .systemFont(ofSize:12)
            label.textColor = muted
            label.maximumNumberOfLines = 0
            label.cell?.wraps = true
            label.lineBreakMode = .byWordWrapping
            put(label,in:page,32,0,656,19)
            label.onChange = { [weak self] in self?.layoutUsageFooter() }
        }
        layoutUsageFooter()
    }

    private func layoutUsageFooter() {
        guard let page = window?.contentView, feedback.superview === page else { return }
        var nextY = usageRows.frame.maxY + 8
        for label in [status,feedback] {
            label.isHidden = label.stringValue.isEmpty
            if !label.isHidden {
                let size = label.cell?.cellSize(forBounds:NSRect(x:0,y:0,width:656,height:10000))
                let h = max(19,ceil(size?.height ?? 19))
                label.frame = NSRect(x:32,y:nextY,width:656,height:h)
                nextY += h + 1
            }
        }
        let height = nextY + 4
        let change = height - page.bounds.height
        guard change != 0 else { return }
        var frame = window.frame
        frame.origin.y -= change
        frame.size.height += change
        if let screen = window.screen, frame.height < screen.visibleFrame.height {
            frame.origin.y = max(frame.origin.y, screen.visibleFrame.minY)
        }
        window.setFrame(frame,display:window.isVisible)
    }

    private func updateSelection() {
        rebuildPicker()
        displayUsage(cachedUsage(for:selected.id))
        updateActiveBadge()
    }
    private func updateActiveBadge() {
        let id = selected.id
        let applied = id == activeID
        let known = identities[id] != nil
        let needsLogin = loginRequired.contains(id)
        let checking = probing.contains(id)
        let showAction = needsLogin || !applied
        applyButton.isHidden = !showAction
        let stripWidth: CGFloat = showAction ? 515 : 656
        if stripWidth != accountStrip.frame.width {
            accountStrip.setFrameSize(NSSize(width:stripWidth,height:42))
            if let chip = chipRow.subviews.first(where:{ ($0 as? AccountChip)?.viewed == true }) {
                chipRow.scrollToVisible(chip.frame)
            }
        }
        applyButton.symbol = needsLogin ? "arrow.clockwise" : known ? "arrow.right" : ""
        applyButton.isEnabled = loginAccount != id && (needsLogin || (!applied && known))
        applyButton.title = needsLogin ? (known ? L("重新登录", "Sign in again") : L("Google 登录", "Sign in")) :
            known ? L("切换到此账号", "Use account") : L("等待 Google 登录", "Awaiting sign-in")
        applyButton.needsDisplay = true
        sync.isEnabled = !checking && loginAccount != id
        sync.setSpinning(checking)
        sync.setAccessibilityValue(checking ? L("读取中", "Loading") : nil)
        updateUsageHeader()
    }

    @objc private func accountAction() {
        if loginRequired.contains(selected.id) { login() }
        else { applyAccount() }
    }

    @objc private func applyAccount() {
        guard !loginRequired.contains(selected.id), loginAccount != selected.id else { return }
        guard identities[selected.id] != nil || !FileManager.default.fileExists(atPath:root.appendingPathComponent("selected.json").path) else { return }
        do {
            try FileManager.default.createDirectory(at:root,withIntermediateDirectories:true,attributes:[.posixPermissions:0o700])
            try JSONEncoder().encode(selected.id).write(to:root.appendingPathComponent("selected.json"),options:.atomic)
            let switched = activeID != selected.id
            activeID = selected.id
            if switched {
                clearSwitchNotice()
                switchNotice = (L("账号已切换", "Account switched"),L("下次启动 Antigravity CLI 会使用所选账号。", "New CLI sessions will use this account."))
                switchNoticeTimer = Timer.scheduledTimer(withTimeInterval:3,repeats:false) { [weak self] _ in
                    self?.clearSwitchNotice()
                    self?.updateUsageHeader()
                }
            }
            rebuildPicker()
            defaults.set(activeID,forKey:"selected")
            updateActiveBadge()
        } catch {
            clearSwitchNotice()
            switchNotice = (L("切换未完成", "Switch failed"),error.localizedDescription)
            updateUsageHeader()
        }
    }
    @objc private func pickAccount(_ sender:AccountChip) { index = sender.tag; changed() }

    @objc func showWindow() {
        NSApp.activate(ignoringOtherApps: true)
        window.makeKeyAndOrderFront(nil)
    }

    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        showWindow()
        return true
    }

    private func clearSwitchNotice() {
        switchNoticeTimer?.invalidate()
        switchNoticeTimer = nil
        switchNotice = nil
    }

    @objc func changed() {
        clearSwitchNotice()
        updateSelection()
        refresh()
    }

    @objc func addAccount() {
        accounts.append(Account(id:UUID().uuidString.lowercased()))
        persist()
        index = accounts.count-1
        changed()
        login()
    }

    private func run(_ args:[String], done:@escaping (Int32,String)->Void) {
        let path = Bundle.main.url(forResource:"engine",withExtension:"py")!
        let language = UILanguage.current
        DispatchQueue.global().async {
            let process = Process()
            var env = ProcessInfo.processInfo.environment
            env["AGYDESK_LANGUAGE"] = language
            process.environment = env
            let pipe = Pipe()
            process.executableURL = URL(fileURLWithPath:"/usr/bin/python3")
            process.arguments = ["-B", path.path] + args
            process.standardOutput = pipe
            process.standardError = pipe
            do {
                try process.run()
                let data = pipe.fileHandleForReading.readDataToEndOfFile()
                process.waitUntilExit()
                let code = process.terminationStatus
                let message = String(decoding:data,as:UTF8.self).trimmingCharacters(in:.whitespacesAndNewlines)
                DispatchQueue.main.async { done(code,message) }
            } catch {
                DispatchQueue.main.async { done(-1,error.localizedDescription) }
            }
        }
    }

    private func refresh() {
        guard !refreshing else { return }
        refreshing = true
        let requested = selected.id
        run(["state",requested]) { code, text in
            self.refreshing = false
            guard code == 0, let obj = try? JSONSerialization.jsonObject(with: Data(text.utf8)),
                  let state = obj as? [String:Any] else {
                self.status.stringValue = L("无法读取运行状态：", "Cannot read session status: ") + text
                return
            }
            if self.selected.id != requested { self.refresh(); return }
            if let names = state["identities"] as? [String:String], names != self.identities {
                self.identities = names
                self.rebuildPicker()
                self.updateActiveBadge()
            }
            self.displayUsage(self.cachedUsage(for:requested))
            if let count = state["chatCount"] as? Int, count > 1 {
                self.status.stringValue = L("\(count) 个终端会话进行中", "\(count) terminal sessions running")
            } else if let id = state["account"] as? String {
                let logging = state["action"] as? String == "login"
                self.status.stringValue = logging ? L("Google 登录进行中", "Google sign-in in progress") :
                    id == self.activeID ? L("终端会话进行中", "Terminal session running") : L("终端会话进行中 · 退出并重新启动后使用所选账号", "Terminal session running · Restart the session to use the selected account")
            } else {
                self.status.stringValue = ""
            }
        }
    }

    private func cachedUsage(for id:String) -> [String:Any] {
        let file = root.appendingPathComponent("usage").appendingPathComponent(id + ".json")
        guard let data = try? Data(contentsOf:file),
              let snapshot = try? JSONSerialization.jsonObject(with:data) as? [String:Any] else { return [:] }
        return snapshot
    }

    private func addWater(to card:Surface, row:[String:String]?, index:Int) {
        guard row?["availability"] != "disabled",
              let fraction = WaterFill.fraction(for:row?["remaining"]) else { return }
        let water = WaterFill(bounds:card.bounds,radius:card.radius,fraction:fraction,
                              tint:quotaMeterTints[index % quotaMeterTints.count])
        card.addSubview(water)
    }

    private func displayUsage(_ data:[String:Any]) {
        let timestamp = data["updated"] as? Double ?? 0
        let key = selected.id + String(timestamp)
        guard key != usageKey else { return }
        usageKey = key
        let tier = data["plan"] as? String ?? ""
        if viewedPlan != tier {
            viewedPlan = tier
            rebuildPicker()
        }
        let rows = data["rows"] as? [[String:String]] ?? []
        viewedUsageDate = timestamp > 0 ? Date(timeIntervalSince1970:timestamp) : nil
        let cards = quotaCards(rows)
        quotaResets.removeAll()
        usageRows.subviews.forEach { $0.removeFromSuperview() }
        let height = max(127,((cards.count+1)/2)*134-7)
        let grid = Surface(frame:NSRect(x:0,y:0,width:656,height:height))
        usageRows.setFrameSize(NSSize(width:656,height:min(height,261)))
        installGrid(grid,in:usageRows,height:261)
        if cards.isEmpty {
            grid.fill = sidebarFill
            grid.radius = 13
            let message = text(L("暂无额度数据，请刷新或在 CLI 中查看 /usage","No quota data. Refresh or check /usage in the CLI."),13,.medium,muted)
            message.alignment = .center
            put(message,in:grid,12,52,632,24)
        }
        for (i,card) in cards.enumerated() {
            let row = card.row
            let disabled = row["availability"] == "disabled"
            let value = disabled ? "—" : row["remaining"] ?? "—"
            let width:CGFloat = i%2 == 0 && i == cards.count-1 ? 656 : 322
            let box = Surface(); box.fill = quotaCardFills[card.index%4]; box.radius = 13
            put(box,in:grid,CGFloat((i%2)*334),CGFloat((i/2)*134),width,127)
            addWater(to:box,row:row,index:card.index)
            let brands = card.icons
            for (offset,brand) in brands.enumerated() {
                let watermark = NSImageView()
                watermark.image = Bundle.main.url(forResource:brand,withExtension:"png").flatMap(NSImage.init(contentsOf:))
                watermark.imageScaling = .scaleProportionallyUpOrDown
                watermark.alphaValue = 0.22
                put(watermark,in:box,width-73-CGFloat((brands.count-1-offset)*52),27,50,50)
            }
            let title = text(card.title,15,.semibold)
            title.toolTip = card.title
            put(title,in:box,15,10,width-(card.provider.isEmpty ? 30 : 115),22)
            if !card.provider.isEmpty {
                let provider = text(card.provider,12,.medium,muted)
                provider.alignment = .right
                put(provider,in:box,width-105,12,90,17)
            }
            let amount = text(value,30,.semibold)
            amount.font = .monospacedDigitSystemFont(ofSize:31,weight:.semibold)
            amount.toolTip = value
            put(amount,in:box,16,35,width-32,38)
            if disabled || row["remaining"] == nil {
                put(text(disabled ? L("此账号不可用", "Unavailable for this account") : L("未返回额度", "No quota reported"),11,.medium,muted),in:box,15,76,width-30,18)
            }
            let resetLabel = text(disabled ? "" : L("暂无重置时间", "No reset time"),12,.medium,muted)
            resetLabel.font = quotaTimeFont
            put(resetLabel,in:box,15,98,width-30,20)
            if !disabled, let reset = QuotaReset(row["reset"]) {
                quotaResets.append((reset,resetLabel))
            }
        }
        updateResetLabels()
        updateUsageHeader()
        layoutUsageFooter()
    }

    private func updateUsageHeader() {
        let id = selected.id
        let checking = probing.contains(id)
        refreshHint.setRefreshing(checking)
        updatedAtRow.isHidden = checking
        guard !checking else { return }

        var title: String
        let icon: String
        var detail: String? = nil
        if let notice = switchNotice {
            title = notice.title
            icon = notice.title == L("账号已切换", "Account switched") ? "checkmark.circle" : "exclamationmark.circle"
            detail = notice.detail
        } else if loginRequired.contains(id) {
            title = identities[id] == nil ? L("请登录此账号", "Sign in required") : L("此账号需要重新登录", "Sign in again")
            icon = "person.crop.circle.badge.exclamationmark"
        } else if let date = viewedUsageDate {
            let stamp = QuotaUpdateTime.label(for:date)
            title = L("上次更新 ", "Updated ") + stamp
            if (title as NSString).size(withAttributes:[.font:quotaTimeFont]).width > 126 {
                detail = title
                title = stamp
            }
            icon = "clock.arrow.circlepath"
        } else if let result = probeResults[id], result != 0 {
            title = L("刷新失败 · 可重试", "Refresh failed")
            icon = "exclamationmark.circle"
        } else if probeResults[id] == 0 {
            title = L("已登录 · 未返回额度", "No quota reported")
            icon = "tray"
            detail = L("Antigravity CLI 未返回套餐名称和可用额度。", "Antigravity CLI did not report a plan or quota.")
        } else {
            title = L("暂无缓存用量 · 可刷新", "Check usage")
            icon = "tray"
        }
        if updatedAt.stringValue != title {
            updatedAt.stringValue = title
            updateIcon.image = NSImage(systemSymbolName:icon,accessibilityDescription:nil)?
                .withSymbolConfiguration(.init(pointSize:12,weight:.medium))
            let width = ceil(updatedAtRow.fittingSize.width)
            updatedAtRow.setFrameSize(NSSize(width:width,height:21))
        }
        updatedAt.toolTip = detail
    }

    private func updateResetLabels() {
        updateUsageHeader()
        let now = Date()
        for (reset, label) in quotaResets {
            let value = reset.label(at:now)
            if label.stringValue != value { label.stringValue = value }
        }
        guard quickPanel.isShown else { return }
        for (reset, label) in panelQuotaResets {
            let value = reset.label(at:now,compact:true)
            if label.stringValue != value { label.stringValue = value }
        }
    }

    @objc func login() {
        guard window.attachedSheet == nil, loginAccount == nil,
              let helper = Bundle.main.url(forResource:"login_bridge",withExtension:"py") else { return }
        let id = selected.id
        let task = Process()
        let input = Pipe()
        let writer = input.fileHandleForWriting
        _ = fcntl(writer.fileDescriptor, F_SETNOSIGPIPE, 1)
        let alert = NSAlert()
        alert.messageText = L("使用 Google 登录", "Sign in with Google")
        if let email = identities[id] {
            alert.informativeText = L("请在浏览器选择 ", "In your browser, choose ") + email + L("，再把新的一次性授权码粘贴到这里。", " and paste the new one-time code here.")
        } else {
            alert.informativeText = L("在浏览器完成授权，再将 Google 提供的一次性授权码粘贴到这里。", "Authorize in your browser, then paste the one-time code from Google here.")
        }
        let field = NSSecureTextField(frame:NSRect(x:0,y:0,width:340,height:26))
        field.placeholderString = L("一次性授权码", "One-time code")
        field.setAccessibilityLabel(L("Google 一次性授权码", "Google one-time code"))
        alert.accessoryView = field
        alert.addButton(withTitle:L("完成登录", "Finish sign-in"))
        alert.addButton(withTitle:L("取消", "Cancel"))
        alert.window.initialFirstResponder = field
        task.executableURL = URL(fileURLWithPath:"/usr/bin/python3")
        task.arguments = ["-B", helper.path, id]
        task.standardInput = input
        task.standardOutput = FileHandle.nullDevice
        task.standardError = FileHandle.nullDevice
        var cancelled = false
        task.terminationHandler = { process in
            DispatchQueue.main.async {
                if self.window.attachedSheet === alert.window {
                    self.window.endSheet(alert.window,returnCode:.abort)
                }
                try? writer.close()
                self.loginAccount = nil
                self.updateActiveBadge()
                guard !cancelled else { return }
                if process.terminationStatus == 0 {
                    self.feedback.stringValue = L("授权成功。请点击「刷新」读取 Google 邮箱和额度。", "Signed in. Choose Refresh to load your Google email and quota.")
                    self.loginRequired.remove(id)
                    self.probeResults.removeValue(forKey:id)
                    self.identities.removeValue(forKey:id)
                    self.rebuildPicker()
                    self.updateActiveBadge()
                    self.refresh()
                } else {
                    self.feedback.stringValue = L("未完成登录。请重新点 Google 登录，使用新页面提供的授权码。", "Sign-in did not finish. Sign in again and use the code from the new page.")
                }
            }
        }
        do { try task.run() }
        catch { feedback.stringValue = L("无法启动登录进程：", "Cannot start sign-in: ") + error.localizedDescription; return }
        loginAccount = id
        updateActiveBadge()
        func showSheet() {
            alert.beginSheetModal(for:window) { result in
                if result == .alertFirstButtonReturn {
                    let code = field.stringValue.trimmingCharacters(in:.whitespacesAndNewlines)
                    field.stringValue = ""
                    guard code.range(of:"^[A-Za-z0-9/_.~-]{8,2048}$",options:.regularExpression) != nil else {
                        alert.informativeText = L("请粘贴 Google 页面显示的完整授权码。", "Paste the full code shown on the Google page.")
                        if task.isRunning { showSheet() }
                        return
                    }
                    do {
                        try writer.write(contentsOf:Data((code + "\n").utf8))
                        self.feedback.stringValue = L("正在验证授权码…", "Verifying the code…")
                    } catch { self.feedback.stringValue = L("登录窗口已结束，请重新登录。", "The sign-in window closed. Please sign in again.") }
                } else if result != .abort {
                    cancelled = true
                    field.stringValue = ""
                    try? writer.close()
                    self.feedback.stringValue = L("已取消登录。", "Sign-in cancelled.")
                }
            }
        }
        showSheet()
    }
    @objc func backups() {
        let dir = root.appendingPathComponent("backups")
        if FileManager.default.fileExists(atPath:dir.path) { NSWorkspace.shared.open(dir) }
        else {
            showWindow()
            feedback.stringValue = L("首次正常结束会话后，这里会出现经过校验的本地备份。", "Verified backups will appear here after your first managed chat exits normally.")
        }
    }
    @objc private func toggleQuickPanel() {
        if quickPanel.isShown {
            quickPanel.performClose(nil)
            return
        }
        guard let anchor = item.button else { return }
        quickIndex = accounts.firstIndex { $0.id == activeID } ?? index
        drawQuickPanel()
        quickPanel.contentSize = NSSize(width:488,height:330)
        quickPanel.show(relativeTo:anchor.bounds,of:anchor,preferredEdge:.minY)
    }

    func popoverWillShow(_ notification: Notification) {
        let clicks: NSEvent.EventTypeMask = [.leftMouseDown, .rightMouseDown, .otherMouseDown]
        localPanelMonitor = NSEvent.addLocalMonitorForEvents(matching: clicks) { [weak self] event in
            self?.dismissPanelIfOutside(event)
            return event
        }
        globalPanelMonitor = NSEvent.addGlobalMonitorForEvents(matching: clicks) { [weak self] event in
            self?.dismissPanelIfOutside(event)
        }
    }

    private func dismissPanelIfOutside(_ event: NSEvent) {
        guard quickPanel.isShown else { return }
        let point = event.window?.convertPoint(toScreen: event.locationInWindow) ?? event.locationInWindow
        if let anchor = item.button, let window = anchor.window,
           window.convertToScreen(anchor.convert(anchor.bounds, to: nil)).contains(point) {
            return // The status button handles its own toggle.
        }
        if let panelWindow = quickPanel.contentViewController?.view.window,
           panelWindow == event.window || (event.window == nil && panelWindow.frame.contains(point)) {
            return
        }
        quickPanel.close()
    }

    func popoverWillClose(_ notification: Notification) {
        if let localPanelMonitor { NSEvent.removeMonitor(localPanelMonitor) }
        if let globalPanelMonitor { NSEvent.removeMonitor(globalPanelMonitor) }
        localPanelMonitor = nil
        globalPanelMonitor = nil
    }

    @objc private func quickPreview(_ sender:AccountChip) {
        quickIndex = sender.tag
        drawQuickPanel()
    }

    @objc private func quickSwitch() {
        index = quickIndex
        changed()
        applyAccount()
        drawQuickPanel()
    }

    @objc private func quickDetails() {
        index = quickIndex
        changed()
        openFromQuickPanel()
    }

    @objc private func openFromQuickPanel() {
        quickPanel.performClose(nil)
        showWindow()
    }

    private func drawQuickPanel() {
        let account = accounts[quickIndex]
        let data = cachedUsage(for:account.id)
        let tier = data["plan"] as? String ?? ""
        let rows = data["rows"] as? [[String:String]] ?? []
        let page = Surface(frame:NSRect(x:0,y:0,width:488,height:330))
        page.fill = canvas
        panelQuotaResets.removeAll()
        put(text(L("Google 账号", "Accounts"),18,.semibold),in:page,20,20,240,25)
        put(button(L("打开助手", "Open app"),"arrow.up.right",#selector(openFromQuickPanel)),in:page,360,16,108,32)

        let strip = NSScrollView()
        strip.drawsBackground = false
        strip.hasHorizontalScroller = true
        strip.scrollerStyle = .overlay
        let chips = Surface()
        var chipX: CGFloat = 0
        var viewedFrame = NSRect.zero
        for (position, profile) in accounts.enumerated() {
            let chip = AccountChip(title:titleFor(profile),target:self,action:#selector(quickPreview(_:)))
            chip.isBordered = false
            chip.tag = position
            chip.viewed = position == quickIndex
            chip.applied = profile.id == activeID
            configurePlan(chip,id:profile.id,tier:tier)
            let statuses = [chip.title,chip.plan,chip.viewed ? L("正在查看", "Previewing") : "",chip.applied ? L("已生效", "Active") : ""]
            chip.setAccessibilityLabel(statuses.filter { !$0.isEmpty }.joined(separator:L("，", ", ")))
            chip.toolTip = [chip.accessibilityLabel(),chip.toolTip].compactMap { $0 }.joined(separator:" · ")
            put(chip,in:chips,chipX,0,chip.preferredWidth,36)
            if chip.viewed { viewedFrame = chip.frame }
            chipX += chip.preferredWidth + 8
        }
        chips.frame = NSRect(x:0,y:0,width:max(1,chipX-8),height:36)
        strip.documentView = chips
        put(strip,in:page,17,57,454,42)
        chips.scrollToVisible(viewedFrame)

        let heading = L("剩余额度", "Remaining quota")
        let plan = text(heading,14,.semibold)
        plan.toolTip = tier.isEmpty ? heading : tier
        put(plan,in:page,20,111,247,22)
        if let updated = data["updated"] as? Double, updated > 0 {
            let label = text(L("上次更新 ", "Updated ") + QuotaUpdateTime.label(for:Date(timeIntervalSince1970:updated)),11,.medium,muted)
            label.alignment = .right
            put(label,in:page,269,112,199,19)
        }
        if rows.isEmpty {
            let empty = Surface()
            empty.fill = sidebarFill
            empty.radius = 13
            put(empty,in:page,20,143,448,128)
            let message = text(L("暂无缓存用量", "No cached usage yet"),13,.medium,muted)
            message.alignment = .center
            put(message,in:empty,0,54,448,20)
        } else {
            put(usageCards(rows),in:page,20,141,448,136)
        }

        let quit = button(L("退出助手", "Quit"),"power",#selector(NSApplication.terminate(_:)),.destructive)
        quit.target = NSApp
        put(quit,in:page,20,283,102,34)
        let details = button(L("查看用量详情", "Usage details"),"chart.bar",#selector(quickDetails))
        let canSwitch = identities[account.id] != nil && loginAccount != account.id && !loginRequired.contains(account.id)
        let viewingOther = account.id != activeID
        put(details,in:page,viewingOther ? 188 : 340,283,128,34)
        if viewingOther {
            let use = button(L("切换到此账号", "Use account"),"arrow.right",#selector(quickSwitch),.primary)
            use.isEnabled = canSwitch
            put(use,in:page,328,283,140,34)
        }
        quickPanel.contentViewController?.view = page
    }

    private func usageCards(_ rows:[[String:String]]) -> Surface {
        let cards = quotaCards(rows)
        let host = Surface(frame:NSRect(x:0,y:0,width:448,height:136))
        let height = max(130,((cards.count+1)/2)*68-6)
        let grid = Surface(frame:NSRect(x:0,y:0,width:448,height:height))
        installGrid(grid,in:host,height:136)
        let now = Date()
        for (i,entry) in cards.enumerated() {
            let row = entry.row
            let disabled = row["availability"] == "disabled"
            let value = disabled ? "—" : row["remaining"] ?? "—"
            let width:CGFloat = i%2 == 0 && i == cards.count-1 ? 448 : 220
            let h:CGFloat = cards.count <= 2 ? 130 : 62
            let card = Surface()
            card.radius = 11
            card.fill = quotaCardFills[entry.index%4]
            put(card,in:grid,CGFloat(i%2)*228,CGFloat(i/2)*68,width,h)
            addWater(to:card,row:row,index:entry.index)
            let heading = text(entry.title,h > 62 ? 13 : 11,.semibold)
            heading.toolTip = entry.title
            let amount = text(value,13,.semibold)
            amount.font = .monospacedDigitSystemFont(ofSize:h > 62 ? 25 : 13,weight:.semibold)
            amount.toolTip = value
            if h > 62 {
                put(heading,in:card,12,12,width-24,19)
                put(amount,in:card,12,42,width-24,34)
            } else {
                let amountWidth = min(width/2,max(47,ceil(amount.fittingSize.width)+2))
                put(heading,in:card,11,7,width-amountWidth-26,16)
                amount.alignment = .right
                put(amount,in:card,width-11-amountWidth,6,amountWidth,18)
            }
            let reset = disabled ? nil : QuotaReset(row["reset"])
            let message = disabled ? L("此账号不可用","Unavailable for this account") : L("暂无重置时间","No reset time")
            let deadline = text(reset?.label(at:now,compact:true) ?? message,11,.medium,muted)
            deadline.font = .monospacedDigitSystemFont(ofSize:11,weight:.medium)
            put(deadline,in:card,11,h-23,width-22,16)
            if let reset {
                deadline.toolTip = reset.label(at:now)
                panelQuotaResets.append((reset,deadline))
            }
        }
        return host
    }
}

let application = NSApplication.shared
let controller = Controller()
application.setActivationPolicy(.regular)
application.delegate = controller
application.run()
