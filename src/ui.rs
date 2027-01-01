use crate::core::Id;
use crate::core::*;
use chrono::{DateTime, Local};
use eframe::egui::*;
use serde_json::{json, Value as V};
use std::{process::Command, sync::mpsc, time::Duration};
const INK: Color32 = Color32::from_rgb(25, 39, 65);
const BLUE: Color32 = Color32::from_rgb(42, 89, 196);
const MUTED: Color32 = Color32::from_rgb(79, 98, 125);
const APP: &[u8] = include_bytes!("assets/app.png");
fn bitmap(b: &[u8]) -> image::RgbaImage {
    image::load_from_memory(b).unwrap().into_rgba8()
}
fn texture(ctx: &Context, b: &[u8], name: &str) -> TextureHandle {
    let im = bitmap(b);
    ctx.load_texture(
        name,
        ColorImage::from_rgba_unmultiplied(
            [im.width() as usize, im.height() as usize],
            im.as_raw(),
        ),
        Default::default(),
    )
}
fn fonts(ctx: &Context) {
    let mut db = fontdb::Database::new();
    for path in [
        "/System/Library/Fonts/STHeiti Medium.ttc",
        "C:/Windows/Fonts/msyh.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    ] {
        if db.load_font_file(path).is_ok() {
            break;
        }
    }
    if db.is_empty() {
        db.load_system_fonts()
    }
    if let Some(face) = db
        .faces()
        .find(|f| {
            f.families.iter().any(|(s, _)| {
                [
                    "Heiti SC",
                    "Microsoft YaHei",
                    "Noto Sans CJK SC",
                    "WenQuanYi",
                    "Source Han Sans SC",
                    "PingFang SC",
                    "Noto Sans SC",
                ]
                .iter()
                .any(|n| s.contains(n))
            })
        })
        .or_else(|| {
            db.faces().find(|f| {
                f.families
                    .iter()
                    .any(|(s, _)| s.contains("Heiti") || s.contains("YaHei") || s.contains("CJK"))
            })
        })
    {
        db.with_face_data(face.id, |bytes, index| {
            let mut defs = FontDefinitions::default();
            let mut data = FontData::from_owned(bytes.to_vec());
            data.index = index;
            defs.font_data.insert("cjk".into(), data.into());
            for list in defs.families.values_mut() {
                list.push("cjk".into())
            }
            ctx.set_fonts(defs);
        });
    };
}
fn l(zh: bool, a: &'static str, b: &'static str) -> &'static str {
    if zh {
        a
    } else {
        b
    }
}
fn label(key: &str, zh: bool) -> String {
    let Some((kind, period)) = key.rsplit_once('-') else {
        return key.to_owned();
    };
    let name = match kind {
        "gemini" => "Gemini",
        "3p" => l(zh, "第三方模型", "Third-party"),
        other => other,
    };
    let time = match period {
        "weekly" => l(zh, "本周", "Weekly"),
        "5h" => l(zh, "5 小时", "5 hours"),
        "daily" => l(zh, "每日", "Daily"),
        "monthly" => l(zh, "每月", "Monthly"),
        s => s,
    };
    format!("{name} · {time}")
}
fn status(r: &V, rows: &[V], zh: bool) -> &'static str {
    if r["availability"] == "disabled" {
        if let Some(base) = text(&r["name"]).strip_suffix("-5h") {
            if rows.iter().any(|w| {
                w["name"] == format!("{base}-weekly")
                    && w["availability"] != "disabled"
                    && matches!(text(&w["remaining"]), "0%" | "0")
            }) {
                return l(zh, "周额度已用完", "Weekly quota used up");
            }
        }
        return l(zh, "此项额度暂不可用", "Quota unavailable");
    }
    if matches!(text(&r["remaining"]), "0%" | "0") {
        return l(zh, "额度已用完", "Quota used up");
    }
    ""
}
fn reset(r: &V, zh: bool) -> String {
    let Ok(d) = DateTime::parse_from_rfc3339(text(&r["reset"])) else {
        return String::new();
    };
    let mins = (d.signed_duration_since(Local::now()).num_seconds() + 59) / 60;
    if mins <= 0 {
        return l(zh, "已到重置时间，请刷新", "Refresh to check reset").into();
    }
    let duration = if mins >= 1440 {
        format!("{}d {}h", mins / 1440, mins / 60 % 24)
    } else {
        format!("{}h {}m", mins / 60, mins % 60)
    };
    format!(
        "{duration} {} · {}",
        l(zh, "后重置", "to reset"),
        d.with_timezone(&Local).format("%m/%d %H:%M")
    )
}
fn card(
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
    let weekly = key.ends_with("weekly");
    let (bg, accent) = match (third, weekly) {
        (false, false) => ([226, 241, 255], [92, 164, 230]),
        (false, true) => ([239, 237, 255], [143, 133, 224]),
        (true, false) => ([255, 236, 232], [231, 135, 115]),
        _ => ([255, 244, 219], [232, 175, 62]),
    };
    let (rect, _) = ui.allocate_exact_size(vec2(width, 142.), Sense::hover());
    let p = ui.painter_at(rect);
    p.rect_filled(rect, 16, Color32::from_rgb(bg[0], bg[1], bg[2]));
    let remaining = text(&r["remaining"]);
    let fraction = remaining.trim_end_matches('%').parse::<f32>().unwrap_or(0.) / 100.;
    if remaining.ends_with('%') && fraction > 0. {
        let t = if motion {
            ui.input(|i| i.time as f32)
        } else {
            0.
        };
        for (offset, opacity) in [(0., 48), (2., 65)] {
            let mut mesh = Mesh::default();
            let mix = |i: usize| {
                ((bg[i] as i32 * (200 - opacity) + accent[i] as i32 * opacity) / 200) as u8
            };
            let c = Color32::from_rgb(mix(0), mix(1), mix(2));
            for i in 0..=100u32 {
                let x = width * i as f32 / 100.;
                let edge = (16. - x.min(width - x)).max(0.);
                let pad = 16. - (256. - edge * edge).max(0.).sqrt();
                let y = (rect.height() * (1. - fraction)
                    + (x * 0.027 + t * (1. + offset * 0.25) + offset).sin() * 3.)
                    .clamp(pad, rect.height() - pad);
                mesh.colored_vertex(rect.min + vec2(x, y), c);
                mesh.colored_vertex(rect.min + vec2(x, rect.height() - pad), c);
                let n = i * 2;
                if n >= 2 {
                    mesh.add_triangle(n - 2, n - 1, n);
                    mesh.add_triangle(n - 1, n, n + 1)
                }
            }
            p.add(Shape::mesh(mesh));
        }
    }
    for (j, i) in (if third {
        vec![2, 3]
    } else if key.starts_with("gemini-") {
        vec![1]
    } else {
        vec![]
    })
    .into_iter()
    .enumerate()
    {
        p.image(
            icons[i].id(),
            Rect::from_min_size(
                rect.right_top() + vec2(-63. - j as f32 * 42., 43.),
                vec2(46., 46.),
            ),
            Rect::from_min_max(Pos2::ZERO, pos2(1., 1.)),
            Color32::from_white_alpha(88),
        );
    }
    let put = |y: f32, s: &str, size: f32, color| {
        p.text(
            rect.min + vec2(16., y),
            Align2::LEFT_TOP,
            s,
            FontId::proportional(size),
            color,
        );
    };
    put(13., &label(key, zh), 17., INK);
    put(
        37.,
        if remaining.is_empty() {
            "—"
        } else {
            remaining
        },
        37.,
        INK,
    );
    put(85., status(r, all, zh), 14., Color32::from_rgb(145, 65, 40));
    put(111., &reset(r, zh), 13., MUTED);
}
fn short(s: &str) -> &str {
    for p in ["Ultra", "Plus", "Pro", "Starter", "Free"] {
        if s.split_whitespace().any(|w| w.eq_ignore_ascii_case(p)) {
            return p;
        }
    }
    s
}
struct Account {
    a: Id,
    email: String,
    cache: V,
}
struct Desk {
    store: Store,
    accounts: Vec<Account>,
    selected: Id,
    active: Option<Id>,
    prefs: V,
    icons: Vec<TextureHandle>,
    quitting: bool,
    busy: Option<mpsc::Receiver<String>>,
    message: String,
    #[cfg(not(target_os = "linux"))]
    tray: Option<tray_icon::TrayIcon>,
    #[cfg(target_os = "linux")]
    tray: Option<ksni::blocking::Handle<Indicator>>,
    #[cfg(target_os = "linux")]
    events: Option<mpsc::Receiver<String>>,
}
impl Desk {
    fn zh(&self) -> bool {
        match text(&self.prefs["lang"]) {
            "zh" => true,
            "en" => false,
            _ => sys_locale::get_locale()
                .unwrap_or_default()
                .starts_with("zh"),
        }
    }
    fn persist(&mut self) {
        if save(self.store.root.join("desktop.json"), &self.prefs).is_err() {
            self.message = l(self.zh(), "设置未保存", "Could not save preferences").into()
        }
    }
    fn reload(&mut self) {
        self.active = self.store.active();
        self.accounts = self
            .store
            .accounts()
            .into_iter()
            .map(|a| Account {
                a,
                email: text(&read(self.store.file("identities", a))["email"]).into(),
                cache: read(self.store.file("usage", a)),
            })
            .collect();
        let mut items = Vec::new();
        let zh = self.zh();
        let mut add = |id: &str, title: &str| items.push((id.to_owned(), title.to_owned()));
        add("open", l(zh, "打开账号助手", "Open AgyDesk"));
        for ac in &self.accounts {
            if !ac.email.is_empty() {
                let marker = if Some(ac.a) == self.active {
                    "✓ "
                } else {
                    "    "
                };
                let summary = ac.cache["rows"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter(|r| text(&r["name"]).starts_with("gemini-"))
                    .map(|r| format!("{} {}", label(text(&r["name"]), zh), text(&r["remaining"])))
                    .collect::<Vec<_>>()
                    .join("   ");
                add(
                    &ac.a.to_string(),
                    &format!("{marker}{}   {summary}", ac.email),
                );
            }
        }
        add("quit", l(zh, "退出", "Quit"));

        #[cfg(target_os = "linux")]
        {
            use ksni::blocking::TrayMethods;
            if let Some(tray) = &self.tray {
                tray.update(move |v| v.items = items);
            } else {
                let (tx, rx) = mpsc::channel();
                self.events = Some(rx);
                self.tray = Indicator { items, tx }.spawn().ok();
            }
        }
        #[cfg(not(target_os = "linux"))]
        {
            use tray_icon::{
                menu::{Menu, MenuItem},
                Icon, TrayIconBuilder,
            };
            let menu = Menu::new();
            for (id, title) in items {
                let _ = menu.append(&MenuItem::with_id(id, title, true, None));
            }
            if let Some(tray) = &self.tray {
                tray.set_menu(Some(Box::new(menu)))
            } else {
                let i = bitmap(APP);
                let (w, h) = i.dimensions();
                if let Ok(icon) = Icon::from_rgba(i.into_raw(), w, h) {
                    self.tray = TrayIconBuilder::new()
                        .with_icon(icon)
                        .with_menu(Box::new(menu))
                        .build()
                        .ok();
                }
            }
        }
    }
    fn start(&mut self, task: &'static str, ctx: &Context) {
        if self.busy.is_some() {
            return;
        }
        let a = self.selected;
        let store = self.store.clone();
        let zh = self.zh();
        let ctx = ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.busy = Some(rx);
        self.message = match task {
            "login" => l(
                zh,
                "请在浏览器完成 Google 登录",
                "Complete sign-in in your browser",
            ),
            "switch" => l(zh, "正在切换账号…", "Switching…"),
            _ => l(zh, "正在刷新额度…", "Refreshing…"),
        }
        .into();
        std::thread::spawn(move || {
            let result = if task == "switch" {
                store.switch(a)
            } else {
                store.refresh(a, task == "login")
            };
            let msg = match result {
                Ok(()) if task == "switch" => l(
                    zh,
                    "已切换，新开的终端会话将使用此账号",
                    "Switched for new terminal sessions",
                ),
                Ok(()) => l(zh, "额度已更新", "Quota updated"),
                Err(e) => match e.to_string().as_str() {
                    "CLI" => l(
                        zh,
                        "未找到 agy，请安装 Antigravity CLI",
                        "Install Antigravity CLI and check PATH",
                    ),
                    "login" => l(zh, "请先完成 Google 登录", "Sign in with Google first"),
 "links"=>l(zh,"共享配置需要符号链接权限。Windows 请检查开发者模式。","Configuration sharing needs symlink permission. Check Windows Developer Mode."),
                    "timeout" => l(
                        zh,
                        "请求超时，请检查网络后重试",
                        "Timed out. Check your connection and retry.",
                    ),
                    _ if task == "switch" => l(
                        zh,
                        "未能切换，请检查配置和会话目录权限",
                        "Switch failed. Check profile and conversation permissions.",
                    ),
                    _ => l(
                        zh,
                        "未取得新额度，请检查 agy 版本、网络及配置权限",
                        "Refresh failed. Check agy version, network and profile permissions.",
                    ),
                },
            };
            let _ = tx.send(msg.to_owned());
            ctx.request_repaint();
        });
    }
    fn screen(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let zh = self.zh();
        let t = |a, b| l(zh, a, b);
        let idle = self.busy.is_none();
        ui.horizontal_wrapped(|ui| {
            ui.image((self.icons[0].id(), vec2(53., 53.)));
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(t("Google 账号", "Google accounts"))
                        .size(24.)
                        .strong(),
                );
                let date = self
                    .accounts
                    .iter()
                    .find(|x| x.a == self.selected)
                    .and_then(|x| x.cache["updated"].as_f64())
                    .and_then(|s| DateTime::from_timestamp(s as i64, 0))
                    .map(|d| d.with_timezone(&Local).format("%m/%d %H:%M").to_string())
                    .unwrap_or_else(|| "—".into());
                ui.label(
                    RichText::new(format!("{}  {date}", t("上次更新", "Updated")))
                        .color(MUTED)
                        .size(13.),
                );
            });
            ui.add_space(12.);
            ui.add_enabled_ui(idle, |ui| {
                ui.horizontal_wrapped(|ui| {
                    if ui
                        .add(
                            Button::new(RichText::new(t("刷新", "Refresh")).color(Color32::WHITE))
                                .fill(BLUE),
                        )
                        .clicked()
                    {
                        self.start("refresh", &ctx)
                    }
                    if ui.button(t("会话备份", "Backups")).clicked() {
                        open_backups(&self.store);
                    }
                    if ui.button(t("添加账号", "Add account")).clicked() {
                        match self.store.add() {
                            Ok(a) => {
                                self.selected = a;
                                self.reload();
                                self.start("login", &ctx)
                            }
                            Err(_) => self.message = t("无法添加", "Cannot add account").into(),
                        }
                    }
                    if ui.button(t("Google 登录", "Sign in")).clicked() {
                        self.start("login", &ctx)
                    }
                    ui.menu_button(t("设置", "Settings"), |ui| {
                        ui.label(format!("AgyDesk {}", env!("CARGO_PKG_VERSION")));
                        ui.separator();
                        for (k, name) in [
                            ("auto", t("跟随系统", "System")),
                            ("zh", "简体中文"),
                            ("en", "English"),
                        ] {
                            if ui.selectable_label(self.prefs["lang"] == k, name).clicked() {
                                self.prefs["lang"] = json!(k);
                                self.persist();
                                self.reload();
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                        let mut still = self.prefs["still"] == true;
                        if ui
                            .checkbox(&mut still, t("减少动态效果", "Reduce motion"))
                            .changed()
                        {
                            self.prefs["still"] = json!(still);
                            self.persist()
                        }
                    });
                });
            });
        });
        ui.add_space(14.);
        ui.add_enabled_ui(idle, |ui| {
            ui.horizontal_wrapped(|ui| {
                let mut dirty = false;
                for (i, ac) in self.accounts.iter().enumerate() {
                    let a = ac.a;
                    let key = a.to_string();
                    let name = if ac.email.is_empty() {
                        format!("{} {}", t("账号", "Account"), i + 1)
                    } else {
                        ac.email.clone()
                    };
                    let note = &self.prefs["notes"][&key];
                    let plan = if note["email"] == ac.email {
                        short(text(&note["plan"]))
                    } else {
                        short(text(&ac.cache["plan"]))
                    };
                    let mark = if Some(a) == self.active {
                        t("当前 · ", "Active · ")
                    } else {
                        ""
                    };
                    let title = format!("{mark}{name}  {plan}");
                    let selected = a == self.selected;
                    let r = ui.add(
                        Button::new(RichText::new(title.trim_end()).color(if selected {
                            BLUE
                        } else {
                            INK
                        }))
                        .fill(if selected {
                            Color32::from_rgb(223, 234, 255)
                        } else {
                            Color32::WHITE
                        })
                        .stroke(Stroke::new(
                            1_f32,
                            if selected {
                                BLUE
                            } else {
                                Color32::from_gray(215)
                            },
                        )),
                    );
                    if r.clicked() {
                        self.selected = a;
                        self.message.clear()
                    }
                    if !ac.email.is_empty() {
                        r.context_menu(|ui| {
                            ui.label(t("订阅备注（仅本机）", "Subscription note"));
                            for p in ["", "Plus", "Pro", "Ultra", "Workspace", "Enterprise"] {
                                if ui
                                    .button(if p.is_empty() {
                                        t("清除备注", "Clear note")
                                    } else {
                                        p
                                    })
                                    .clicked()
                                {
                                    self.prefs["notes"][&key] = if p.is_empty() {
                                        V::Null
                                    } else {
                                        json!({"email":ac.email,"plan":p})
                                    };
                                    dirty = true;
                                    ui.close_menu()
                                }
                            }
                        });
                    }
                }
                if dirty {
                    self.persist()
                }
            });
        });
        ui.add_space(8.);
        ui.separator();
        ui.add_space(8.);
        if let Some(ac) = self.accounts.iter().find(|x| x.a == self.selected) {
            let mut rows = ac.cache["rows"].as_array().cloned().unwrap_or_default();
            rows.sort_by_key(|r| match text(&r["name"]) {
                "gemini-5h" => 0,
                "gemini-weekly" => 1,
                "3p-5h" => 2,
                "3p-weekly" => 3,
                _ => 4,
            });
            if rows.is_empty() {
                ui.add_space(32.);
                ui.vertical_centered(|ui| {
                    ui.heading(t("尚无额度数据", "No quota data yet"));
                    ui.label(t(
                        "登录后点击刷新，查看此账号的可用额度。",
                        "Sign in and refresh to see your quota.",
                    ));
                });
                ui.add_space(32.);
            }
            let cols = if ui.available_width() > 610. && rows.len() > 1 {
                2
            } else {
                1
            };
            let motion = self.prefs["still"] != true;
            for pair in rows.chunks(cols) {
                ui.horizontal(|ui| {
                    let width = (ui.available_width()
                        - ui.spacing().item_spacing.x * (cols - 1) as f32)
                        / cols as f32;
                    for r in pair {
                        card(ui, r, &rows, width, zh, motion, &self.icons)
                    }
                });
            }
            if motion && !rows.is_empty() && !ctx.input(|i| i.viewport().minimized.unwrap_or(false))
            {
                ctx.request_repaint_after(Duration::from_millis(50))
            }
            ui.add_space(6.);
            if self.active != Some(self.selected)
                && !ac.email.is_empty()
                && ui
                    .add_enabled(idle, Button::new(t("切换到此账号", "Use this account")))
                    .clicked()
            {
                self.start("switch", &ctx)
            }
        }
        ui.horizontal_wrapped(|ui| {
            if !idle {
                ui.spinner();
            }
            ui.colored_label(MUTED, &self.message);
        });
    }
}
impl eframe::App for Desk {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if let Some(msg) = self.busy.as_ref().and_then(|r| r.try_recv().ok()) {
            self.busy = None;
            self.message = msg;
            self.reload()
        }
        {
            #[cfg(not(target_os = "linux"))]
            let action = tray_icon::menu::MenuEvent::receiver()
                .try_recv()
                .ok()
                .map(|e| e.id.0);
            #[cfg(target_os = "linux")]
            let action = self.events.as_ref().and_then(|rx| rx.try_recv().ok());
            if let Some(key) = action {
                if key == "quit" {
                    self.quitting = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                    return;
                }
                if let Ok(a) = key.parse::<Id>() {
                    if self.busy.is_none() {
                        self.selected = a;
                        self.start("switch", ctx)
                    }
                }
                ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        #[cfg(not(target_os = "linux"))]
        if self.tray.is_some() && !self.quitting && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(Color32::from_rgb(248, 250, 254))
                    .inner_margin(22),
            )
            .show(ctx, |ui| {
                ScrollArea::vertical().show(ui, |ui| self.screen(ui));
            });
    }
}
pub fn show(store: Store) -> eframe::Result {
    let i = bitmap(APP);
    let (width, height) = i.dimensions();
    let viewport = ViewportBuilder::default()
        .with_inner_size([800., 550.])
        .with_min_inner_size([385., 360.])
        .with_icon(IconData {
            rgba: i.into_raw(),
            width,
            height,
        });
    eframe::run_native(
        "Antigravity · AgyDesk",
        eframe::NativeOptions {
            viewport,
            ..Default::default()
        },
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            fonts(ctx);
            ctx.set_visuals(Visuals::light());
            ctx.style_mut(|s| {
                s.visuals.override_text_color = Some(INK);
                s.spacing.button_padding = vec2(13., 9.);
                s.spacing.item_spacing = vec2(10., 10.);
                s.visuals.widgets.inactive.bg_fill = Color32::WHITE;
                s.visuals.widgets.inactive.weak_bg_fill = Color32::WHITE;
                for w in [
                    &mut s.visuals.widgets.inactive,
                    &mut s.visuals.widgets.hovered,
                    &mut s.visuals.widgets.active,
                ] {
                    w.corner_radius = 10.into();
                }
                s.text_styles
                    .insert(TextStyle::Button, FontId::proportional(15.));
                s.text_styles
                    .insert(TextStyle::Body, FontId::proportional(15.));
            });
            let selected = match store.active().or_else(|| store.accounts().first().copied()) {
                Some(a) => a,
                None => {
                    let a = store.add()?;
                    let native = store.root.join("keychain-account.json");
                    if !native.exists() {
                        save(native, &json!(a.to_string()))?
                    }
                    a
                }
            };
            let mut prefs = read(store.root.join("desktop.json"));
            if !prefs.is_object() {
                prefs = json!({"lang":"auto"})
            }
            let mut desk = Desk {
                store,
                accounts: vec![],
                selected,
                active: None,
                prefs,
                icons: vec![
                    texture(ctx, APP, "app"),
                    texture(ctx, include_bytes!("assets/gemini-color.png"), "gemini"),
                    texture(ctx, include_bytes!("assets/claude-color.png"), "claude"),
                    texture(ctx, include_bytes!("assets/openai.png"), "openai"),
                ],
                quitting: false,
                busy: None,
                message: String::new(),
                tray: None,
                #[cfg(target_os = "linux")]
                events: None,
            };
            desk.reload();
            Ok(Box::new(desk))
        }),
    )
}

fn open_backups(store: &Store) {
    let dir = store.root.join("backups");
    let _ = std::fs::create_dir_all(&dir);
    let _ = Command::new(if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    })
    .arg(dir)
    .spawn();
}
#[cfg(target_os = "linux")]
struct Indicator {
    items: Vec<(String, String)>,
    tx: mpsc::Sender<String>,
}
#[cfg(target_os = "linux")]
impl ksni::Tray for Indicator {
    fn id(&self) -> String {
        "AgyDesk".into()
    }
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let img = bitmap(APP);
        let (w, h) = img.dimensions();
        let mut bytes = img.into_raw();
        for p in bytes.chunks_exact_mut(4) {
            p.rotate_right(1)
        }
        vec![ksni::Icon {
            width: w as i32,
            height: h as i32,
            data: bytes,
        }]
    }
    fn activate(&mut self, _x: i32, _y: i32) {
        let _ = self.tx.send("open".into());
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        self.items
            .iter()
            .cloned()
            .map(|(key, label)| {
                ksni::menu::StandardItem {
                    label,
                    activate: Box::new(move |t: &mut Self| {
                        let _ = t.tx.send(key.clone());
                    }),
                    ..Default::default()
                }
                .into()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn same_model_only() {
        let row = json!({"name":"3p-5h","availability":"disabled"});
        let week = json!({"name":"3p-weekly","remaining":"0%"});
        assert_eq!(
            status(
                &row,
                &[json!({"name":"gemini-weekly","remaining":"0%"})],
                true
            ),
            "此项额度暂不可用"
        );
        assert_eq!(status(&row, &[week.clone()], true), "周额度已用完");
        assert_eq!(status(&week, &[], false), "Quota used up");
    }
    #[test]
    fn language_and_labels() {
        assert_eq!(label("3p-5h", true), "第三方模型 · 5 小时");
        assert_eq!(label("gemini-weekly", false), "Gemini · Weekly");
        assert_eq!(short("Google AI Pro"), "Pro");
    }
}
