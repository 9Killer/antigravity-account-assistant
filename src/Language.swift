import Foundation

enum UILanguage {
    static let key = "AgyDeskLanguage"
    static func resolve(_ choice: String?, preferred: [String]) -> String {
        if choice == "zh" || choice == "en" { return choice! }
        let first = preferred.first ?? "en"
        let base = first.lowercased().split(whereSeparator: { $0 == "-" || $0 == "_" }).first
        return base == "zh" ? "zh" : "en"
    }
    static var current = resolve(UserDefaults.standard.string(forKey:key), preferred:Locale.preferredLanguages)
}

func L(_ zh: String, _ en: String) -> String {
    UILanguage.current == "zh" ? zh : en
}
