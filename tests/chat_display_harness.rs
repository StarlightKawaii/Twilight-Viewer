// The Python harness inserts the viewer methods verbatim. The small world
// below supplies their clock, mute list and conversation names offline.
use std::{collections::VecDeque, time::{Duration, SystemTime}};
#[derive(Clone, Copy, Default, PartialEq)]
struct Uuid(u8);
impl Uuid {
    fn nil() -> Self { Self(0) }
    fn is_nil(self) -> bool { self.0 == 0 }
}
#[derive(Clone)]
enum ChatKind { System, Local }
#[derive(Clone)]
enum Origin { Live }
#[derive(Clone)]
struct ChatLine {
    time: SystemTime, text: String, from: String, kind: ChatKind, source: Uuid,
    origin: Origin, speaker: (), blocked: bool, beyond_range: bool,
}
fn said_by_resident(line: &ChatLine) -> bool { matches!(line.kind, ChatKind::Local) }
fn line(second: u64, body: &str, id: u8) -> ChatLine {
    ChatLine {
        time: SystemTime::UNIX_EPOCH + Duration::from_secs(second),
        from: "Jane".into(), text: body.into(), source: Uuid(id), kind: ChatKind::Local,
        origin: Origin::Live, speaker: (), blocked: false, beyond_range: false,
    }
}
mod names { pub enum NameScope { World } }
#[derive(Default)] struct Status { dnd: bool }
#[derive(Default)] struct Mutes { muted: Uuid }
impl Mutes { fn text_muted(&self, id: &Uuid, _: &str) -> bool { *id == self.muted } }
#[derive(Default)] struct World {
    chat: VecDeque<ChatLine>, corner_previews: VecDeque<ChatLine>,
    agent_id: Uuid, mutes: Mutes, status: Status,
}
impl World {
    fn is_group_session(&self, id: &Uuid) -> bool { id.0 == 9 }
    fn session_title(&self, _: &Uuid) -> String { "Moon Club".into() }
    fn rlva_freeze_line(&self, _: names::NameScope, _: &mut ChatLine) {}
    /* receive */
}
#[derive(Clone, Copy, PartialEq)]
enum ChatStyle { Aurora, Compact, Bubbles, Legacy }
struct Settings { chat_style: ChatStyle, twilight_mmo_interface: bool }
impl Settings { /* style */ }
mod console {
    use super::*;
    /* selected */
    /* opacity */

    #[test]
    fn live_messages_mix_in_order_and_fade_with_the_selected_duration() {
        let mut w = World::default();
        w.chat.push_back(line(2, "hello nearby", 1));
        w.preview_received_im(Uuid(2), &line(3, "hi!", 2), false);
        w.preview_received_im(Uuid(9), &line(4, "meeting now", 3), false);
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(5);
        let read = |duration, rows, previews| {
            recent(&w, now, duration, rows, true, previews, |_| 1)
                .into_iter().map(|line| line.text.as_str()).collect::<Vec<_>>()
        };
        assert_eq!(read(20.0, 5, true), ["hello nearby", "Jane > hi!", "Moon Club > meeting now"]);
        assert_eq!(read(20.0, 1, true), ["Moon Club > meeting now"]);
        assert_eq!(read(2.0, 5, true), ["Moon Club > meeting now"]);
        assert_eq!(read(20.0, 5, false), ["hello nearby"]);
        assert!(read(0.0, 5, true).is_empty());
        assert!(read(1.0, 5, true).is_empty());
        assert!(read(20.0, 0, true).is_empty());
        let msg = &w.corner_previews[0];
        assert_eq!(alpha(5.0, msg, now), 1.0);
        assert!((alpha(3.5, msg, now) - 0.5).abs() < 0.001);
        assert_eq!(alpha(2.0, msg, now), 0.0);
        assert_eq!(w.chat.len(), 1);
    }
}
#[test]
fn only_incoming_live_messages_reach_the_corner_and_storage_is_bounded() {
    let mut w = World { agent_id: Uuid(1), ..Default::default() };
    w.mutes.muted = Uuid(3);
    for (from, text, offline) in [(0,"system",false), (1,"own",false), (3,"muted",false),
                                  (2,"offline",true), (2,"",false)] {
        w.preview_received_im(Uuid(2), &line(0,text,from), offline);
    }
    w.status.dnd = true;
    w.preview_received_im(Uuid(2), &line(1,"quiet",2), false);
    assert!(w.corner_previews.is_empty());
    w.status.dnd = false;
    for i in 0..60 {
        w.preview_received_im(Uuid(2), &line(i, &i.to_string(), 2), false);
    }
    assert_eq!(w.corner_previews.len(), 50);
    assert_eq!(w.corner_previews.front().unwrap().text, "Jane > 10");
    assert!(w.chat.is_empty());
}
#[test]
fn twilight_legacy_and_other_saved_choices_are_independent_of_the_viewer_shell() {
    for enabled in [false, true] {
        for style in [ChatStyle::Aurora, ChatStyle::Legacy, ChatStyle::Compact, ChatStyle::Bubbles] {
            let s = Settings { twilight_mmo_interface: enabled, chat_style: style };
            assert_eq!(s.uses_twilight_chat(), enabled && style == ChatStyle::Aurora);
        }
    }
}
