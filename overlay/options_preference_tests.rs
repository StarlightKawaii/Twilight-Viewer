#[test]
fn twilight_preferences_transparency_settings_have_a_searchable_home() {
    let ctx = egui::Context::default();
    let p = crate::theme::Theme::default().palette();
    let mut settings = Settings::default();
    let defaults = Settings::default();
    let mut st = OptionsUi::default();
    let mut result = OptionsResult::default();
    for key in [
        "window_opacity_active",
        "window_opacity_inactive",
        "conversations_opacity",
        "console_opacity",
        "floating_text_opacity",
    ] {
        st.open_setting(key.into());
        run_ui(&ctx, egui::RawInput::default(), |ui| {
            count(ui, &p, &mut settings, &defaults, &mut st, &mut result)
        });
        assert!(
            matches!(st.go_to, Some((Page::Appearance, 3, _))),
            "{key} must open the Transparency tab"
        );
        assert!(!result.changed, "finding a setting must not change it");
    }
    let paths = collected();
    assert_eq!(
        paths
            .iter()
            .filter(|(_, p)| p == "floating_text_opacity")
            .count(),
        1
    );
}
