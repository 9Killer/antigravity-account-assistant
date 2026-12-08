// The test runner appends this extension to the controller's file for private UI access.
extension Controller {
    func verifyLanguageUI() throws {
        refreshing = true   // No CLI subprocesses or account service calls in this test.
        applicationDidFinishLaunching(Notification(name: NSApplication.didFinishLaunchingNotification))
        let originalAccount = selected.id
        let cfg = root.appendingPathComponent("selected.json")
        let before = try Data(contentsOf:cfg)
        func checkLayout(_ view:NSView) {
            guard !view.isHidden else { return }
            if let button = view as? DeskButton {
                precondition(button.frame.width >= button.minimumTitleWidth,
                             "\(button.title) needs \(button.minimumTitleWidth), has \(button.frame.width)")
            }
            if let label = view as? NSTextField, label.stringValue.hasPrefix("Third-party") {
                precondition(label.fittingSize.width <= label.bounds.width, label.stringValue)
            }
            view.subviews.forEach(checkLayout)
        }
        let usage = root.appendingPathComponent("usage")
        try FileManager.default.createDirectory(at:usage,withIntermediateDirectories:true)
        let sample = ["rows":[["name":"3p-weekly","remaining":"100%"]]]
        try JSONSerialization.data(withJSONObject:sample).write(to:usage.appendingPathComponent(originalAccount + ".json"))
        for (key, refresh, title, quota) in [("en","Refresh","Antigravity Account Assistant","Third-party models"),
                                              ("zh","刷新","Antigravity 账号助手","第三方模型"),
                                              ("en","Refresh","Antigravity Account Assistant","Third-party models")] {
            let menu = NSApp.mainMenu!.items.compactMap(\.submenu).first { m in
                m.items.contains { $0.representedObject as? String == key }
            }!
            selectLanguage(menu.items.first { $0.representedObject as? String == key }!)
            precondition(UILanguage.current == key && defaults.string(forKey:UILanguage.key) == key)
            precondition(sync.title == refresh && window.title == title && quotaGroups[1].title == quota)
            precondition(selected.id == originalAccount && updatedAtRow.arrangedSubviews.count == 2)
            let after = try Data(contentsOf:cfg)
            precondition(after == before)
            activeID = "another-profile"
            for known in [false, true] {
                identities[originalAccount] = known ? "Example" : nil
                for required in [true, false] {
                    if required { loginRequired.insert(originalAccount) }
                    else { loginRequired.remove(originalAccount) }
                    updateActiveBadge()
                    updateUsageHeader()
                    checkLayout(window.contentView!)
                    precondition(updatedAtRow.frame.maxX < sync.frame.minX)
                }
            }
            feedback.stringValue = String(repeating:"Sample sign-in feedback. ",count:10)
            precondition(feedback.frame.height > 19)
            feedback.stringValue = ""
            quickIndex = index
            func labels(_ view:NSView) -> [String] {
                let value = (view as? NSButton)?.title ?? (view as? NSTextField)?.stringValue ?? ""
                return [value] + view.subviews.flatMap(labels)
            }
            func waterCount(_ view:NSView) -> Int {
                (view is WaterFill ? 1 : 0) + view.subviews.map(waterCount).reduce(0,+)
            }
            let weekly = ["name":"gemini-weekly","remaining":"100%"]
            let five = ["name":"gemini-5h","remaining":"0%"]
            let third = ["name":"3p-weekly","remaining":"63%"]
            let disabled = ["name":"3p-5h","availability":"disabled"]
            let extra = ["name":"new-model-daily","remaining":"42"]
            let regular = [third,weekly,disabled,five]
            let cases: [(String,[[String:String]],Int)] = [
                ("Antigravity Starter Quota",[weekly],1), ("Google AI Plus",[weekly,five],2),
                ("Google AI Pro",regular,3), ("Google AI Ultra",[weekly,five,third],3),
                ("Google Workspace",[extra],0),("Gemini Enterprise",regular+[extra],3),
                ("Unknown tier with a very long provider name",[weekly,weekly],1), ("",[],0)]
            identities[originalAccount] = "demo@example.com"
            for (i,fixture) in cases.enumerated() {
                let data:[String:Any] = ["plan":fixture.0,"rows":fixture.1,"updated":Double(100+i)]
                try JSONSerialization.data(withJSONObject:data).write(to:usage.appendingPathComponent(originalAccount + ".json"))
                displayUsage(data)
                drawQuickPanel()
                let panel = quickPanel.contentViewController!.view
                checkLayout(panel)
                checkLayout(window.contentView!)
                let panelLabels = labels(panel)
                precondition(panelLabels.contains(key == "en" ? "Open app" : "打开助手"))
                precondition(waterCount(panel) == fixture.2 && waterCount(usageRows) == fixture.2)
                precondition(usageRows.frame.height <= 261)
                if i == 0 {
                    let weeklyTitle = key == "en" ? "Gemini · Weekly" : "Gemini · 本周"
                    for view in [panel,usageRows] {
                        precondition(labels(view).contains(weeklyTitle))
                        precondition(!labels(view).contains("—"))
                    }
                    precondition(usageRows.frame.height == 127)
                    precondition(shortPlan(fixture.0) == "Starter")
                    precondition(shortPlan("Google AI Pro") == "Pro" && shortPlan("Antigravity Ultra Quota") == "Ultra")
                    let chip = chipRow.subviews.compactMap { $0 as? AccountChip }.first!
                    setNote(chip.menu!.item(withTitle:"Plus")!)
                    let marked = chipRow.subviews.compactMap { $0 as? AccountChip }.first!
                    precondition(marked.plan == "Plus" && viewedPlan == fixture.0)
                    let initialKey = noteKey(originalAccount)
                    identities[originalAccount] = "different@example.org"
                    precondition(noteKey(originalAccount) != initialKey)
                    identities[originalAccount] = "demo@example.com"
                    setNote(marked.menu!.items[1])
                    precondition(defaults.string(forKey:initialKey!) == nil)
                }
                if i == 2 && key == "en" {
                    precondition(panelLabels.contains("Third-party · 5 hours"))
                    precondition(panelLabels.contains("Third-party · Weekly"))
                    precondition(panelLabels.contains("Unavailable for this account"))
                }
                if i == 5 {
                    precondition(panelLabels.contains("42"))
                    precondition(usageRows.subviews.first is NSScrollView)
                }
            }
            let now = Date()
            precondition(QuotaUpdateTime.label(for:now).contains(key == "en" ? "Today" : "今天"))
            let reset = QuotaReset(ISO8601DateFormatter().string(from:now.addingTimeInterval(7200)))!
            precondition(reset.label(at:now).contains(key == "en" ? "Resets in" : "后重置"))
            precondition(DeskButton.googleMark != nil)
        }
        let item = NSMenuItem(); item.representedObject = "system"
        selectLanguage(item)
        precondition(defaults.string(forKey:UILanguage.key) == "system")
        precondition(UILanguage.current == UILanguage.resolve(nil, preferred:Locale.preferredLanguages))
    }
}
for (langs, expected) in [(["zh-Hans-CN"],"zh"),(["zh-Hant-TW"],"zh"),(["en-GB"],"en"),(["fr-FR","zh"],"en"),([],"en")] {
    precondition(UILanguage.resolve(nil,preferred:langs) == expected)
    precondition(UILanguage.resolve("system",preferred:langs) == expected)
    precondition(UILanguage.resolve("zh",preferred:langs) == "zh")
    precondition(UILanguage.resolve("en",preferred:langs) == "en")
}
let app = NSApplication.shared
app.setActivationPolicy(.prohibited)
try Controller().verifyLanguageUI()
print("PASS: system detection, manual overrides, localized windows, menus, adaptive quota grids, local notes, quota dates and account preservation")
