mod classic;
mod menus;
mod quick;
use classic::{card, chip};
#[cfg(target_os = "macos")]
mod native;
use crate::core::Id;
use crate::core::*;
use chrono::{DateTime, Local};
use eframe::egui::*;
use serde_json::{json, Value as V};
use std::{process::Command, sync::mpsc, time::Duration};
const INK: Color32 = Color32::from_rgb(29, 35, 48);
const BLUE: Color32 = Color32::from_rgb(52, 75, 146);
const MUTED: Color32 = Color32::from_rgb(89, 98, 118);
const APP: &[u8] = include_bytes!("assets/app.png");
fn tray_image() -> image::RgbaImage {
    let mut i = bitmap(include_bytes!("assets/menu-mark.png"));
    if !cfg!(target_os = "macos") {
        for pixel in i.pixels_mut() {
            pixel.0[..3].copy_from_slice(&[87, 139, 240]);
        }
    }
    i
}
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
#[cfg(any(not(target_os = "macos"), feature = "portable-preview"))]
mod portable;
#[cfg(any(not(target_os = "macos"), feature = "portable-preview"))]
use portable::install as fonts;
#[cfg(all(target_os = "macos", not(feature = "portable-preview")))]
fn fonts(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    let mut db = fontdb::Database::new();
    let _ = db.load_font_file("/System/Library/Fonts/STHeiti Medium.ttc");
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
            let mut data = FontData::from_owned(bytes.to_vec());
            data.index = index;
            defs.font_data.insert("cjk".into(), data.into());
            for list in defs.families.values_mut() {
                list.push("cjk".into())
            }
        });
    };
    ctx.set_fonts(defs);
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
        d.with_timezone(&Local)
            .format(l(zh, "%-m月%-d日 %H:%M", "%b %-d %H:%M"))
    )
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
struct Refresh {
    started: f64,
    result: mpsc::Receiver<String>,
}
#[derive(Default)]
struct Feedback {
    pending: std::collections::HashMap<Id, Refresh>,
    errors: std::collections::HashMap<Id, String>,
    switched: Option<(Id, f64)>,
}
impl Feedback {
    fn poll(&mut self) -> bool {
        let mut changed = false;
        self.pending.retain(|id, job| {
            let message = match job.result.try_recv() {
                Ok(message) => message,
                Err(mpsc::TryRecvError::Empty) => return true,
                Err(mpsc::TryRecvError::Disconnected) => "Refresh interrupted".into(),
            };
            if message.is_empty() {
                self.errors.remove(id);
            } else {
                self.errors.insert(*id, message);
            }
            changed = true;
            false
        });
        changed
    }
}
struct Desk {
    panel: Option<quick::Panel>,
    feedback: Feedback,
    store: Store,
    accounts: Vec<Account>,
    selected: Id,
    active: Option<Id>,
    prefs: V,
    icons: Vec<TextureHandle>,
    hidden: bool,
    quitting: bool,
    busy: Option<(Option<Id>, mpsc::Receiver<String>)>,
    message: String,
    preferred_height: f32,
    next_cache_check: f64,
    #[cfg(not(target_os = "linux"))]
    tray: Option<tray_icon::TrayIcon>,
    #[cfg(target_os = "linux")]
    tray: Option<ksni::blocking::Handle<Indicator>>,
    #[cfg(target_os = "linux")]
    events: Option<mpsc::Receiver<String>>,
}
impl Desk {
    fn motion(&self, ctx: &Context) -> bool {
        if self.prefs["still"] == true || ctx.input(|i| i.viewport().minimized.unwrap_or(false)) {
            return false;
        }
        #[cfg(target_os = "macos")]
        if native::reduce_motion() {
            return false;
        }
        true
    }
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
        add("panel", l(zh, "账号与额度", "Accounts and quotas"));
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
            use tray_icon::{Icon, TrayIconBuilder};
            let menu = menus::tray_menu(items);
            if let Some(tray) = &self.tray {
                let _ = tray.set_tooltip(Some(l(
                    zh,
                    "Antigravity 账号助手",
                    "Antigravity Account Assistant",
                )));
                tray.set_menu(Some(Box::new(menu)))
            } else {
                let i = tray_image();
                let (w, h) = i.dimensions();
                if let Ok(icon) = Icon::from_rgba(i.into_raw(), w, h) {
                    self.tray = TrayIconBuilder::new()
                        .with_icon(icon)
                        .with_icon_as_template(cfg!(target_os = "macos"))
                        .with_menu_on_left_click(false)
                        .with_tooltip(l(
                            zh,
                            "Antigravity 账号助手",
                            "Antigravity Account Assistant",
                        ))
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
        if self.feedback.pending.contains_key(&a) {
            return;
        }
        self.feedback.switched = None;
        self.feedback.errors.remove(&a);
        if task == "refresh" {
            self.feedback.pending.insert(
                a,
                Refresh {
                    started: ctx.input(|i| i.time),
                    result: rx,
                },
            );
            self.message.clear();
            ctx.request_repaint();
        } else {
            self.busy = Some(((task == "switch").then_some(a), rx));
            self.message = match task {
                "login" => l(
                    zh,
                    "请在浏览器完成 Google 登录",
                    "Complete sign-in in your browser",
                ),
                "switch" => "",
                _ => "",
            }
            .into();
        }
        std::thread::spawn(move || {
            let result = if task == "switch" {
                store.switch(a)
            } else {
                store.refresh(a, task == "login")
            };
            let msg = match result {
                Ok(()) => "",
                Err(e) => match e.to_string().as_str() {
                    "CLI" => l(
                        zh,
                        "未找到 agy，请安装 Antigravity CLI",
                        "Install Antigravity CLI and check PATH",
                    ),
                    "login" if task == "refresh" => "login",
                    "login" => l(zh, "请先完成 Google 登录", "Sign in with Google first"),
                    "conversation" => l(zh,"会话文件无法读取或校验失败，未切换账号。请检查会话备份。","Conversation unreadable or invalid. Account unchanged. Check your backups."),
                    "links" => l(
                        zh,
                        "共享配置需要符号链接权限。Windows 请检查开发者模式。",
                        "Configuration sharing needs symlink permission. Check Windows Developer Mode.",
                    ),
                    "refresh busy" => l(
                        zh,
                        "此账号正在刷新，请稍后重试",
                        "Refresh already in progress. Try again shortly.",
                    ),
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
    fn finish_operation(&mut self, now: f64) -> bool {
        if let Some((switching, msg)) = self.busy.as_ref().and_then(|(a, r)| match r.try_recv() {
            Ok(m) => Some((*a, m)),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => Some((
                *a,
                l(
                    self.zh(),
                    "操作中断，请重试",
                    "Operation interrupted. Retry.",
                )
                .to_owned(),
            )),
        }) {
            if let Some(target) = switching.filter(|_| msg.is_empty()) {
                self.feedback.switched = Some((target, now + 3.));
            }
            self.busy = None;
            self.message = msg;
            return true;
        }
        false
    }
    fn restore_main(&mut self, ctx: &Context) {
        self.hidden = false;
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }
    fn settings(&mut self, ui: &mut Ui) {
        let still = self.prefs["still"] == true;
        let lang = self.prefs["lang"].as_str().unwrap_or("auto");
        match menus::preferences(ui, self.zh(), lang, still, self.tray.is_none()) {
            Some(menus::Preference::Language(k)) => {
                ui.memory_mut(|m| m.close_popup());
                if k == lang {
                    return;
                }
                self.prefs["lang"] = json!(k);
                ui.ctx().send_viewport_cmd(ViewportCommand::Title(
                    l(
                        self.zh(),
                        "Antigravity 账号助手",
                        "Antigravity Account Assistant",
                    )
                    .into(),
                ));
                self.persist();
                self.reload();
            }
            Some(menus::Preference::Quit) => {
                ui.memory_mut(|m| m.close_popup());
                self.quitting = true;
                ui.ctx().send_viewport_cmd(ViewportCommand::Close);
            }
            Some(menus::Preference::Motion) => {
                self.prefs["still"] = json!(!still);
                self.persist();
            }
            None => {}
        }
    }
    fn screen(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let zh = self.zh();
        let t = |a, b| l(zh, a, b);
        let idle = self.busy.is_none();
        ui.spacing_mut().item_spacing = vec2(7., 0.);
        self.header(ui);
        let can_switch = self.active != Some(self.selected)
            && self
                .accounts
                .iter()
                .any(|x| x.a == self.selected && !x.email.is_empty());
        let w = ui.available_width();
        let (strip, _) = ui.allocate_exact_size(vec2(w, 42.), Sense::hover());
        let scroller =
            Rect::from_min_size(strip.min, vec2(w - if can_switch { 141. } else { 0. }, 42.));
        ui.scope_builder(UiBuilder::new().max_rect(scroller), |ui| {
            if !idle {
                ui.disable();
            }
            ScrollArea::horizontal()
                .max_width(scroller.width())
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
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
                            let r = chip(
                                ui,
                                &name,
                                plan,
                                a == self.selected,
                                Some(a) == self.active,
                                &self.icons[4],
                                self.motion(&ctx),
                            );
                            if r.clicked() {
                                r.scroll_to_me(Some(Align::Center));
                                self.selected = a;
                                self.message.clear()
                            }
                            if !ac.email.is_empty() {
                                let current = if note["email"] == ac.email {
                                    text(&note["plan"]).to_owned()
                                } else {
                                    String::new()
                                };
                                let motion = self.motion(&ctx);
                                r.context_menu(|ui| {
                                    if let Some(p) = menus::plan_menu(ui, zh, &current, motion) {
                                        if p.is_empty() {
                                            if let Some(notes) = self.prefs["notes"].as_object_mut()
                                            {
                                                notes.remove(&key);
                                            }
                                        } else {
                                            self.prefs["notes"][&key] =
                                                json!({"email":ac.email,"plan":p});
                                        }
                                        dirty = true;
                                        ui.close_menu();
                                    }
                                });
                            }
                        }
                        if dirty {
                            self.persist()
                        }
                    })
                });
        });
        if can_switch
            && classic::apply(ui, strip, zh, self.motion(&ctx))
            && idle
            && !self.feedback.pending.contains_key(&self.selected)
        {
            self.start("switch", &ctx)
        }
        ui.add_space(9.);
        let (rule, _) = ui.allocate_exact_size(vec2(w, 1.), Sense::hover());
        ui.painter().line_segment(
            [rule.left_center(), rule.right_center()],
            (0.7, Color32::from_gray(215)),
        );
        ui.add_space(14.);
        ui.spacing_mut().item_spacing = vec2(12., 7.);
        if let Some(ac) = self.accounts.iter().find(|x| x.a == self.selected) {
            let mut rows = ac.cache["rows"].as_array().cloned().unwrap_or_default();
            let desired = classic::page_height(rows.len(), !self.message.is_empty());
            if desired != self.preferred_height {
                let window = ctx.screen_rect();
                if window.width() >= 697.
                    && (window.height() - self.preferred_height).abs() <= 1.
                    && !ctx.input(|i| {
                        i.viewport().maximized.unwrap_or(false)
                            || i.viewport().fullscreen.unwrap_or(false)
                    })
                {
                    ctx.send_viewport_cmd(ViewportCommand::InnerSize(vec2(
                        window.width(),
                        desired,
                    )));
                }
                self.preferred_height = desired;
            }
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
            let motion = self.motion(&ctx);
            for pair in rows.chunks(cols) {
                let cols = pair.len();
                ui.horizontal(|ui| {
                    let width = (ui.available_width()
                        - ui.spacing().item_spacing.x * (cols - 1) as f32)
                        / cols as f32;
                    for r in pair {
                        card(ui, r, &rows, width, zh, motion, &self.icons)
                    }
                });
            }
            if motion
                && rows
                    .iter()
                    .any(|r| classic::fraction(r).is_some_and(|f| f > 0. && f < 1.))
            {
                ctx.request_repaint_after(Duration::from_millis(50))
            }
            if !self.message.is_empty() {
                ui.add_space(3.);
            }
        }
        if self.message.is_empty() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if !idle {
                ui.spinner();
            }
            ui.colored_label(MUTED, &self.message);
        });
    }
}
// On Windows a hidden HWND no longer receives the invalidation-based paints
// that drive eframe's event polling. Keep polling at the ordinary tray cadence
// until the main window is visible again. Windows owns the timer with the HWND.
#[cfg(windows)]
fn start_hidden_pump(frame: &eframe::Frame) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::{
        Foundation::HWND,
        UI::WindowsAndMessaging::{IsWindowVisible, KillTimer, PostMessageW, SetTimer, WM_PAINT},
    };
    unsafe extern "system" fn poll(hwnd: HWND, _: u32, id: usize, _: u32) {
        if IsWindowVisible(hwnd) != 0 {
            KillTimer(hwnd, id);
        } else {
            PostMessageW(hwnd, WM_PAINT, 0, 0);
        }
    }
    let Ok(handle) = frame.window_handle() else {
        return false;
    };
    let RawWindowHandle::Win32(w) = handle.as_raw() else {
        return false;
    };
    // Called on the owning GUI thread. No borrowed state crosses the callback.
    unsafe { SetTimer(w.hwnd.get() as HWND, 0x414759, 250, Some(poll)) != 0 }
}

impl eframe::App for Desk {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        [0.; 4]
    }
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        #[cfg(target_os = "linux")]
        if self.tray.as_ref().is_some_and(|t| t.is_closed()) {
            self.tray = None;
            self.events = None;
            if self.hidden {
                self.restore_main(ctx);
            }
        }
        if self.feedback.poll() {
            self.reload()
        }
        let now = ctx.input(|i| i.time);
        // Follow changes made through the CLI without making network requests.
        if now >= self.next_cache_check && self.busy.is_none() {
            self.next_cache_check = now + 2.;
            if self.store.active() != self.active
                || self.accounts.iter().any(|ac| {
                    !self.feedback.pending.contains_key(&ac.a)
                        && read(self.store.file("usage", ac.a)) != ac.cache
                })
            {
                self.reload()
            }
        }
        if self.feedback.switched.is_some_and(|(_, end)| end <= now) {
            self.feedback.switched = None;
        }
        if self.finish_operation(now) {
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
            let mut anchor = None;
            #[cfg(not(target_os = "linux"))]
            {
                use tray_icon::{MouseButton, MouseButtonState, TrayIconEvent};
                for event in TrayIconEvent::receiver().try_iter() {
                    if let TrayIconEvent::Click {
                        rect,
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let scale = ctx.pixels_per_point();
                        anchor = Some(pos2(
                            (rect.position.x as f32 + rect.size.width as f32 / 2.) / scale,
                            (rect.position.y as f32 + rect.size.height as f32 / 2.) / scale,
                        ));
                    }
                }
            }
            if let Some(key) = action {
                match key.as_str() {
                    "quit" => {
                        self.quitting = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                        return;
                    }
                    "open" => {
                        self.panel = None;
                        self.restore_main(ctx);
                    }
                    _ => {
                        let mut parts =
                            key.split(':').skip(1).filter_map(|s| s.parse::<f32>().ok());
                        let screen = ctx
                            .input(|i| i.viewport().monitor_size)
                            .unwrap_or(vec2(1440., 900.));
                        anchor = Some(pos2(
                            parts.next().unwrap_or(screen.x),
                            parts.next().unwrap_or(20.),
                        ));
                    }
                }
            }
            if let Some(point) = anchor {
                if self.panel.take().is_none() {
                    self.panel = Some(quick::Panel::new(
                        self.active.unwrap_or(self.selected),
                        point,
                    ));
                }
            }
            if let Some(mut panel) = self.panel.take() {
                use quick::Action;
                match panel.show(self, ctx) {
                    Some(Action::Quit) => {
                        self.quitting = true;
                        ctx.send_viewport_cmd(ViewportCommand::Close);
                        return;
                    }
                    Some(Action::Close) => {}
                    Some(action @ (Action::Details | Action::Open)) => {
                        if action == Action::Details && self.busy.is_none() {
                            self.selected = panel.preview;
                            self.message.clear();
                        }
                        self.restore_main(ctx);
                    }
                    Some(Action::Switch) => {
                        self.selected = panel.preview;
                        self.start("switch", ctx);
                        self.panel = Some(panel);
                    }
                    None => self.panel = Some(panel),
                }
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if !self.quitting && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.memory_mut(|m| m.close_popup());
            #[cfg(windows)]
            let can_hide = self.tray.is_some() && start_hidden_pump(_frame);
            #[cfg(not(windows))]
            let can_hide = self.tray.is_some();
            if can_hide {
                self.hidden = true;
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            } else {
                // Keep a way back when the desktop has no usable tray.
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }
        }
        if self.hidden {
            return;
        }
        #[cfg(target_os = "macos")]
        classic::caption(ctx, self.zh());
        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(classic::CANVAS)
                    .inner_margin(Margin::symmetric(
                        if ctx.screen_rect().width() < 690. {
                            16
                        } else {
                            32
                        },
                        0,
                    )),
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
        .with_inner_size([
            720.,
            if cfg!(target_os = "macos") {
                450.
            } else {
                418.
            },
        ])
        .with_fullsize_content_view(true)
        .with_titlebar_shown(false)
        .with_title_shown(false)
        .with_min_inner_size([385., 280.])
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
            let mut desk = dashboard(ctx, store)?;
            desk.reload();
            ctx.send_viewport_cmd(ViewportCommand::Title(
                l(
                    desk.zh(),
                    "Antigravity 账号助手",
                    "Antigravity Account Assistant",
                )
                .into(),
            ));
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
    fn watcher_offline(&self, _: ksni::OfflineReason) -> bool {
        // Stop the handle so update() restores the main window if the tray disappears.
        false
    }
    fn id(&self) -> String {
        "AgyDesk".into()
    }
    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        let img = tray_image();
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
    fn activate(&mut self, x: i32, y: i32) {
        let _ = self.tx.send(format!("panel:{x}:{y}"));
    }
    fn menu(&self) -> Vec<ksni::MenuItem<Self>> {
        let mut menu: Vec<_> = self
            .items
            .iter()
            .cloned()
            .map(|(key, label)| {
                ksni::menu::StandardItem {
                    label,
                    icon_name: match key.as_str() {
                        "open" => "go-home",
                        "panel" => "view-list-details",
                        _ => "application-exit",
                    }
                    .into(),
                    activate: Box::new(move |t: &mut Self| {
                        let _ = t.tx.send(key.clone());
                    }),
                    ..Default::default()
                }
                .into()
            })
            .collect();
        if let Some(quit) = menu.pop() {
            menu.push(ksni::MenuItem::Separator);
            menu.push(quit);
        }
        menu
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

#[test]
fn refresh_results_stay_with_their_account() {
    let (a, b) = (Id::new_v4(), Id::new_v4());
    let mut state = Feedback::default();
    let (tx, a_result) = mpsc::channel();
    let (ty, b_result) = mpsc::channel();
    state.pending.insert(
        a,
        Refresh {
            started: 0.,
            result: a_result,
        },
    );
    state.pending.insert(
        b,
        Refresh {
            started: 0.,
            result: b_result,
        },
    );
    assert!(!state.poll());
    ty.send("timeout".into()).unwrap();
    assert!(state.poll());
    assert!(state.pending.contains_key(&a));
    assert_eq!(state.errors.get(&b).unwrap(), "timeout");
    tx.send(String::new()).unwrap();
    assert!(state.poll());
    assert!(state.pending.is_empty());
    assert!(!state.errors.contains_key(&a));
    assert!(state.errors.contains_key(&b));
}

fn dashboard(ctx: &Context, store: Store) -> anyhow::Result<Desk> {
    fonts(ctx);
    ctx.set_visuals(Visuals::light());
    ctx.style_mut(|s| {
        menus::style(s);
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
    if !prefs["notes"].is_object() && !prefs["notes"].is_null() {
        prefs["notes"] = json!({});
    }
    let desk = Desk {
        panel: None,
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
            texture(ctx, include_bytes!("assets/google-g.png"), "google"),
        ],
        hidden: false,
        quitting: false,
        busy: None,
        feedback: Feedback::default(),
        message: String::new(),
        next_cache_check: 2.,
        preferred_height: classic::page_height(4, false),
        tray: None,
        #[cfg(target_os = "linux")]
        events: None,
    };
    Ok(desk)
}

#[test]
fn render_bilingual_dashboard_offline() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let store = Store {
        root: temp.path().join("app"),
        user: temp.path().join("home"),
    };
    let ctx = Context::default();
    let mut desk = dashboard(&ctx, store)?;
    desk.accounts.push(Account{a:desk.selected,email:"alex@example.com".into(),
 cache:json!({"plan":"Pro","rows":[{"name":"gemini-5h","remaining":"94%"},{"name":"gemini-weekly","remaining":"0%"}]})});
    desk.active = Some(desk.selected);
    for (lang, width) in [("en", 720.), ("zh", 720.), ("en", 390.), ("zh", 390.)] {
        desk.prefs["lang"] = json!(lang);
        assert_eq!(desk.zh(), lang == "zh");
        let output = ctx.run(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 800.))),
                ..Default::default()
            },
            |ctx| {
                CentralPanel::default().show(ctx, |ui| desk.screen(ui));
            },
        );
        assert!(output.shapes.len() > 15);
        assert!(!ctx
            .tessellate(output.shapes, output.pixels_per_point)
            .is_empty());
    }
    Ok(())
}

#[cfg(test)]
mod boundaries;
