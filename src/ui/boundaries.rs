use super::*;
#[test]
fn malformed_preferences_are_editable() {
    let temp = tempfile::tempdir().unwrap();
    let store = Store {
        root: temp.path().join("app"),
        user: temp.path().join("user"),
    };
    for broken in [json!([]), json!("legacy"), json!(false)] {
        save(
            store.root.join("desktop.json"),
            &json!({"notes":broken,"lang":"en","still":true}),
        )
        .unwrap();
        let mut d = dashboard(&Context::default(), store.clone()).unwrap();
        assert!(d.prefs["notes"].is_object() || d.prefs["notes"].is_null());
        d.prefs["notes"]["sample"] = json!({"plan":"Plus"});
        d.persist();
        assert_eq!(read(store.root.join("desktop.json"))["still"], true);
    }
}
#[test]
fn invalid_values_and_partial_limits() {
    for s in ["abc", "NaN%", "inf%", "-1%", "101%", "42"] {
        assert_eq!(classic::fraction(&json!({"remaining":s})), None, "{s}");
    }
    assert!(classic::fraction(&json!({"remaining":"<1%"})).unwrap() > 0.);
    assert!(classic::fraction(&json!({"remaining":">99%"})).unwrap() < 1.);
    for lang in [true, false] {
        for stamp in ["", "today", "2001-01-01", "bad"] {
            assert!(reset(&json!({"reset":stamp}), lang).is_empty());
        }
        assert!(!reset(&json!({"reset":"2020-01-01T00:00:00Z"}), lang).is_empty());
    }
}
#[test]
fn disconnected_refresh_is_retryable() {
    let mut f = Feedback::default();
    let id = Id::new_v4();
    let (tx, result) = mpsc::channel();
    drop(tx);
    f.pending.insert(
        id,
        Refresh {
            started: 0.,
            result,
        },
    );
    assert!(f.poll());
    assert!(f.errors.contains_key(&id));
    assert!(f.pending.is_empty());
    assert!(!f.poll());
}

#[test]
fn viewport_and_locale_matrix() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let store = Store {
        root: temp.path().join("app"),
        user: temp.path().join("user"),
    };
    let ctx = Context::default();
    let mut desk = dashboard(&ctx, store)?;
    let mut rows = vec![];
    for (name, val) in [
        ("gemini-5h", "<1%"),
        ("gemini-weekly", "0%"),
        ("3p-5h", ">99%"),
        ("3p-weekly", "100%"),
        ("unrecognized-model-daily", "9999"),
    ] {
        rows.push(json!({"name":name,"remaining":val,"reset":"invalid"}));
    }
    for i in 0..12 {
        let a = if i == 0 { desk.selected } else { Id::new_v4() };
        desk.accounts.push(Account {
            a,
            email: format!("{}-{i}@example.org", "long".repeat(14)),
            cache: json!({"plan":"Enterprise","updated":1e22,"rows":[]}),
        });
    }
    desk.active = Some(desk.accounts[1].a);
    for lang in ["zh", "en"] {
        desk.prefs["lang"] = json!(lang);
        for (i, w) in [
            385., 390., 470., 471., 472., 480., 641., 642., 643., 689., 690., 696., 697., 720.,
            1024.,
        ]
        .into_iter()
        .enumerate()
        {
            desk.prefs["still"] = json!(i % 2 == 0);
            desk.accounts[0].cache["rows"] = json!(&rows[..i % 6]);
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(w, 280.));
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ctx| {
                    CentralPanel::default()
                        .frame(
                            Frame::NONE
                                .inner_margin(Margin::symmetric(if w < 690. { 16 } else { 32 }, 0)),
                        )
                        .show(ctx, |ui| {
                            ScrollArea::vertical().show(ui, |ui| desk.screen(ui));
                        });
                },
            );
            let meshes = ctx.tessellate(output.shapes, output.pixels_per_point);
            assert!(!meshes.is_empty());
            for primitive in meshes {
                if let eframe::egui::epaint::Primitive::Mesh(m) = primitive.primitive {
                    assert!(m.vertices.iter().all(|v| v.pos.is_finite()));
                }
            }
        }
    }
    Ok(())
}

#[test]
fn tray_details_during_switch_does_not_retarget_it() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut desk = dashboard(
        &ctx,
        Store {
            root: dir.path().join("app"),
            user: dir.path().join("home"),
        },
    )?;
    let target = desk.selected;
    let (tx, rx) = mpsc::channel();
    desk.busy = Some((Some(target), rx));
    desk.selected = Id::new_v4();
    tx.send(String::new())?;
    assert!(desk.finish_operation(8.));
    assert_eq!(desk.feedback.switched, Some((target, 11.)));
    assert!(!desk.finish_operation(10.));
    Ok(())
}

#[test]
fn only_gear_opens_preferences() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let ctx = Context::default();
    let mut desk = dashboard(
        &ctx,
        Store {
            root: temp.path().join("app"),
            user: temp.path().join("user"),
        },
    )?;
    for (x, expected) in [(21., false), (702., true)] {
        let mut open = false;
        for pressed in [None, Some(true), Some(false)] {
            let mut input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(720., 450.))),
                ..Default::default()
            };
            let pos = pos2(x, 37.);
            input.events.push(Event::PointerMoved(pos));
            if let Some(pressed) = pressed {
                input.events.push(Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                });
            }
            let _ = ctx.run(input, |ctx| {
                CentralPanel::default().frame(Frame::NONE).show(ctx, |ui| {
                    desk.header(ui);
                    open = ui.memory(|m| m.is_popup_open(ui.id().with("menu")));
                });
            });
        }
        assert_eq!(open, expected, "click at x={x}");
    }
    Ok(())
}
#[test]
fn stress_click_resize_scale() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let store = Store {
        root: tmp.path().join("QA 中文"),
        user: tmp.path().join("home"),
    };
    let ctx = Context::default();
    let mut desk = dashboard(&ctx, store.clone())?;
    let mut events = 0;
    for lang in ["auto", "zh", "en"] {
        desk.prefs = json!({"lang":lang,"still":true});
        for scale in [1., 1.25, 1.5, 2.] {
            for width in [
                385., 386., 471., 472., 473., 679., 680., 681., 689., 690., 691., 696., 697., 710.,
                711., 712., 713., 720., 900., 1600.,
            ] {
                let pad = if width < 690. { 16 } else { 32 };
                let gear = pos2(width - pad as f32 - 18., 37.);
                let logo = pos2(pad as f32 + 21., 37.);
                let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, 280.));
                for (pos, expect) in [
                    (logo, false),
                    (gear, true),
                    (logo, false),
                    (gear, true),
                    (gear, false),
                ] {
                    let mut panel = None;
                    for press in [None, Some(true), Some(false), None, None] {
                        let mut input = RawInput {
                            screen_rect: Some(screen),
                            ..Default::default()
                        };
                        input
                            .viewports
                            .get_mut(&ViewportId::ROOT)
                            .unwrap()
                            .native_pixels_per_point = Some(scale);
                        input.events.push(Event::PointerMoved(pos));
                        if let Some(pressed) = press {
                            input.events.push(Event::PointerButton {
                                pos,
                                pressed,
                                button: PointerButton::Primary,
                                modifiers: Modifiers::NONE,
                            });
                        }
                        let _ = ctx.run(input, |ctx| {
                            CentralPanel::default()
                                .frame(Frame::NONE.inner_margin(Margin::symmetric(pad, 0)))
                                .show(ctx, |ui| {
                                    desk.header(ui);
                                    let id = ui.id().with("menu");
                                    panel = ui.memory(|m| {
                                        if m.is_popup_open(id) {
                                            m.area_rect(id)
                                        } else {
                                            None
                                        }
                                    });
                                });
                        });
                    }
                    assert_eq!(
                        panel.is_some(),
                        expect,
                        "width={width} scale={scale} lang={lang}"
                    );
                    if let Some(r) = panel {
                        assert!(screen.expand(1.).contains_rect(r), "{r:?}");
                    }
                    events += 1;
                }
            }
        }
    }
    assert_eq!(events, 1200);
    Ok(())
}

#[test]
fn no_tray_quit_requests_real_exit() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    for lang in ["zh", "en"] {
        let ctx = Context::default();
        let mut desk = dashboard(
            &ctx,
            Store {
                root: tmp.path().join(lang),
                user: tmp.path().join("home"),
            },
        )?;
        desk.prefs = json!({"lang":lang});
        assert!(desk.tray.is_none());
        let mut closed = false;
        for press in [None, Some(true), Some(false)] {
            let mut input = RawInput::default();
            let pos = pos2(52., 192.);
            input.events.push(Event::PointerMoved(pos));
            if let Some(pressed) = press {
                input.events.push(Event::PointerButton {
                    pos,
                    pressed,
                    button: PointerButton::Primary,
                    modifiers: Modifiers::NONE,
                });
            }
            let out = ctx.run(input, |ctx| {
                CentralPanel::default()
                    .frame(Frame::NONE)
                    .show(ctx, |ui| desk.settings(ui));
            });
            closed |= out.viewport_output[&ViewportId::ROOT]
                .commands
                .iter()
                .any(|cmd| matches!(cmd, ViewportCommand::Close));
        }
        assert!(desk.quitting && closed);
    }
    Ok(())
}
