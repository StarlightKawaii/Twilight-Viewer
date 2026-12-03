//! Saved transparency controls. Text and controls remain readable as surfaces fade.
use super::super::cx::{Cx, F, field};
use aurora_i18n::tr;

fn slider(cx: &mut Cx, label: &str, f: &F<f32>) {
    let get = f.get_mut;
    cx.keywords("transparency opacity alpha").row(
        label,
        tr!("twilight-transparency-help"),
        f,
        |ui, s| {
            let value = get(s);
            let mut percent = (1.0 - *value) * 100.0;
            let changed = ui
                .add(
                    egui::Slider::new(&mut percent, 0.0..=100.0)
                        .suffix("%")
                        .fixed_decimals(0),
                )
                .changed();
            if changed {
                *value = (1.0 - percent / 100.0).clamp(0.0, 1.0);
            }
            changed
        },
    );
}

pub(super) fn page(cx: &mut Cx) {
    cx.group(tr!("twilight-transparency"), |cx| {
        cx.note(tr!("twilight-transparency-help"));
        cx.note(tr!("twilight-transparency-accessibility"));
        cx.greyed(crate::high_contrast::current() || crate::disable_glass::current());
        slider(
            cx,
            tr!("twilight-transparency-active"),
            &field!(window_opacity_active),
        );
        slider(
            cx,
            tr!("twilight-transparency-inactive"),
            &field!(window_opacity_inactive),
        );
        cx.greyed(false);
    });
    cx.group(tr!("common-chat"), |cx| {
        cx.greyed(crate::high_contrast::current() || crate::disable_glass::current());
        slider(
            cx,
            tr!("twilight-transparency-chat"),
            &field!(conversations_opacity),
        );
        cx.toggle(
            tr!("ui-options-opacity-conversations-override"),
            "",
            &field!(conversations_active_opacity_override),
        );
        slider(
            cx,
            tr!("twilight-transparency-console"),
            &field!(console_opacity),
        );
        slider(
            cx,
            tr!("twilight-transparency-bubbles"),
            &field!(chat_bubble_opacity),
        );
        cx.greyed(false);
    });
    cx.group(tr!("twilight-transparency-hover"), |cx| {
        slider(
            cx,
            tr!("twilight-transparency-hover"),
            &field!(floating_text_opacity),
        );
        cx.link(
            tr!("ui-options-floating-text-background"),
            "",
            super::super::Page::Layout.name(),
            super::super::Page::Layout,
            1,
        );
    });
    cx.group(tr!("twilight-transparency-other"), |cx| {
        cx.greyed(crate::high_contrast::current() || crate::disable_glass::current());
        slider(cx, tr!("twilight-transparency-bars"), &field!(bar_opacity));
        slider(
            cx,
            tr!("twilight-transparency-minimap"),
            &field!(minimap_opacity),
        );
        slider(
            cx,
            tr!("twilight-transparency-menus"),
            &field!(menu_opacity),
        );
        cx.toggle(
            tr!("ui-options-opacity-pie-override"),
            "",
            &field!(pie_opacity_override),
        );
        let off = !cx.s.pie_opacity_override;
        cx.subs(off, |cx| {
            slider(cx, tr!("twilight-transparency-pie"), &field!(pie_opacity))
        });
        cx.greyed(false);
    });
}
