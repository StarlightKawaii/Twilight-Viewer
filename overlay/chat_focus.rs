//! Enter returns keyboard/camera control while the chat window stays visible.
use egui::{Context, Id};
const RETURN: &str = "twilight-chat-return-world";
pub(crate) fn typing(open: bool, requested: bool, keyboard: bool) -> bool {
    open && (requested || keyboard)
}
pub(crate) fn return_after_enter(ctx: &Context, mmo: bool, send_clicked: bool) -> bool {
    if !mmo || send_clicked {
        return false;
    }
    ctx.memory_mut(|m| {
        if let Some(id) = m.focused() {
            m.surrender_focus(id);
        }
    });
    ctx.data_mut(|d| d.insert_temp(Id::unique(RETURN), true));
    true
}
pub(crate) fn take_return(ctx: &Context) -> bool {
    ctx.data_mut(|d| d.remove_temp::<bool>(Id::unique(RETURN)))
        .unwrap_or(false)
}
