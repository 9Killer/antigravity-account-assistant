import AppKit
import CoreText
import QuartzCore

func adaptive(_ light: UInt32, _ dark: UInt32) -> NSColor {
    NSColor(name: nil) { appearance in
        let rgb = appearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? dark : light
        return NSColor(srgbRed: CGFloat(rgb >> 16)/255, green: CGFloat((rgb >> 8) & 255)/255,
                       blue: CGFloat(rgb & 255)/255, alpha: 1)
    }
}
let canvas = adaptive(0xFAFBFD, 0x191B21)
let sidebarFill = adaptive(0xEFF1F6, 0x13151A)
let tileFill = adaptive(0xFFFFFF, 0x22252D)
let edge = adaptive(0xDDE1EA, 0x383B45)
let ink = adaptive(0x1D2330, 0xEDF0F8)
let muted = adaptive(0x596276, 0xB0B6C6)
let quotaCardFills = [adaptive(0xE7F2FA,0x203340),adaptive(0xEEEDFA,0x302E43),
                      adaptive(0xF8EAE9,0x3E2B30),adaptive(0xFBEEDB,0x3A3024)]
let quotaMeterTints = [adaptive(0x3981B7,0x75BAEA),adaptive(0x667ABD,0xA1AFF4),
                       adaptive(0xAD626C,0xE79AA3),adaptive(0xAA7132,0xE6B372)]
let quotaTimeFont = NSFont.monospacedDigitSystemFont(ofSize:12,weight:.medium)

struct QuotaUpdateTime {
    private static let formatter: DateFormatter = {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier:"zh_CN")
        return formatter
    }()

    static func label(for date:Date, now:Date = Date(), calendar:Calendar = .autoupdatingCurrent) -> String {
        formatter.locale = Locale(identifier:L("zh_CN", "en_US_POSIX"))
        formatter.calendar = calendar
        formatter.timeZone = calendar.timeZone
        if calendar.isDate(date,inSameDayAs:now) {
            formatter.dateFormat = L("'今天' HH:mm", "'Today' HH:mm")
        } else if let yesterday = calendar.date(byAdding:.day,value:-1,to:now),
                  calendar.isDate(date,inSameDayAs:yesterday) {
            formatter.dateFormat = L("'昨天' HH:mm", "'Yesterday' HH:mm")
        } else {
            formatter.dateFormat = calendar.isDate(date,equalTo:now,toGranularity:.year) ? L("M月d日 HH:mm", "MMM d HH:mm") : L("yyyy年M月d日 HH:mm", "MMM d yyyy HH:mm")
        }
        return formatter.string(from:date)
    }
}
let selectedFill = adaptive(0xDDE5FB, 0x323E59)
let accentInk = adaptive(0x344B92, 0xC0D0FF)

final class Surface: NSView {
    var fill: NSColor = .clear
    var outline: NSColor?
    var radius: CGFloat = 0
    override var isFlipped: Bool { true }
    override func viewDidChangeEffectiveAppearance() { super.viewDidChangeEffectiveAppearance(); needsDisplay = true }
    override func draw(_ dirtyRect: NSRect) {
        let path = NSBezierPath(roundedRect: bounds.insetBy(dx: 0.5, dy: 0.5), xRadius: radius, yRadius: radius)
        fill.setFill(); path.fill()
        if let outline { outline.setStroke(); path.lineWidth = 1; path.stroke() }
    }
}
final class FooterLabel: NSTextField {
    var onChange: (() -> Void)?

    override var stringValue: String {
        didSet {
            if stringValue != oldValue { onChange?() }
        }
    }
}

final class RefreshHint: NSView {
    private let dash = Surface(frame:NSRect(x:0,y:0,width:9,height:3))

    override var isFlipped: Bool { true }

    override init(frame:NSRect) {
        super.init(frame:frame)
        let track = Surface(frame:NSRect(x:2,y:8,width:22,height:3))
        track.radius = 1.5
        track.fill = edge
        addSubview(track)
        dash.radius = 1.5
        dash.fill = adaptive(0x5477BC,0xA4BDF5)
        dash.wantsLayer = true
        track.addSubview(dash)

        let label = CenteredTextCell(textCell:L("正在刷新用量", "Refreshing…"))
        label.font = .systemFont(ofSize:12,weight:.medium)
        label.textColor = muted
        let title = NSTextField(labelWithString:L("正在刷新用量", "Refreshing…"))
        title.cell = label
        title.frame = NSRect(x:30,y:0,width:86,height:19)
        addSubview(title)
    }

    required init?(coder:NSCoder) { nil }

    func setRefreshing(_ refreshing:Bool) {
        isHidden = !refreshing
        if !refreshing || NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            dash.layer?.removeAnimation(forKey:"refreshSweep")
        } else if dash.layer?.animation(forKey:"refreshSweep") == nil {
            let sweep = CABasicAnimation(keyPath:"transform.translation.x")
            sweep.fromValue = 0
            sweep.toValue = 13
            sweep.duration = 0.65
            sweep.autoreverses = true
            sweep.repeatCount = .infinity
            sweep.timingFunction = CAMediaTimingFunction(name:.easeInEaseOut)
            dash.layer?.add(sweep,forKey:"refreshSweep")
        }
    }
}

enum ButtonStyle { case activeStatus, primary, neutral, destructive, chosen, google, add }
class HoverButton: NSButton {
    var hoverTint: NSColor { accentInk }
    var hoverRadius: CGFloat { 10 }
    private let hover = CALayer()
    private var tracking: NSTrackingArea?
    private var pointerInside = false

    override func updateTrackingAreas() {
        super.updateTrackingAreas()
        if let tracking { removeTrackingArea(tracking) }
        let area = NSTrackingArea(rect:.zero, options:[.mouseEnteredAndExited,.activeAlways,.inVisibleRect],
                                  owner:self, userInfo:nil)
        addTrackingArea(area)
        tracking = area
        wantsLayer = true
        if hover.superlayer !== layer {
            hover.opacity = 0
            layer?.addSublayer(hover)
        }
        updateHoverGeometry()
        if let window {
            pointerInside = visibleRect.contains(convert(window.mouseLocationOutsideOfEventStream,from:nil))
        }
        updateHover(animated:false)
    }

    private func updateHoverGeometry() {
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        hover.frame = bounds.insetBy(dx:0.75,dy:0.75)
        hover.cornerRadius = hoverRadius
        hover.borderWidth = 1
        effectiveAppearance.performAsCurrentDrawingAppearance {
            hover.borderColor = hoverTint.withAlphaComponent(0.55).cgColor
            hover.backgroundColor = hoverTint.withAlphaComponent(0.08).cgColor
        }
        CATransaction.commit()
    }

    override func viewDidChangeEffectiveAppearance() {
        super.viewDidChangeEffectiveAppearance()
        updateHoverGeometry()
        needsDisplay = true
    }

    override var isEnabled: Bool {
        didSet { updateHover(animated:false) }
    }
    override func mouseEntered(with event:NSEvent) {
        super.mouseEntered(with:event)
        pointerInside = true
        updateHover(animated:true)
    }
    override func mouseExited(with event:NSEvent) {
        super.mouseExited(with:event)
        pointerInside = false
        updateHover(animated:true)
    }
    private func updateHover(animated:Bool) {
        let target: Float = pointerInside && isEnabled ? 1 : 0
        guard hover.opacity != target else { return }
        let start = hover.presentation()?.opacity ?? hover.opacity
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        hover.opacity = target
        CATransaction.commit()
        hover.removeAnimation(forKey:"hoverFade")
        if animated && !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            let fade = CABasicAnimation(keyPath:"opacity")
            fade.fromValue = start
            fade.toValue = target
            fade.duration = 0.15
            hover.add(fade,forKey:"hoverFade")
        }
    }
}

final class DeskButton: HoverButton {
    override var hoverTint: NSColor {
        switch style {
        case .destructive: return adaptive(0xA32939,0xFFB4BE)
        case .primary: return .white
        default: return accentInk
        }
    }
    var style: ButtonStyle = .neutral
    var symbol: String = ""
    var iconTint: NSColor?
    private var spinTimer: Timer?
    private var spinStart: TimeInterval?

    private var titleFont: NSFont {
        .systemFont(ofSize:style == .primary ? 14 : 13,
                    weight:(style == .primary || style == .chosen) ? .semibold : .medium)
    }

    // Use the same font and spacing for measurement and drawing. A text-field
    // cell would add its own insets and truncate titles inside a measured frame.
    var minimumTitleWidth: CGFloat {
        let label = ceil((title as NSString).size(withAttributes:[.font:titleFont]).width)
        return label + (symbol.isEmpty ? 0 : 25) + 16
    }

    func setSpinning(_ spinning:Bool) {
        guard spinning != (spinTimer != nil) else { return }
        spinTimer?.invalidate()
        spinTimer = nil
        spinStart = nil
        if spinning && !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion {
            spinStart = ProcessInfo.processInfo.systemUptime
            let timer = Timer(timeInterval:1.0/30,repeats:true) { [weak self] timer in
                guard let self else { timer.invalidate(); return }
                self.needsDisplay = true
            }
            spinTimer = timer
            RunLoop.main.add(timer,forMode:.common)
        }
        needsDisplay = true
    }
    static let googleMark = Bundle.main.url(forResource:"google-g",withExtension:"png").flatMap(NSImage.init(contentsOf:))
    override func draw(_ dirtyRect: NSRect) {
        let box = bounds.insetBy(dx: 0.5, dy: 0.5)
        let path = NSBezierPath(roundedRect: box, xRadius: 10, yRadius: 10)
        let primary = style == .primary
        let flat = style == .chosen
        let success = adaptive(0x24643F,0xA5E3BC)
        let color: NSColor
        let fill: NSColor
        if style == .destructive {
            color = adaptive(0xA32939,0xFFB4BE)
            fill = adaptive(0xFFF0F1,0x43282F)
        } else {
            color = style == .activeStatus ? success : !isEnabled ? muted : style == .add ? accentInk : primary ? .white : style == .chosen ? accentInk : ink
            fill = style == .activeStatus ? adaptive(0xE3F2E9,0x263F34) : !isEnabled ? sidebarFill : style == .add ? selectedFill : primary ? adaptive(0x405BA8,0x465FAD) : style == .chosen ? selectedFill : tileFill
        }
        fill.setFill(); path.fill()
        if style == .neutral || style == .google { edge.setStroke(); path.stroke() }
        if style == .destructive { color.withAlphaComponent(0.27).setStroke(); path.stroke() }
        if isHighlighted { NSColor.gray.withAlphaComponent(0.15).setFill(); path.fill() }
        let font = titleFont
        let attrs: [NSAttributedString.Key:Any] = [.font:font,.foregroundColor:color]
        let titleSize = (title as NSString).size(withAttributes:attrs)
        let iconWidth:CGFloat = symbol.isEmpty ? 0 : 17
        let gap:CGFloat = symbol.isEmpty ? 0 : 8
        let start = flat ? 12 : max(8, (box.width-titleSize.width-iconWidth-gap)/2)
        let icon = symbol.hasPrefix("google-") ? Self.googleMark : NSImage(systemSymbolName:symbol,accessibilityDescription:nil)?.withSymbolConfiguration(.init(paletteColors:[isEnabled ? iconTint ?? color : color]))
        if let icon {
            let factor = min(iconWidth/icon.size.width,16/icon.size.height)
            let size = NSSize(width:icon.size.width*factor,height:icon.size.height*factor)
            let iconRect = NSRect(x:start+(iconWidth-size.width)/2,y:bounds.midY-size.height/2,width:size.width,height:size.height)
            NSGraphicsContext.saveGraphicsState()
            if let spinStart, let context = NSGraphicsContext.current?.cgContext {
                let turns = (ProcessInfo.processInfo.systemUptime-spinStart).truncatingRemainder(dividingBy:1)
                context.translateBy(x:iconRect.midX,y:iconRect.midY)
                context.rotate(by: CGFloat(turns * 2 * .pi) * (isFlipped ? 1 : -1))
                context.translateBy(x:-iconRect.midX,y:-iconRect.midY)
            }
            icon.draw(in:iconRect,from:.zero,operation:.sourceOver,fraction:1,respectFlipped:true,hints:nil)
            NSGraphicsContext.restoreGraphicsState()
        }
        if symbol == "google-add" {
            let badge = NSRect(x:start+10,y:bounds.midY-10,width:10,height:10)
            NSColor.systemBlue.setFill(); NSBezierPath(ovalIn:badge).fill()
            let plus = NSBezierPath()
            plus.move(to:NSPoint(x:badge.midX-3,y:badge.midY)); plus.line(to:NSPoint(x:badge.midX+3,y:badge.midY))
            plus.move(to:NSPoint(x:badge.midX,y:badge.midY-3)); plus.line(to:NSPoint(x:badge.midX,y:badge.midY+3))
            NSColor.white.setStroke(); plus.lineWidth = 1.4; plus.stroke()
        }
        let point = NSPoint(x:round(start + iconWidth + gap), y:round(bounds.midY - titleSize.height/2))
        (title as NSString).draw(at:point, withAttributes:attrs)
    }
}

final class WaterFill: NSView {
    private let fraction: CGFloat
    private let tint: NSColor
    private let waves = [CAShapeLayer(), CAShapeLayer()]
    private let textFade = CAGradientLayer()
    override var isFlipped: Bool { true }

    static func fraction(for remaining:String?) -> CGFloat? {
        guard let value = remaining?.trimmingCharacters(in:.whitespacesAndNewlines),
              value.hasSuffix("%"), let percent = Double(value.dropLast()), percent.isFinite else { return nil }
        return CGFloat(max(0,min(percent,100))) / 100
    }
    init(bounds: NSRect, radius: CGFloat, fraction: CGFloat, tint: NSColor) {
        self.fraction = fraction
        self.tint = tint
        super.init(frame:bounds)
        wantsLayer = true
        layer?.cornerRadius = radius
        layer?.masksToBounds = true
        textFade.startPoint = CGPoint(x:0,y:0.5)
        textFade.endPoint = CGPoint(x:1,y:0.5)
        textFade.colors = [NSColor.black.withAlphaComponent(0.46).cgColor, NSColor.black.cgColor]
        layer?.mask = textFade
        for wave in waves { layer?.addSublayer(wave) }
        setAccessibilityElement(false)
        NSWorkspace.shared.notificationCenter.addObserver(self,selector:#selector(updateMotion),
            name:NSWorkspace.accessibilityDisplayOptionsDidChangeNotification,object:nil)
    }
    required init?(coder:NSCoder) { nil }
    override func hitTest(_ point:NSPoint) -> NSView? { nil }

    override func viewWillMove(toWindow newWindow:NSWindow?) {
        if let window {
            NotificationCenter.default.removeObserver(self,name:NSWindow.didChangeOcclusionStateNotification,object:window)
        }
        super.viewWillMove(toWindow:newWindow)
        if let newWindow {
            NotificationCenter.default.addObserver(self,selector:#selector(updateMotion),
                name:NSWindow.didChangeOcclusionStateNotification,object:newWindow)
        }
    }
    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        updateMotion()
    }
    override func layout() {
        super.layout()
        updateWaves()
    }
    override func viewDidChangeEffectiveAppearance() {
        super.viewDidChangeEffectiveAppearance()
        updateWaves()
    }

    private func updateWaves() {
        let w = bounds.width, h = bounds.height
        guard w > 0, h > 0 else { return }
        CATransaction.begin()
        CATransaction.setDisableActions(true)
        textFade.frame = bounds
        effectiveAppearance.performAsCurrentDrawingAppearance {
            for (i,wave) in waves.enumerated() {
                let length = wavelength(i)
                // Keep the crest and trough inside the card, even at 1% and 99%.
                let amplitude = min(h * (i == 0 ? 0.055 : 0.035), h * min(fraction,1-fraction) * 0.7)
                let y = h * (1-fraction)
                let path = CGMutablePath()
                var x = -2 * length
                let end = w + 2 * length
                func height(_ x:CGFloat) -> CGFloat {
                    y + amplitude * sin(2 * .pi * x / length + (i == 0 ? 1.7 : 0))
                }
                path.move(to:CGPoint(x:x,y:height(x)))
                while x < end {
                    x += length / 48
                    path.addLine(to:CGPoint(x:x,y:height(x)))
                }
                path.addLine(to:CGPoint(x:x,y:h+2))
                path.addLine(to:CGPoint(x:-2*length,y:h+2))
                path.closeSubpath()
                wave.frame = bounds
                wave.path = path
                wave.fillColor = tint.withAlphaComponent(i == 0 ? 0.14 : 0.21).cgColor
                wave.strokeColor = fraction > 0 && fraction < 1 ? tint.withAlphaComponent(i == 0 ? 0.20 : 0.52).cgColor : nil
                wave.lineWidth = i == 0 ? 0.7 : 1
                wave.isHidden = fraction == 0
            }
        }
        CATransaction.commit()
        updateMotion()
    }

    private func wavelength(_ i:Int) -> CGFloat { bounds.width * (i == 0 ? 0.94 : 0.72) }

    @objc private func updateMotion() {
        let moving = fraction > 0 && fraction < 1 && window?.occlusionState.contains(.visible) == true
            && !NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
        for (i,wave) in waves.enumerated() {
            if !moving {
                wave.removeAnimation(forKey:"waterDrift")
            } else if wave.animation(forKey:"waterDrift") == nil {
                let drift = CABasicAnimation(keyPath:"transform.translation.x")
                drift.fromValue = 0
                drift.toValue = wavelength(i) * (i == 0 ? 1 : -1)
                drift.duration = i == 0 ? 7.5 : 5.8
                drift.repeatCount = .infinity
                drift.timingFunction = CAMediaTimingFunction(name:.linear)
                wave.add(drift,forKey:"waterDrift")
            }
        }
    }
}

final class CenteredTextCell: NSTextFieldCell {
    override func draw(withFrame frame:NSRect, in view:NSView) {
        guard let context = NSGraphicsContext.current?.cgContext else { return }
        let attributes: [NSAttributedString.Key:Any] = [
            .font: font ?? NSFont.systemFont(ofSize:NSFont.systemFontSize),
            .foregroundColor: textColor ?? ink
        ]
        let full = CTLineCreateWithAttributedString(NSAttributedString(string:stringValue,attributes:attributes))
        let ellipsis = CTLineCreateWithAttributedString(NSAttributedString(string:"…",attributes:attributes))
        let line = CTLineGetTypographicBounds(full,nil,nil,nil) > frame.width
            ? CTLineCreateTruncatedLine(full,Double(frame.width),.middle,ellipsis) ?? ellipsis
            : full
        let glyphs = CTLineGetBoundsWithOptions(line,.useGlyphPathBounds)
        guard !glyphs.isNull else { return }
        let x = alignment == .center ? frame.midX-glyphs.midX : frame.minX
        context.saveGState()
        context.clip(to:frame)
        context.translateBy(x:x,y:frame.midY)
        if view.isFlipped { context.scaleBy(x:1,y:-1) }
        context.textMatrix = .identity
        context.textPosition = CGPoint(x:0,y:-glyphs.midY)
        CTLineDraw(line,context)
        context.restoreGState()
    }
}

final class AccountChip: HoverButton {
    override var hoverRadius: CGFloat { 12 }
    static let labelFont = NSFont.systemFont(ofSize:14,weight:.medium)
    static let planFont = NSFont.systemFont(ofSize:11,weight:.semibold)
    var plan = ""
    var viewed = false
    var applied = false

    private var planWidth: CGFloat {
        plan.isEmpty ? 0 : min(124,ceil((plan as NSString).size(withAttributes:[.font:Self.planFont]).width)+14)
    }

    private var trailingSpace: CGFloat { applied ? 30 : 10 }

    var preferredWidth: CGFloat {
        let emailWidth = min(250,ceil((title as NSString).size(withAttributes:[.font:Self.labelFont]).width))
        return 37 + emailWidth + trailingSpace + (plan.isEmpty ? 0 : planWidth+8)
    }
    override func draw(_ dirtyRect:NSRect) {
        let path = NSBezierPath(roundedRect:bounds.insetBy(dx:1,dy:1),xRadius:12,yRadius:12)
        (viewed ? selectedFill : tileFill).setFill(); path.fill()
        (viewed ? accentInk : edge).setStroke(); path.stroke()
        let middle = bounds.midY
        let badge = NSRect(x:9,y:middle-12,width:24,height:24)
        let circle = NSBezierPath(ovalIn:badge)
        NSColor.white.setFill()
        circle.fill()
        edge.setStroke()
        circle.lineWidth = 0.65
        circle.stroke()
        if let mark = DeskButton.googleMark {
            mark.draw(in:badge.insetBy(dx:4.5,dy:4.5),from:.zero,operation:.sourceOver,
                      fraction:1,respectFlipped:true,hints:nil)
        }
        let label = CenteredTextCell(textCell:title)
        label.font = Self.labelFont; label.textColor = ink
        let planEnd = bounds.maxX-trailingSpace
        let planStart = planEnd-planWidth
        let labelEnd = plan.isEmpty ? planEnd : planStart-8
        label.draw(withFrame:NSRect(x:37,y:middle-11,width:labelEnd-37,height:22),in:self)
        if !plan.isEmpty {
            let badge = NSRect(x:planStart,y:middle-9,width:planWidth,height:18)
            tileFill.setFill()
            NSBezierPath(roundedRect:badge,xRadius:7,yRadius:7).fill()
            let tier = CenteredTextCell(textCell:plan)
            tier.font = Self.planFont; tier.textColor = accentInk; tier.alignment = .center
            tier.draw(withFrame:badge.insetBy(dx:6,dy:0),in:self)
        }
        if applied {
            let badge = NSRect(x:bounds.width-24,y:middle-8,width:16,height:16)
            adaptive(0x217348,0x317850).setFill()
            NSBezierPath(ovalIn:badge).fill()
            let mark = NSBezierPath()
            let down: CGFloat = isFlipped ? 1 : -1
            mark.move(to:NSPoint(x:badge.midX-4,y:badge.midY))
            mark.line(to:NSPoint(x:badge.midX-1,y:badge.midY+3*down))
            mark.line(to:NSPoint(x:badge.midX+4,y:badge.midY-3*down))
            NSColor.white.setStroke(); mark.lineWidth = 1.8
            mark.lineCapStyle = .round; mark.lineJoinStyle = .round; mark.stroke()
        }
    }
}

struct QuotaReset {
    let date: Date

    init?(_ raw: String?) {
        guard let raw, let date = Self.standard.date(from:raw) ?? Self.fractional.date(from:raw),
              date.timeIntervalSince1970 > 0 else { return nil }
        self.date = date
    }

    private static let standard = ISO8601DateFormatter()
    private static let fractional: ISO8601DateFormatter = {
        let formatter = ISO8601DateFormatter()
        formatter.formatOptions = [.withInternetDateTime,.withFractionalSeconds]
        return formatter
    }()
    private static let clock: DateFormatter = {
        let formatter = DateFormatter()
        formatter.locale = Locale(identifier:"zh_CN")
        formatter.calendar = Calendar(identifier:.gregorian)
        formatter.dateFormat = L("M月d日 HH:mm", "MMM d HH:mm")
        return formatter
    }()

    func label(at now: Date, compact:Bool = false) -> String {
        Self.clock.locale = Locale(identifier:L("zh_CN","en_US_POSIX"))
        Self.clock.dateFormat = L("M月d日 HH:mm","MMM d HH:mm")
        Self.clock.timeZone = .autoupdatingCurrent
        let time = Self.clock.string(from:date)
        let seconds = date.timeIntervalSince(now)
        guard seconds > 0 else { return compact ? L("等待额度更新", "Awaiting update") : L("\(time) 重置 · 等待额度更新", "Reset at \(time) · Awaiting update") }
        guard seconds >= 60 else { return compact ? L("<1m 后重置", "Resets in <1m") : L("<1m 后重置 · \(time)", "Resets in <1m · \(time)") }
        let minutes = Int(ceil(seconds / 60))
        let duration: String
        if minutes >= 1440 {
            duration = "\(minutes / 1440)d \(minutes / 60 % 24)h"
        } else if minutes >= 60 {
            duration = "\(minutes / 60)h \(minutes % 60)m"
        } else {
            duration = "\(minutes)m"
        }
        return compact ? L("\(duration) 后重置", "Resets in \(duration)") : L("\(duration) 后重置 · \(time)", "Resets in \(duration) · \(time)")
    }
}
