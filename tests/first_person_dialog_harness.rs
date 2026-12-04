//! Exercise the actual centered UI, question selection and response routing offline.
#![allow(dead_code)]
use egui::{Color32, Vec2};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

#[derive(Clone, Copy)]
enum Data { Dialog, TextBox, Permission, Friend, Message, RegionRestart, Update {}, Complexity {} }
struct Notification { id: u64, data: Data, quiet: bool, transient: bool, read: bool }
impl Notification {
    fn stays_until_answered(&self) -> bool { matches!(self.data, Data::Dialog | Data::TextBox | Data::Permission) }
    fn interactive(&self) -> bool { !matches!(self.data, Data::Message) }
}
mod notification_center {
    use super::*;
    pub fn dnd_shows(n: &Notification) -> bool { matches!(n.data, Data::Dialog | Data::TextBox) }
}
struct Notifications { list: Vec<Notification>, started: bool }
#[derive(Default)]
struct NotifUi { hidden: HashSet<u64>, wanted_images: HashSet<Uuid>, open: bool, first_person_dialog: Option<u64> }
struct Palette;
struct Icons;
struct World;
#[derive(Debug, PartialEq)]
enum Response { Dismiss, Button(u8) }
fn close_script_prompt(_: &egui::Context, _: &Notification, _: bool) -> bool { false }

fn card(ui: &mut egui::Ui, _: &Palette, _: &Icons, _: &World, _: &HashMap<Uuid,egui::TextureHandle>,
    _: &mut HashSet<Uuid>, n: &mut Notification, _: bool, _: bool) -> Option<Response> {
    ui.label(format!("Question {}", n.id));
    ui.button("Answer").clicked().then_some(Response::Button(7))
}

mod rendered {
    use super::*;
    include!(env!("TWILIGHT_CENTERED_PROMPT"));
}

fn note(id:u64, data:Data) -> Notification {
    Notification { id, data, quiet:false, transient:false, read:false }
}

#[test]
fn centers_only_the_oldest_eligible_question_and_preserves_later_in_the_bell() {
    let ctx=egui::Context::default();
    let screen=egui::Rect::from_min_size(egui::Pos2::ZERO,egui::vec2(800.0,600.0));
    let mut list=Notifications { started:true, list:vec![note(1,Data::Message), note(4,Data::Friend), note(3,Data::Dialog), note(2,Data::Permission)] };
    let mut state=NotifUi::default();
    let frame=|list:&mut Notifications,state:&mut NotifUi,enabled,dnd,events| {
        let mut answer=None;
        let output=ctx.run_ui(egui::RawInput { screen_rect:Some(screen),events,..Default::default() }, |ui| {
            answer=rendered::first_person_prompt(ui.ctx(),&Palette,&Icons,&World,list,state,&HashMap::new(),enabled,dnd);
        });
        (output,answer)
    };
    frame(&mut list,&mut state,false,false,vec![]);
    assert_eq!(state.first_person_dialog,None);
    frame(&mut list,&mut state,true,true,vec![]);
    assert_eq!(state.first_person_dialog,Some(3));
    frame(&mut list,&mut state,true,false,vec![]);
    let (output,answer)=frame(&mut list,&mut state,true,false,vec![]);
    assert_eq!(state.first_person_dialog,Some(2));
    assert!(answer.is_none());
    let id=egui::Id::unique(("twilight-first-person-dialog",2u64));
    let bounds=ctx.memory(|m| m.area_rect(id)).unwrap();
    assert!(bounds.center().distance(screen.center()) < 2.0, "{bounds:?}");
    let later=output.shapes.iter().find_map(|c| match &c.shape {
        egui::Shape::Text(t) if t.galley.text().contains("Later") => Some(t.pos+t.galley.size()*0.5),
        _=>None,
    }).expect("Later button is visible");
    for pressed in [true,false] {
        let click=egui::Event::PointerButton { pos:later,button:egui::PointerButton::Primary,pressed,modifiers:Default::default() };
        assert!(frame(&mut list,&mut state,true,false,vec![egui::Event::PointerMoved(later),click]).1.is_none());
    }
    assert!(list.list.iter().find(|n|n.id==2).unwrap().quiet);
    frame(&mut list,&mut state,true,false,vec![]);
    assert_eq!(state.first_person_dialog,Some(3));
    state.open=true;
    frame(&mut list,&mut state,true,false,vec![]);
    assert_eq!(state.first_person_dialog,None);
}
