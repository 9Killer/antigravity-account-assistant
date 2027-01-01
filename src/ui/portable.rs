// The desktop faces are compiled into the binary, independent of the user's OS.
use eframe::egui::*;
pub(super) fn install(ctx: &Context) {
    let mut defs = FontDefinitions::default();
    for (key, bytes) in [
        (
            "inter500",
            &include_bytes!("../assets/fonts/Inter-500.ttf")[..],
        ),
        (
            "inter600",
            &include_bytes!("../assets/fonts/Inter-600.ttf")[..],
        ),
        (
            "sc500",
            &include_bytes!("../assets/fonts/NotoSansSC-500.ttf")[..],
        ),
        (
            "sc600",
            &include_bytes!("../assets/fonts/NotoSansSC-600.ttf")[..],
        ),
    ] {
        defs.font_data
            .insert(key.into(), FontData::from_static(bytes).into());
    }
    let family = defs.families.get_mut(&FontFamily::Proportional).unwrap();
    let mut bold = family.clone();
    family.splice(..0, ["inter500".into(), "sc500".into()]);
    bold.splice(..0, ["inter600".into(), "sc600".into()]);
    defs.families
        .insert(FontFamily::Name("semibold".into()), bold);
    defs.families
        .get_mut(&FontFamily::Monospace)
        .unwrap()
        .push("sc500".into());
    ctx.set_fonts(defs)
}

#[test]
fn bundled_fonts_cover_the_dashboard() {
    let ctx = Context::default();
    install(&ctx);
    let _ = ctx.run(RawInput::default(), |ctx| {
        ctx.fonts(|fonts| {
            for family in [
                FontFamily::Proportional,
                FontFamily::Name("semibold".into()),
            ] {
                let face = FontId::new(31., family);
                for c in "额度刷新账号登录会话备份第三方模型已用完界面语言".chars()
                {
                    assert!(fonts.has_glyph(&face, c));
                }
                let width = fonts.glyph_width(&face, '0');
                for c in '1'..='9' {
                    assert_eq!(fonts.glyph_width(&face, c), width);
                }
            }
        });
    });
}
