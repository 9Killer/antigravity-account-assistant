use super::*;
#[cfg(target_os = "macos")]
use eframe::egui;
pub(super) const CANVAS: Color32 = rgb(0xfafbfd);
const EDGE: Color32 = rgb(0xdde1ea);
const fn rgb(n: u32) -> Color32 {
    Color32::from_rgb((n >> 16) as u8, (n >> 8) as u8, n as u8)
}
fn box_at(origin: Pos2, x: f32, y: f32, w: f32, h: f32) -> Rect {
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
#[cfg(target_os = "macos")]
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
fn width(p: &Painter, s: &str, size: f32, bold: bool) -> f32 {
    if s.is_empty() {
        return 0.;
    }
    #[cfg(target_os = "macos")]
    if let Some((_, v)) = mask(p, s, size, bold, false, false) {
        return v.x.ceil();
    }
    let _ = bold;
    p.layout_no_wrap(s.into(), FontId::proportional(size), INK)
        .size()
        .x
        .ceil()
}
fn line(p: &Painter, r: Rect, s: &str, size: f32, color: Color32, bold: bool, align: Align) {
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
    #[cfg(target_os = "macos")]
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
    let galley = p.layout_no_wrap(s.into(), FontId::proportional(size), color);
    let pos = locate(galley.size());
    if bold {
        p.galley(pos + vec2(0.5, 0.), galley.clone(), color)
    }
    p.galley(pos, galley, color)
}
fn symbol(p: &Painter, center: Pos2, name: &str, size: f32, color: Color32) {
    #[cfg(target_os = "macos")]
    if let Some((tex, v)) = mask(p, name, size, false, false, true) {
        p.image(
            tex.id(),
            Rect::from_center_size(center, v),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            color,
        );
        return;
    }
    if name == "archivebox.fill" {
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
        p.circle_stroke(center, r, (1.4, color));
        if name.starts_with("clock") {
            p.line(
                vec![center - vec2(0., 3.), center, center + vec2(2., 2.)],
                (1.2, color),
            );
        } else {
            for sign in [-1., 1.] {
                let a = center + vec2(sign * r, 0.);
                p.line(
                    vec![a - vec2(2., 3.) * sign, a, a + vec2(2., -3.) * sign],
                    (1.6, color),
                );
            }
        }
    }
}
fn water(p: &Painter, r: Rect, bg: Color32, accent: Color32, f: f32, motion: bool) {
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
            let wave = if f >= 1. {
                0.
            } else if layer == 0 {
                (u * 6.6 + t * 0.95).sin() * 3.4
            } else {
                (u * 8.8 - t * 1.14 + 0.4).sin() * 4.1
            };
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
    if let Some(n) = remaining
        .strip_suffix('%')
        .and_then(|s| s.parse::<f32>().ok())
    {
        water(&p, rect, bg, tint, (n / 100.).clamp(0., 1.), motion)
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
    let edge = if selected || res.hovered() {
        BLUE
    } else {
        EDGE
    };
    p.rect(
        r.shrink(1.),
        12,
        if selected {
            rgb(0xdde5fb)
        } else {
            Color32::WHITE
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
        let w = ui.available_width();
        let narrow = w < 633.;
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
        let trigger = ui
            .interact(logo, ui.id().with("preferences"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(t("设置", "Settings"));
        let menu = ui.id().with("menu");
        if trigger.clicked() {
            ui.memory_mut(|m| m.toggle_popup(menu))
        }
        popup_below_widget(
            ui,
            menu,
            &trigger,
            PopupCloseBehavior::CloseOnClickOutside,
            |ui| self.settings(ui),
        );
        line(
            &p,
            area(62., top - 2., 155., 31.),
            t("Google 账号", "Accounts"),
            22.,
            INK,
            true,
            Align::Min,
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
        symbol(
            &p,
            r.min + vec2(67., top + 41.),
            "clock.arrow.circlepath",
            13.,
            MUTED,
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
        let extra = ((if narrow { w } else { 436. }) - 24. - widths.iter().sum::<f32>()) / 4.;
        let start = if narrow { 0. } else { w - 436. };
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
            let hovered = idle && rsp.hovered();
            p.rect(
                btn.shrink(0.6),
                10,
                if hovered {
                    rgb(0xeff2fa)
                } else {
                    Color32::WHITE
                },
                Stroke::new(1_f32, if hovered { rgb(0x8c9ac5) } else { EDGE }),
                StrokeKind::Middle,
            );
            let tw = width(&p, labels[i], 13., false);
            let c = btn.center() - vec2((tw + 8.) / 2., 0.);
            match i {
                0 => symbol(&p, c, "arrow.triangle.2.circlepath", 17., rgb(0x2469d7)),
                1 => symbol(&p, c, "archivebox.fill", 15., rgb(0x21804d)),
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
                if idle { INK } else { MUTED },
                false,
                Align::Min,
            );
            if rsp.clicked() && idle {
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

pub(super) fn apply(ui: &mut Ui, strip: Rect, zh: bool) -> bool {
    let rect = Rect::from_min_size(strip.right_top() - vec2(130., 0.), vec2(130., 36.));
    let res = ui.interact(rect, ui.id().with("apply-account"), Sense::click());
    let p = ui.painter_at(rect);
    p.rect_filled(
        rect.shrink(0.5),
        10,
        if res.hovered() { BLUE } else { rgb(0x405ba8) },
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
