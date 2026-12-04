//! Run the packaged viewer's keyboard paths without a login or native window.
#![allow(dead_code)]
use uuid::Uuid;

mod settings {
    #[derive(Default, PartialEq, Eq)]
    pub enum ChatBar { Always, WhenTyping, #[default] ConversationsOnly }
}

#[path = "../upstream/crates/aurora-viewer/src/ui/twilight_chat_focus.rs"]
mod twilight_chat_focus;
mod notifications {
    pub fn open_conversations(_: &egui::Context, open: &mut bool) { *open = true; }
}
mod widgets {
    pub fn bring_floater_front(_: &egui::Context, _: &str) {}
}

mod dialogue {
    use super::*;
    #[derive(Default, Clone, Copy)]
    enum ChatField { #[default] Bar, Conversation(Option<Uuid>) }

    #[derive(Default)]
    struct Popout { target: Option<Option<Uuid>>, focused: bool }
    impl Popout {
        fn raise(&mut self, target: Option<Uuid>, focus: bool) -> bool {
            if self.target != Some(target) { return false; }
            self.focused = focus;
            true
        }
    }

    #[derive(Default)]
    struct ChatUi {
        drafts: std::collections::HashMap<Option<Uuid>, String>,
        selected: Option<Uuid>, enter_last_field: bool, last_field: ChatField, popped: Popout,
        focus_request: bool, conv_focus_request: bool, contacts: bool, show_profile: bool,
        enter_closes: bool, has_focus: bool, emoji_open: bool, gif_open: bool,
        bar_mode: settings::ChatBar, bar_hidden: bool, typing_dismissed: bool, input: String,
        bar_emoji_open: bool, bar_channel_open: bool, bar_hovered: bool,
    }

    include!(env!("TWILIGHT_DIALOG_METHODS"));

    #[test]
    fn enter_restores_the_selected_session_without_opening_the_nearby_bar() {
        let ctx = egui::Context::default();
        let resident = Uuid::from_u128(1);
        let group = Uuid::from_u128(2);
        for twilight in [false, true] {
            let mut st = ChatUi { selected: Some(group), focus_request: true,
                input: "unsent nearby draft".into(), contacts: true, ..Default::default() };
            let mut open = false;
            st.focus_dialogue(&ctx, &mut open, twilight, |_| true);
            assert!(open && st.conv_focus_request && !st.contacts && !st.bar_shown());
            assert_eq!(st.selected, Some(group));
            assert_eq!(st.input, "unsent nearby draft");
            st.enter_last_field = true;
            st.last_field = ChatField::Conversation(Some(resident));
            st.focus_dialogue(&ctx, &mut open, twilight, |_| true);
            assert_eq!(st.selected, Some(resident));
            st.focus_dialogue(&ctx, &mut open, twilight, |_| false);
            assert_eq!(st.selected, None);
            st.last_field = ChatField::Conversation(Some(group));
            st.popped.target = Some(Some(group));
            open = false;
            st.focus_dialogue(&ctx, &mut open, twilight, |_| true);
            assert!(st.popped.focused && !st.bar_shown());
            assert_eq!(open, twilight);
        }
    }

    #[test]
    fn changing_between_nearby_im_and_group_preserves_each_draft() {
        let resident = Some(Uuid::from_u128(1));
        let group = Some(Uuid::from_u128(2));
        let mut st = ChatUi::default();
        for (id, message) in [(None, "Nearby hello"), (resident, "Private reply"), (group, "Group reply")] {
            st.select_tab(id);
            *st.draft_mut(st.selected) = message.to_owned();
        }
        for (id, message) in [(resident, "Private reply"), (group, "Group reply"), (None, "Nearby hello")] {
            st.select_tab(id);
            assert_eq!(st.selected, id);
            assert_eq!(st.draft_mut(st.selected), message);
            assert!(st.conv_focus_request && !st.bar_shown());
        }
    }

    #[test]
    fn enter_and_send_button_follow_the_saved_choice() {
        let ctx = egui::Context::default();
        for (enabled, button, closed) in [(false,false,false), (true,false,true), (true,true,false), (false,true,false)] {
            let mut st = ChatUi { enter_closes: enabled, ..Default::default() };
            let _ = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let mut draft = String::new();
                    let field = ui.text_edit_singleline(&mut draft);
                    field.request_focus();
                    st.finish_dialogue_enter(&field, button);
                    assert_eq!(super::twilight_chat_focus::take_return(ui.ctx()), closed);
                    assert!(!super::twilight_chat_focus::take_return(ui.ctx()));
                    assert_eq!(field.has_focus(), !closed);
            });
        }
    }
}
