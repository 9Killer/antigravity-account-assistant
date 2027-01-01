use super::*;
use classic::{line, rgb, EDGE};

pub(super) fn style(s: &mut Style) {
    s.spacing.menu_margin = Margin::same(6);
    s.visuals.menu_corner_radius = 13.into();
    s.visuals.window_fill = Color32::WHITE;
    s.visuals.window_stroke = (1., EDGE).into();
    s.visuals.popup_shadow = Shadow {
        offset: [0, 5],
        blur: 18,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(24, 38, 74, 36),
    };
}

const PLANS: [(&str, u32); 5] = [
    ("Plus", 0x128161),
    ("Pro", 0x3165cd),
    ("Ultra", 0x8543bc),
    ("Workspace", 0x097a96),
    ("Enterprise", 0x536080),
];

pub(super) fn plan_menu(
    ui: &mut Ui,
    zh: bool,
    current: &str,
    motion: bool,
) -> Option<&'static str> {
    let w = 196.;
    ui.set_width(w);
    ui.spacing_mut().item_spacing.y = 1.;
    let (head, _) = ui.allocate_exact_size(vec2(w, 28.), Sense::hover());
    line(
        ui.painter(),
        head.shrink2(vec2(10., 0.)),
        l(zh, "套餐备注", "Plan label"),
        12.,
        INK,
        true,
        Align::Min,
    );
    let pill = Rect::from_center_size(head.right_center() - vec2(42., 0.), vec2(70., 19.));
    ui.painter().rect_filled(pill, 9, rgb(0xeff2fa));
    line(
        ui.painter(),
        pill,
        l(zh, "仅本机", "Local only"),
        10.,
        MUTED,
        true,
        Align::Center,
    );
    let mut result = None;
    for (name, tint) in PLANS.into_iter().chain([("", 0xb43b4a)]) {
        let clear = name.is_empty();
        if clear {
            let (r, _) = ui.allocate_exact_size(vec2(w, 7.), Sense::hover());
            ui.painter().line_segment(
                [
                    r.left_center() + vec2(8., 0.),
                    r.right_center() - vec2(8., 0.),
                ],
                (1., EDGE),
            );
        }
        let enabled = !clear || !current.is_empty();
        let selected = !clear && current == name;
        let title = if clear {
            l(zh, "清除备注", "Clear label")
        } else {
            name
        };
        let (r, response) = ui.allocate_exact_size(
            vec2(w, 29.),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let color = if enabled { rgb(tint) } else { rgb(0x939bab) };
        let p = ui.painter_at(r);
        let hover = enabled && response.hovered();
        let fade = if motion {
            ui.ctx()
                .animate_bool_with_time(response.id.with("highlight"), hover, 0.12)
        } else {
            hover as u8 as f32
        };
        let bg = Color32::WHITE.lerp_to_gamma(color, if selected { 0.11 } else { 0. });
        p.rect_filled(r, 8, bg.lerp_to_gamma(color, 0.08 * fade));
        let c = r.left_center() + vec2(18., 0.);
        if clear {
            p.circle_stroke(c, 6., (1.3, color));
            for dy in [-2.3, 2.3] {
                let v = vec2(2.3, dy);
                p.line_segment([c - v, c + v], (1.3, color));
            }
        } else {
            p.circle_filled(c, 8., Color32::WHITE.lerp_to_gamma(color, 0.14));
            p.circle_filled(c, 4., color);
        }
        line(
            &p,
            Rect::from_min_size(r.min + vec2(34., 0.), vec2(w - 66., 29.)),
            title,
            13.,
            if selected || clear { color } else { INK },
            selected,
            Align::Min,
        );
        if selected {
            let at = r.right_center() - vec2(17., 0.);
            p.line(
                vec![at + vec2(-5., 0.), at + vec2(-1.5, 3.5), at + vec2(5., -4.)],
                (2., color),
            );
        }
        response.widget_info(|| {
            WidgetInfo::selected(WidgetType::SelectableLabel, enabled, selected, title)
        });
        if enabled && response.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            result = Some(name);
        }
    }
    result
}

#[cfg(not(target_os = "linux"))]
pub(super) fn tray_menu(items: Vec<(String, String)>) -> tray_icon::menu::Menu {
    use tray_icon::menu::{Menu, PredefinedMenuItem};
    let menu = Menu::new();
    for (id, title) in items {
        if id == "quit" {
            let _ = menu.append(&PredefinedMenuItem::separator());
        }
        #[cfg(target_os = "macos")]
        let item = {
            use tray_icon::menu::{IconMenuItem, NativeIcon};
            let icon = match id.as_str() {
                "panel" => NativeIcon::ListView,
                "quit" => NativeIcon::StopProgressFreestanding,
                _ => NativeIcon::Home,
            };
            IconMenuItem::with_id_and_native_icon(id, title, true, Some(icon), None)
        };
        #[cfg(windows)]
        let item = tray_icon::menu::MenuItem::with_id(id, title, true, None);
        let _ = menu.append(&item);
    }
    menu
}

#[test]
fn labels_and_clear_are_distinct_in_both_languages() {
    let ctx = Context::default();
    fonts(&ctx);
    for zh in [true, false] {
        for (current, y, expected) in [
            ("", 43., Some("Plus")),
            ("Plus", 103., Some("Ultra")),
            ("Pro", 200., Some("")),
            ("", 200., None),
        ] {
            let mut selection = None;
            for pressed in [None, Some(true), Some(false)] {
                let mut input = RawInput::default();
                if let Some(pressed) = pressed {
                    let pos = pos2(90., y);
                    input.events = vec![
                        Event::PointerMoved(pos),
                        Event::PointerButton {
                            pos,
                            pressed,
                            button: PointerButton::Primary,
                            modifiers: Modifiers::NONE,
                        },
                    ];
                }
                let _ = ctx.run(input, |ctx| {
                    CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                        selection = plan_menu(ui, zh, current, false);
                    });
                });
            }
            assert_eq!(selection, expected, "lang={zh} current={current} y={y}");
        }
    }
}
