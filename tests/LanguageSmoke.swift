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
            drawQuickPanel()
            let panel = quickPanel.contentViewController!.view
            checkLayout(panel)
            func labels(_ view:NSView) -> [String] {
                let value = (view as? NSButton)?.title ?? (view as? NSTextField)?.stringValue ?? ""
                return [value] + view.subviews.flatMap(labels)
            }
            precondition(labels(panel).contains(key == "en" ? "Open app" : "打开助手"))
            if key == "en" {
                precondition(labels(panel).contains("Third-party · 5 hours"))
                precondition(labels(panel).contains("Third-party · Weekly"))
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
print("PASS: system detection, manual overrides, localized windows, menus, quota dates and account preservation")
