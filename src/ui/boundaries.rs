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
