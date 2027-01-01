use super::classic::{box_at, line, rgb, symbol, water, CANVAS, EDGE};
use super::*;
const SIZE: Vec2 = vec2(488., 296.);
pub(super) struct Panel {
    pub preview: Id,
    anchor: Pos2,
    focused: bool,
    reveal: bool,
}
#[derive(Debug, PartialEq)]
pub(super) enum Action {
    Open,
    Details,
    Switch,
    Quit,
    Close,
}
impl Panel {
    pub(super) fn new(preview: Id, anchor: Pos2) -> Self {
        Self {
            preview,
            anchor,
            focused: false,
            reveal: true,
        }
    }
    fn origin(&self, screen: Vec2) -> Pos2 {
        let left = self.anchor.x - SIZE.x / 2.;
        let top = if self.anchor.y > screen.y / 2. {
            self.anchor.y - SIZE.y - 22.
        } else {
            self.anchor.y + 18.
        };
        pos2(
            left.clamp(4., (screen.x - SIZE.x - 4.).max(4.)),
            top.clamp(4., (screen.y - SIZE.y - 4.).max(4.)),
        )
    }
    pub(super) fn show(&mut self, desk: &Desk, ctx: &Context) -> Option<Action> {
        let id = ViewportId::from_hash_of("quick-panel");
        let screen = ctx
            .input(|i| i.viewport().monitor_size)
            .unwrap_or(vec2(1440., 900.));
        let builder = ViewportBuilder::default()
            .with_title("AgyDesk")
            .with_position(self.origin(screen))
            .with_inner_size(SIZE)
            .with_resizable(false)
            .with_decorations(false)
            .with_taskbar(false)
            .with_always_on_top()
            .with_active(true)
            .with_transparent(true);
        ctx.show_viewport_immediate(id, builder, |ctx, _| {
            let focused = ctx.input(|i| i.focused);
            if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(Key::Escape))
                || self.focused && !focused
            {
                return Some(Action::Close);
            }
            if !self.focused {
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            self.focused |= focused;
            if desk.motion(ctx) {
                ctx.request_repaint_after(Duration::from_millis(33))
            }
            CentralPanel::default()
                .frame(Frame::NONE)
                .show(ctx, |ui| self.draw(desk, ui))
                .inner
        })
    }
    pub(super) fn draw(&mut self, desk: &Desk, ui: &mut Ui) -> Option<Action> {
        let zh = desk.zh();
        let t = |a, b| l(zh, a, b);
        let motion = desk.motion(ui.ctx());
        let p = ui.painter().clone();
        let origin = ui.min_rect().min;
        let area = |x, y, w, h| box_at(origin, x, y, w, h);
        p.rect(
            area(0., 0., 488., 296.).shrink(0.5),
            16,
            CANVAS,
            (1., EDGE),
            StrokeKind::Inside,
        );
        line(
            &p,
            area(20., 20., 136., 25.),
            t("Google 账号", "Accounts"),
            18.,
            INK,
            true,
            Align::Min,
        );
        let mut result = None;
        ui.scope_builder(UiBuilder::new().max_rect(area(17., 57., 454., 42.)), |ui| {
            ScrollArea::horizontal()
                .id_salt("quick-tabs")
                .max_width(454.)
                .max_height(42.)
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(8., 0.);
                    ui.horizontal(|ui| {
                        for (i, ac) in desk.accounts.iter().enumerate() {
                            let label = if ac.email.is_empty() {
                                format!("{} {}", t("账号", "Account"), i + 1)
                            } else {
                                ac.email.clone()
                            };
                            let note = &desk.prefs["notes"][ac.a.to_string()];
                            let plan = if note["email"] == ac.email {
                                short(text(&note["plan"]))
                            } else {
                                short(text(&ac.cache["plan"]))
                            };
                            let response = chip(
                                ui,
                                &label,
                                plan,
                                self.preview == ac.a,
                                desk.active == Some(ac.a),
                                &desk.icons[4],
                                motion,
                            );
                            if response.clicked() {
                                self.preview = ac.a;
                                self.reveal = true;
                            }
                            if self.reveal && self.preview == ac.a {
                                response.scroll_to_me(Some(Align::Center));
                                self.reveal = false;
                            }
                        }
                    });
                });
        });
        let ac = desk.accounts.iter().find(|a| a.a == self.preview)?;
        if let Some(time) = ac.cache["updated"]
            .as_i64()
            .or_else(|| ac.cache["updated"].as_f64().map(|x| x as i64))
            .and_then(|s| DateTime::from_timestamp(s, 0))
        {
            let local = time.with_timezone(&Local);
            let stamp = local.format(if local.date_naive() == Local::now().date_naive() {
                t("今天 %H:%M", "Today %H:%M")
            } else {
                t("%-m月%-d日 %H:%M", "%b %-d %H:%M")
            });
            line(
                &p,
                area(150., 22., 199., 19.),
                &format!("{} {stamp}", t("上次更新", "Updated")),
                11.,
                MUTED,
                false,
                Align::Max,
            );
        }
        let rows = ac.cache["rows"]
            .as_array()
            .map(Vec::as_slice)
            .unwrap_or_default();
        if rows.is_empty() {
            let r = area(20., 109., 448., 128.);
            p.rect_filled(r, 13, rgb(0xeef1f8));
            line(
                &p,
                r,
                t("暂无缓存用量", "No cached usage yet"),
                13.,
                MUTED,
                false,
                Align::Center,
            );
        } else {
            ui.scope_builder(
                UiBuilder::new().max_rect(area(20., 107., 448., 136.)),
                |ui| {
                    ScrollArea::vertical()
                        .id_salt(("quick-cards", ac.a))
                        .max_height(136.)
                        .show(ui, |ui| {
                            let h = if rows.len() <= 2 { 130. } else { 62. };
                            ui.spacing_mut().item_spacing = vec2(8., 6.);
                            let mut sorted: Vec<_> = rows.iter().collect();
                            sorted.sort_by_key(|row| rank(row));
                            for group in sorted.chunks(2) {
                                ui.horizontal(|ui| {
                                    for r in group {
                                        let w = if group.len() == 1 { 448. } else { 220. };
                                        let (rect, res) =
                                            ui.allocate_exact_size(vec2(w, h), Sense::hover());
                                        let p = ui.painter_at(rect);
                                        let idx = rank(r).min(3);
                                        let bg = rgb([0xe7f2fa, 0xeeedfa, 0xf8eae9, 0xfbeedb][idx]);
                                        let tint =
                                            rgb([0x3981b7, 0x667abd, 0xad626c, 0xaa7132][idx]);
                                        p.rect_filled(rect, 13, bg);
                                        if let Some(f) = classic::fraction(r) {
                                            water(&p, rect, bg, tint, f, motion)
                                        }
                                        let a = |x, y, w, h| box_at(rect.min, x, y, w, h);
                                        let title = label(text(&r["name"]), zh);
                                        let val = text(&r["remaining"]);
                                        let val =
                                            if val.is_empty() || r["availability"] == "disabled" {
                                                "—"
                                            } else {
                                                val
                                            };
                                        if h > 62. {
                                            line(
                                                &p,
                                                a(12., 12., w - 24., 19.),
                                                &title,
                                                13.,
                                                INK,
                                                true,
                                                Align::Min,
                                            );
                                            line(
                                                &p,
                                                a(12., 42., w - 24., 34.),
                                                val,
                                                25.,
                                                INK,
                                                true,
                                                Align::Min,
                                            );
                                        } else {
                                            line(
                                                &p,
                                                a(11., 7., w - 71., 16.),
                                                &title,
                                                11.,
                                                INK,
                                                true,
                                                Align::Min,
                                            );
                                            line(
                                                &p,
                                                a(w - 61., 6., 50., 18.),
                                                val,
                                                13.,
                                                INK,
                                                true,
                                                Align::Max,
                                            );
                                        }
                                        let mut deadline = reset(r, zh);
                                        if r["availability"] == "disabled" {
                                            deadline = status(r, rows, zh).into()
                                        } else if deadline.is_empty() {
                                            deadline = t("暂无重置时间", "No reset time").into()
                                        }
                                        line(
                                            &p,
                                            a(11., h - 23., w - 22., 16.),
                                            deadline.split(" · ").next().unwrap_or_default(),
                                            11.,
                                            MUTED,
                                            false,
                                            Align::Min,
                                        );
                                        res.on_hover_text(format!("{title}  {val}\n{deadline}"));
                                    }
                                });
                            }
                        });
                },
            );
        }
        let other = desk.active != Some(self.preview);
        let mut button = |r: Rect, title: &str, icon: &str, act: Action, enabled: bool| {
            let hover = ui.interact(r, ui.id().with(icon), Sense::click());
            let fg = match act {
                Action::Switch => Color32::WHITE,
                Action::Quit => rgb(0xb63c45),
                _ => INK,
            };
            let base = if act == Action::Switch {
                BLUE
            } else {
                Color32::WHITE
            };
            let fill = if !enabled {
                rgb(0xaab3c9)
            } else if hover.hovered() {
                base.lerp_to_gamma(INK, 0.09)
            } else {
                base
            };
            p.rect(
                r,
                10,
                fill,
                (1., if act == Action::Switch { fill } else { EDGE }),
                StrokeKind::Inside,
            );
            let text_width = classic::width(&p, title, 12., true);
            let center = r.center() - vec2(text_width / 2. + 3., 0.);
            symbol(&p, center, icon, 13., fg, 0.);
            line(
                &p,
                r.translate(vec2(10., 0.)),
                title,
                12.,
                fg,
                true,
                Align::Center,
            );
            if enabled && hover.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                result = Some(act)
            }
        };
        button(
            area(360., 16., 108., 32.),
            t("打开助手", "Open app"),
            "arrow.up.right",
            Action::Open,
            true,
        );
        button(
            area(20., 249., 102., 34.),
            t("退出助手", "Quit"),
            "power",
            Action::Quit,
            true,
        );
        button(
            area(if other { 188. } else { 340. }, 249., 128., 34.),
            t("查看用量详情", "Usage details"),
            "chart.bar",
            Action::Details,
            desk.busy.is_none(),
        );
        if other {
            button(
                area(328., 249., 140., 34.),
                t("切换到此账号", "Use account"),
                "arrow.right",
                Action::Switch,
                !ac.email.is_empty()
                    && desk.busy.is_none()
                    && !desk.feedback.pending.contains_key(&self.preview),
            );
        }
        result
    }
}
fn rank(row: &V) -> usize {
    match text(&row["name"]) {
        "gemini-5h" => 0,
        "gemini-weekly" => 1,
        "3p-5h" => 2,
        "3p-weekly" => 3,
        _ => 4,
    }
}

#[test]
fn tray_preview_requires_confirmation() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    for lang in ["zh", "en"] {
        let ctx = Context::default();
        let mut desk = dashboard(
            &ctx,
            Store {
                root: dir.path().join(lang),
                user: dir.path().join("home"),
            },
        )?;
        desk.prefs["lang"] = json!(lang);
        let first = desk.selected;
        let second = Id::new_v4();
        desk.active = Some(first);
        for (a, email) in [(first, "alex@example.com"), (second, "sam@example.org")] {
            desk.accounts.push(Account{a,email:email.into(),cache:json!({"plan":"Plus","rows":[{"name":"gemini-5h","remaining":"83%"},{"name":"gemini-weekly","remaining":"2%"},{"name":"3p-5h","availability":"disabled"},{"name":"3p-weekly","remaining":"0%"}]})});
        }
        let mut panel = Panel::new(first, pos2(1400., 10.));
        let frame = |panel: &mut Panel, event: Option<(Pos2, bool)>| {
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
                ..Default::default()
            };
            if let Some((pos, pressed)) = event {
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
            let mut action = None;
            let out = ctx.run(input, |ctx| {
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| action = panel.draw(&desk, ui));
            });
            assert!(out.shapes.len() > 25);
            action
        };
        frame(&mut panel, None);
        for pressed in [true, false] {
            assert_eq!(frame(&mut panel, Some((pos2(335., 74.), pressed))), None);
        }
        assert_eq!(panel.preview, second);
        assert_eq!(desk.active, Some(first));
        assert_eq!(desk.selected, first);
        frame(&mut panel, None);
        frame(&mut panel, Some((pos2(392., 266.), true)));
        assert_eq!(
            frame(&mut panel, Some((pos2(392., 266.), false))),
            Some(Action::Switch)
        );
    }
    Ok(())
}

#[test]
fn anchor_fits_screen_edges() {
    for screen in [vec2(1024., 768.), vec2(1920., 1080.), vec2(512., 320.)] {
        for point in [
            pos2(0., 0.),
            pos2(screen.x, 0.),
            pos2(0., screen.y),
            screen.to_pos2(),
        ] {
            let origin = Panel::new(Id::new_v4(), point).origin(screen);
            assert!(
                origin.x >= 0.
                    && origin.y >= 0.
                    && origin.x + SIZE.x <= screen.x
                    && origin.y + SIZE.y <= screen.y
            );
        }
    }
}
