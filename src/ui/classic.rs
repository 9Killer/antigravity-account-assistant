use super::*;
#[cfg(all(target_os = "macos", not(feature = "portable-preview")))]
use eframe::egui;
pub(super) const CANVAS: Color32 = rgb(0xfafbfd);
pub(super) const EDGE: Color32 = rgb(0xdde1ea);
pub(super) const fn rgb(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
pub(super) fn box_at(origin: Pos2, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(origin + vec2(x, y), vec2(w, h))
}
fn icon(p: &Painter, tex: &TextureHandle, r: Rect, alpha: u8) {
    p.image(
        tex.id(),
        r,
        Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
        Color32::from_rgba_premultiplied(alpha, alpha, alpha, alpha),
    );
}
#[cfg(all(target_os = "macos", not(feature = "portable-preview")))]
fn mask(
    p: &Painter,
    s: &str,
    sz: f32,
    strong: bool,
    digits: bool,
    symbol: bool,
) -> Option<(TextureHandle, Vec2)> {
    use std::collections::HashMap;
    type Cache = HashMap<egui::Id, (TextureHandle, Vec2)>;
    let ctx = p.ctx();
    let cache = egui::Id::new("appkit masks");
    let key = egui::Id::new((
        s,
        sz.to_bits(),
        strong,
        digits,
        symbol,
        ctx.pixels_per_point().to_bits(),
    ));
    if let Some(v) = ctx.data_mut(|d| d.get_temp_mut_or_default::<Cache>(cache).get(&key).cloned())
    {
        return Some(v);
    }
    let value = super::native::raster(ctx, s, sz, strong, digits, symbol)?;
    ctx.data_mut(|d| {
        let m = d.get_temp_mut_or_default::<Cache>(cache);
        if m.len() >= 256 {
            m.clear()
        }
        m.insert(key, value.clone());
    });
    Some(value)
}
fn face(size: f32, bold: bool) -> FontId {
    #[cfg(any(not(target_os = "macos"), feature = "portable-preview"))]
    if bold {
        return FontId::new(size, FontFamily::Name("semibold".into()));
    }
    let _ = bold;
    FontId::proportional(size)
}
pub(super) fn width(p: &Painter, s: &str, size: f32, bold: bool) -> f32 {
    if s.is_empty() {
        return 0.;
    }
    #[cfg(all(target_os = "macos", not(feature = "portable-preview")))]
    if let Some((_, v)) = mask(p, s, size, bold, false, false) {
        return v.x.ceil();
    }
    p.layout_no_wrap(s.into(), face(size, bold), INK)
        .size()
        .x
        .ceil()
}
pub(super) fn line(
    p: &Painter,
    r: Rect,
    s: &str,
    size: f32,
    color: Color32,
    bold: bool,
    align: Align,
) {
    if s.is_empty() {
        return;
    }
    let p = p.with_clip_rect(p.clip_rect().intersect(r));
    let locate = |v: Vec2| {
        pos2(
            match align {
                Align::Min => r.left(),
                Align::Center => r.center().x - v.x / 2.,
                Align::Max => r.right() - v.x,
            },
            r.center().y - v.y / 2.,
        )
    };
    #[cfg(all(target_os = "macos", not(feature = "portable-preview")))]
    if let Some((tex, v)) = mask(
        &p,
        s,
        size,
        bold,
        size == 31. || size == 12. && s.contains(':'),
        false,
    ) {
        let pos = locate(v);
        let scale = p.ctx().pixels_per_point();
        let pos = pos2(
            (pos.x * scale).round() / scale,
            (pos.y * scale).round() / scale,
        );
        p.image(
            tex.id(),
            Rect::from_min_size(pos, v),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            color,
        );
        return;
    }
    let galley = p.layout_no_wrap(s.into(), face(size, bold), color);
    let pos = locate(galley.size());
    p.galley(pos, galley, color)
}
fn hover(r: &Response, enabled: bool, motion: bool) -> f32 {
    let target = enabled && r.hovered();
    if motion {
        r.ctx
            .animate_bool_with_time(r.id.with("fade"), target, 0.15)
    } else {
        target as u8 as f32
    }
}
pub(super) fn symbol(p: &Painter, center: Pos2, name: &str, size: f32, color: Color32, angle: f32) {
    #[cfg(all(target_os = "macos", not(feature = "portable-preview")))]
    if let Some((tex, v)) = mask(p, name, size, false, false, true) {
        let mut mesh = Mesh::with_texture(tex.id());
        mesh.add_rect_with_uv(
            Rect::from_center_size(center, v),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            color,
        );
        mesh.rotate(emath::Rot2::from_angle(angle), center);
        p.add(Shape::mesh(mesh));
        return;
    }
    if name == "gearshape" {
        let points = (0..8)
            .flat_map(|i| {
                [(0., 7.), (0.25, 7.), (0.33, 8.8), (0.67, 8.8), (0.75, 7.)].map(
                    |(offset, radius)| {
                        center
                            + Vec2::angled((i as f32 + offset) * std::f32::consts::FRAC_PI_4)
                                * radius
                    },
                )
            })
            .collect();
        p.add(Shape::closed_line(points, (1.5, color)));
        p.circle_stroke(center, 3., (1.5, color));
    } else if name == "chart.bar" {
        for (dx, height) in [(-5., 6.), (0., 12.), (5., 9.)] {
            p.rect_filled(
                Rect::from_min_size(center + vec2(dx - 1.5, 6. - height), vec2(3., height)),
                1,
                color,
            );
        }
    } else if name == "power" {
        p.line(
            (0..=30)
                .map(|i| center + Vec2::angled(-0.95 + i as f32 * 0.168) * 5.5)
                .collect(),
            (1.5, color),
        );
        p.line_segment([center - vec2(0., 7.), center], (1.5, color));
    } else if matches!(name, "arrow.up.right" | "arrow.right") {
        let rot = emath::Rot2::from_angle(if name == "arrow.up.right" { -0.785 } else { 0. });
        p.line_segment(
            [center - rot * vec2(6., 0.), center + rot * vec2(6., 0.)],
            (1.5, color),
        );
        p.line(
            vec![
                center + rot * vec2(1., -5.),
                center + rot * vec2(6., 0.),
                center + rot * vec2(1., 5.),
            ],
            (1.5, color),
        );
    } else if name == "archivebox.fill" {
        p.rect_filled(
            Rect::from_center_size(center + vec2(0., 2.), vec2(12., 9.)),
            1,
            color,
        );
        p.rect_filled(
            Rect::from_center_size(center - vec2(0., 5.), vec2(14., 3.)),
            1,
            color,
        );
        p.line_segment(
            [center - vec2(2., 0.), center + vec2(2., 0.)],
            (1., Color32::WHITE),
        );
    } else {
        let r = size * 0.36;
        if name.starts_with("clock") {
            p.circle_stroke(center, r, (1.3, color));
            p.line(
                vec![center - vec2(0., 3.), center, center + vec2(2., 2.)],
                (1.2, color),
            );
        } else {
            for start in [angle, angle + std::f32::consts::PI] {
                let at = |q: f32| center + Vec2::angled(start + q) * r;
                p.line(
                    (0..=20).map(|i| at(-2.60 + i as f32 * 0.13)).collect(),
                    (1.5, color),
                );
                let tip = at(0.);
                let rotation = emath::Rot2::from_angle(start);
                p.line(
                    vec![
                        tip + rotation * vec2(-2.4, -2.6),
                        tip,
                        tip + rotation * vec2(2.4, -2.6),
                    ],
                    (1.5, color),
                );
            }
        }
    }
}
pub(super) fn fraction(row: &V) -> Option<f32> {
    match text(&row["remaining"]) {
        "<1%" => return Some(0.005),
        ">99%" => return Some(0.995),
        _ => {}
    }
    let value = text(&row["remaining"])
        .strip_suffix('%')?
        .parse::<f32>()
        .ok()?;
    (0.0..=100.).contains(&value).then_some(value / 100.)
}
fn sweep(elapsed: f32) -> f32 {
    6.5 * (1. - (std::f32::consts::PI * elapsed / 0.65).cos())
}
fn wave_offset(layer: usize, u: f32, t: f32, height: f32, f: f32) -> f32 {
    let (wavelength, period, phase, amplitude) = if layer == 0 {
        (0.94, -7.5, 1.7, 0.055)
    } else {
        (0.72, 5.8, 0., 0.035)
    };
    let amp = height * (f.min(1. - f) * 0.7).min(amplitude);
    amp * (std::f32::consts::TAU * (u / wavelength + t / period) + phase).sin()
}
pub(super) fn water(p: &Painter, r: Rect, bg: Color32, accent: Color32, f: f32, motion: bool) {
    if f <= 0. {
        return;
    }
    let t = if motion {
        p.ctx().input(|i| i.time as f32)
    } else {
        0.
    };
    for layer in 0..2 {
        let mut mesh = Mesh::default();
        let mut points = Vec::new();
        for i in 0..=160u32 {
            let u = i as f32 / 160.;
            let x = r.width() * u;
            let d = (13. - x.min(r.width() - x)).max(0.);
            let inset = 13. - (169. - d * d).max(0.).sqrt();
            let wave = wave_offset(layer, u, t, r.height(), f);
            let y = (r.height() * (1. - f) + wave).clamp(inset, r.height() - inset);
            let amount = (0.46 + 0.54 * u) * if layer == 0 { 0.14 } else { 0.31 };
            let color = bg.lerp_to_gamma(accent, amount);
            let top = r.min + vec2(x, y);
            points.push(top);
            mesh.colored_vertex(top, color);
            mesh.colored_vertex(r.min + vec2(x, r.height() - inset), color);
            let n = i * 2;
            if n > 0 {
                mesh.add_triangle(n - 2, n - 1, n);
                mesh.add_triangle(n - 1, n, n + 1);
            }
        }
        p.add(Shape::mesh(mesh));
        if f < 1. {
            p.line(
                points,
                Stroke::new(
                    0.85_f32,
                    accent.gamma_multiply(if layer == 0 { 0.16 } else { 0.42 }),
                ),
            );
        }
    }
}
pub(super) fn card(
    ui: &mut Ui,
    r: &V,
    all: &[V],
    width: f32,
    zh: bool,
    motion: bool,
    icons: &[TextureHandle],
) {
    let key = text(&r["name"]);
    let third = key.starts_with("3p-");
    let gemini = key.starts_with("gemini-");
    let i = 2 * third as usize + key.ends_with("weekly") as usize;
    let bg = rgb([0xe7f2fa, 0xeeedfa, 0xf8eae9, 0xfbeedb][i]);
    let tint = rgb([0x3981b7, 0x667abd, 0xad626c, 0xaa7132][i]);
    let (rect, res) = ui.allocate_exact_size(vec2(width, 127.), Sense::hover());
    let p = ui.painter_at(rect);
    let rect = rect.shrink(0.5);
    p.rect_filled(rect, 13, bg);
    let remaining = text(&r["remaining"]);
    if let Some(f) = fraction(r) {
        water(&p, rect, bg, tint, f, motion)
    }
    let area = |x, y, w, h| box_at(rect.min, x, y, w, h);
    if third || gemini {
        icon(
            &p,
            &icons[if third { 3 } else { 1 }],
            area(width - 73., 27., 50., 50.),
            56,
        );
        if third {
            icon(&p, &icons[2], area(width - 125., 27., 50., 50.), 56)
        }
        line(
            &p,
            area(width - 108., 11., 90., 18.),
            if third { "Claude / GPT" } else { "Google" },
            12.,
            MUTED,
            false,
            Align::Max,
        )
    }
    let title = label(key, zh);
    let title_w = if gemini || third {
        width - 122.
    } else {
        width - 34.
    };
    line(
        &p,
        area(17., 8., title_w, 22.),
        &title,
        15.,
        INK,
        true,
        Align::Min,
    );
    line(
        &p,
        area(18., 34., width - 34., 38.),
        if remaining.is_empty() {
            "—"
        } else {
            remaining
        },
        31.,
        INK,
        true,
        Align::Min,
    );
    line(
        &p,
        area(17., 74., width - 34., 18.),
        status(r, all, zh),
        11.,
        MUTED,
        false,
        Align::Min,
    );
    let mut deadline = reset(r, zh);
    if deadline.is_empty() && r["availability"] != "disabled" {
        deadline = l(zh, "暂无重置时间", "No reset time").into()
    }
    line(
        &p,
        area(17., 95., width - 34., 20.),
        &deadline,
        12.,
        MUTED,
        false,
        Align::Min,
    );
    if !gemini && !third {
        res.on_hover_text(title);
    }
}
pub(super) fn chip(
    ui: &mut Ui,
    name: &str,
    plan: &str,
    selected: bool,
    active: bool,
    google: &TextureHandle,
    motion: bool,
) -> Response {
    let plan = if selected { plan } else { "" };
    let badge = if plan.is_empty() {
        0.
    } else {
        (width(ui.painter(), plan, 11., true) + 14.).min(140.)
    };
    let trailing = if active { 30. } else { 10. };
    let space = if badge > 0. { badge + 8. } else { 0. };
    let name_width = width(ui.painter(), name, 14., false).min(250.);
    let (r, res) = ui.allocate_exact_size(
        vec2(37. + name_width + space + trailing, 36.),
        Sense::click(),
    );
    let p = ui.painter_at(r);
    let center = r.center();
    let fade = hover(&res, ui.is_enabled(), motion);
    let edge = if selected {
        BLUE
    } else {
        EDGE.lerp_to_gamma(BLUE, fade * 0.55)
    };
    p.rect(
        r.shrink(1.),
        12,
        if selected {
            rgb(0xdde5fb).lerp_to_gamma(BLUE, fade * 0.08)
        } else {
            Color32::WHITE.lerp_to_gamma(BLUE, fade * 0.08)
        },
        Stroke::new(1_f32, edge),
        StrokeKind::Middle,
    );
    let g = pos2(r.left() + 21., center.y);
    p.circle(g, 12., Color32::WHITE, Stroke::new(0.65_f32, EDGE));
    icon(&p, google, Rect::from_center_size(g, vec2(15., 15.)), 255);
    line(
        &p,
        box_at(r.min, 37., 5., name_width, 26.),
        name,
        14.,
        INK,
        false,
        Align::Min,
    );
    if badge > 0. {
        let b = box_at(r.min, r.width() - trailing - badge, 9., badge, 18.);
        p.rect_filled(b, 7, Color32::WHITE);
        line(&p, b, plan, 11., BLUE, true, Align::Center);
    }
    if active {
        let c = pos2(r.right() - 16., center.y);
        p.circle_filled(c, 8., rgb(0x217348));
        p.line(
            vec![c - vec2(4., 0.), c + vec2(-1., 3.), c + vec2(4., -3.)],
            (1.9, Color32::WHITE),
        );
    }
    res.on_hover_text(name)
}
impl Desk {
    pub(super) fn header(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let zh = self.zh();
        let t = |a, b| l(zh, a, b);
        let idle = self.busy.is_none();
        let motion = self.motion(&ctx);
        let pending = self.feedback.pending.get(&self.selected);
        let elapsed = if motion {
            pending
                .map(|job| (ctx.input(|i| i.time) - job.started) as f32)
                .unwrap_or_default()
        } else {
            0.
        };
        let checking = pending.is_some();
        let w = ui.available_width();
        let narrow = w < 648.;
        let stacked = w < 440.;
        let top = 10.;
        let by = top + if narrow { 60. } else { 9. };
        let h = by + if stacked { 98. } else { 60. };
        let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let area = |x, y, ww, hh| box_at(r.min, x, y, ww, hh);
        let p = ui.painter_at(r.expand(6.));
        let logo = area(-5., top + 1., 52., 52.);
        for (expand, alpha) in [(2., 6), (1., 10), (0., 17)] {
            p.rect_filled(
                logo.shrink(5.).translate(vec2(0., 1.)).expand(expand),
                12,
                Color32::from_black_alpha(alpha),
            );
        }
        icon(&p, &self.icons[0], logo, 255);
        let menu = ui.id().with("menu");
        let title = t("Google 账号", "Accounts");
        let label = t("设置", "Settings");
        // Keep the gear anchored to the right even when the actions wrap.
        let gear = area(w - 36., top + 9., 36., 36.);
        let end = if narrow { w } else { w - 44. };
        let actions = if narrow { w } else { (end - 212.).min(436.) };
        let button = ui
            .interact(gear, ui.id().with("gear"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        button.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, label));
        if !ui.memory(|m| m.is_popup_open(menu)) {
            button.clone().on_hover_text(label);
        }
        if button.clicked() {
            ui.memory_mut(|m| m.toggle_popup(menu))
        }
        let active = button.hovered() || button.has_focus() || ui.memory(|m| m.is_popup_open(menu));
        p.rect(
            gear.shrink(0.6),
            10,
            if active {
                rgb(0xe9effc)
            } else {
                Color32::WHITE
            },
            Stroke::new(1_f32, if active { rgb(0x8c9ac5) } else { EDGE }),
            StrokeKind::Middle,
        );
        symbol(
            &p,
            gear.center(),
            "gearshape",
            19.,
            if active { BLUE } else { MUTED },
            0.,
        );
        line(
            &p,
            area(62., top - 2., 150., 31.),
            title,
            22.,
            INK,
            true,
            Align::Min,
        );
        let mut anchor = button;
        anchor.rect = gear.translate(vec2(0., 6.));
        anchor.rect.min.x = gear.right() - 224. - ui.spacing().menu_margin.sum().x - 2.;
        popup_below_widget(
            ui,
            menu,
            &anchor,
            PopupCloseBehavior::CloseOnClickOutside,
            |ui| self.settings(ui),
        );
        let updated = self
            .accounts
            .iter()
            .find(|x| x.a == self.selected)
            .and_then(|x| x.cache["updated"].as_f64())
            .and_then(|s| DateTime::from_timestamp(s as i64, 0))
            .map(|d| d.with_timezone(&Local));
        let stamp = updated
            .map(|d| {
                let ago = (Local::now().date_naive() - d.date_naive()).num_days();
                match ago {
                    0 => format!("{} {}", t("今天", "Today"), d.format("%H:%M")),
                    1 => format!("{} {}", t("昨天", "Yesterday"), d.format("%H:%M")),
                    _ => d.format(t("%-m月%-d日 %H:%M", "%b %-d %H:%M")).to_string(),
                }
            })
            .unwrap_or_else(|| "—".into());
        let mut date = format!("{} {stamp}", t("上次更新", "Updated"));
        if width(&p, &date, 12., false) > 130. {
            date = stamp
        }
        let info = area(61., top + 30., 158., 22.);
        if checking {
            if motion {
                ctx.request_repaint_after(Duration::from_millis(33))
            }
            let track = area(62., top + 40., 22., 3.);
            p.rect_filled(track, 2, EDGE);
            p.rect_filled(
                box_at(track.min, sweep(elapsed), 0., 9., 3.),
                2,
                rgb(0x5477bc),
            );
            line(
                &p,
                area(90., top + 30., 128., 22.),
                t("正在刷新用量", "Refreshing…"),
                12.,
                MUTED,
                false,
                Align::Min,
            );
        } else if let Some(error) = self.feedback.errors.get(&self.selected) {
            let login = error == "login";
            let hint = if login {
                t("请重新登录", "Sign in again")
            } else {
                t("刷新失败 · 可重试", "Refresh failed · Retry")
            };
            line(&p, info, hint, 12., rgb(0xb34d31), false, Align::Min);
            let detail = if login { hint } else { error.as_str() };
            if ui
                .interact(info, ui.id().with("refresh error"), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(format!("{detail}\n{date}"))
                .clicked()
                && idle
            {
                self.start(if login { "login" } else { "refresh" }, &ctx);
            }
        } else if matches!(self.busy, Some((Some(target), _)) if target==self.selected) {
            line(
                &p,
                info,
                t("正在切换账号…", "Switching…"),
                12.,
                MUTED,
                false,
                Align::Min,
            );
        } else if self
            .feedback
            .switched
            .is_some_and(|(id, _)| id == self.selected)
        {
            line(
                &p,
                info,
                t("账号已切换", "Account switched"),
                12.,
                rgb(0x217348),
                false,
                Align::Min,
            );
        } else {
            symbol(
                &p,
                r.min + vec2(67., top + 41.),
                "clock.arrow.circlepath",
                13.,
                MUTED,
                0.,
            );
            line(
                &p,
                area(81., top + 30., 138., 22.),
                &date,
                12.,
                MUTED,
                false,
                Align::Min,
            );
        }
        let labels = if zh {
            ["刷新", "会话备份", "添加账号", "Google 登录"]
        } else {
            ["Refresh", "Backups", "Add account", "Sign in"]
        };
        let mut widths = if zh {
            [84., 100., 108., 120.]
        } else {
            labels.map(|s| width(&p, s, 13., false) + 41.)
        };
        let extra = (actions - 24. - widths.iter().sum::<f32>()) / 4.;
        let start = end - actions;
        let mut x = start;
        for (i, b) in widths.iter_mut().enumerate() {
            if stacked {
                *b = (w - 8.) / 2.;
                if i == 2 {
                    x = 0.
                }
            } else {
                *b += extra
            }
            let btn = area(x, by + if stacked && i > 1 { 42. } else { 0. }, *b, 36.);
            x += *b + 8.;
            let rsp = ui.interact(btn, ui.id().with(("action", i)), Sense::click());
            let enabled = idle && (!checking || i == 1 || i == 2);
            let fade = hover(&rsp, enabled, motion);
            let bg = if !enabled {
                rgb(0xeff1f6)
            } else if rsp.is_pointer_button_down_on() {
                rgb(0xe2e6f1)
            } else {
                Color32::WHITE.lerp_to_gamma(rgb(0xeff2fa), fade)
            };
            p.rect(
                btn.shrink(0.6),
                10,
                bg,
                Stroke::new(1_f32, EDGE.lerp_to_gamma(rgb(0x8c9ac5), fade)),
                StrokeKind::Middle,
            );
            let tw = width(&p, labels[i], 13., false);
            let c = btn.center() - vec2((tw + 8.) / 2., 0.);
            match i {
                0 => symbol(
                    &p,
                    c,
                    "arrow.triangle.2.circlepath",
                    17.,
                    rgb(0x2469d7),
                    elapsed * std::f32::consts::TAU,
                ),
                1 => symbol(&p, c, "archivebox.fill", 15., rgb(0x21804d), 0.),
                _ => {
                    icon(
                        &p,
                        &self.icons[4],
                        Rect::from_center_size(c, vec2(16., 16.)),
                        255,
                    );
                    if i == 2 {
                        let a = c + vec2(6., -5.);
                        p.circle_filled(a, 5., rgb(0x1688ff));
                        for d in [vec2(2.6, 0.), vec2(0., 2.6)] {
                            p.line_segment([a - d, a + d], (1.35, Color32::WHITE));
                        }
                    }
                }
            }
            line(
                &p,
                Rect::from_min_size(c + vec2(16., -13.), vec2(tw + 2., 26.)),
                labels[i],
                13.,
                if enabled { INK } else { MUTED },
                false,
                Align::Min,
            );
            if rsp.clicked() && enabled {
                match i {
                    0 => self.start("refresh", &ctx),
                    1 => open_backups(&self.store),
                    2 => match self.store.add() {
                        Ok(a) => {
                            self.selected = a;
                            self.reload();
                            self.start("login", &ctx)
                        }
                        Err(_) => self.message = t("无法添加", "Cannot add account").into(),
                    },
                    _ => self.start("login", &ctx),
                }
            }
        }
    }
}

#[cfg(target_os = "macos")]
pub(super) fn caption(ctx: &Context, zh: bool) {
    // The transparent system title can otherwise be white on a light canvas.
    TopBottomPanel::top("caption")
        .exact_height(32.)
        .show_separator_line(false)
        .frame(Frame::NONE.fill(CANVAS))
        .show(ctx, |ui| {
            let r = ui.max_rect();
            line(
                ui.painter(),
                box_at(r.min, 84., 0., r.width() - 90., 32.),
                l(zh, "Antigravity 账号助手", "Antigravity Account Assistant"),
                13.,
                rgb(0x57585a),
                true,
                Align::Min,
            );
        });
}

pub(super) fn apply(ui: &mut Ui, strip: Rect, zh: bool, motion: bool) -> bool {
    let rect = Rect::from_min_size(strip.right_top() - vec2(130., 0.), vec2(130., 36.));
    let res = ui.interact(rect, ui.id().with("apply-account"), Sense::click());
    let p = ui.painter_at(rect);
    p.rect_filled(
        rect.shrink(0.5),
        10,
        rgb(0x405ba8).lerp_to_gamma(BLUE, hover(&res, true, motion)),
    );
    line(
        &p,
        rect,
        l(zh, "切换到此账号", "Use this account"),
        14.,
        Color32::WHITE,
        true,
        Align::Center,
    );
    res.clicked()
}
pub(super) fn page_height(cards: usize, feedback: bool) -> f32 {
    let top = if cfg!(target_os = "macos") {
        177.
    } else {
        145.
    };
    top + if cards > 2 { 261. } else { 127. } + if feedback { 36. } else { 12. }
}
#[test]
fn compact_grid() {
    assert_eq!(page_height(1, false), page_height(2, false));
    assert_eq!(page_height(4, false) - page_height(2, false), 134.);
    assert_eq!(page_height(5, true), page_height(4, false) + 24.);
}

#[test]
fn sweep_and_water_match_desktop_timing() {
    for (t, x) in [(0., 0.), (0.65, 13.), (1.3, 0.)] {
        assert!((sweep(t) - x).abs() < 0.001)
    }
    for (layer, period) in [(0, 7.5), (1, 5.8)] {
        for f in [0., 0.01, 0.25, 0.99, 1.] {
            let at = |t| wave_offset(layer, 0.3, t, 127., f);
            assert!((at(0.) - at(period)).abs() < 0.001);
            for step in 0..100 {
                assert!((0.0..=127.).contains(&(127. * (1. - f) + at(step as f32 * 0.1))))
            }
        }
    }
}
