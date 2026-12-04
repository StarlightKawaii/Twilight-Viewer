"""Check conversation routing, the sidebar and the keyboard setting offline."""
import os
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from test_hud_compass import function
import test_profile_tab

ROOT = Path(__file__).resolve().parents[1]
SRC = ROOT / "upstream/crates/aurora-viewer/src"


class ChatDialogTests(unittest.TestCase):
    def test_focus_routing_in_real_egui(self):
        text = (SRC / "ui/chat.rs").read_text()
        methods = [function(text, marker) for marker in [
            "pub fn focus_dialogue(", "fn finish_dialogue_enter(",
            "pub fn let_keyboard_go(", "pub fn bar_shown(",
            "fn select_tab(", "pub fn draft_mut(",
        ]]
        with TemporaryDirectory() as directory:
            path = Path(directory) / "methods.rs"
            path.write_text("impl ChatUi {\n" + "\n".join(methods) + "\n}")
            with patch.dict(os.environ, {"TWILIGHT_DIALOG_METHODS": str(path)}):
                test_profile_tab.ProfileTabTests().run_harness("chat_dialog_harness.rs", ["egui", "uuid"])

    def test_both_composers_and_all_layouts_use_the_same_routes(self):
        app = (SRC / "app.rs").read_text()
        chat = (SRC / "ui/chat.rs").read_text()
        composer = (SRC / "ui/chat/compose.rs").read_text()
        popout = (SRC / "ui/chat/popout.rs").read_text()
        workspace = (SRC / "ui/chat/workspace.rs").read_text()
        pane = (SRC / "ui/chat/twilight.rs").read_text()
        self.assertIn("focus_dialogue(", function(app, "fn start_chat(&mut self)"))
        self.assertIn("demo_chat_bar.chat_bar.unwrap_or(crate::settings::ChatBar::ConversationsOnly)", app)
        self.assertIn("chat_enter_closes: false", (SRC / "settings.rs").read_text())
        for text in [chat, composer]:
            self.assertIn("st.finish_dialogue_enter(&resp, send_clicked)", text)
        self.assertIn("take_return(ctx) {\n        *open = false", chat)
        self.assertIn("take_return(ctx) {\n            w.hidden = true", popout)
        self.assertIn("sidebar::show(", workspace)
        self.assertIn("super::twilight::show(", workspace)
        self.assertIn("classic_pane(", pane)
        sidebar = (SRC / "ui/chat/sidebar.rs").read_text()
        self.assertIn("if st.twilight_mmo { sidebar::RAIL }", workspace)
        self.assertIn("if self.twilight_mmo || self.column.rail", chat)
        self.assertIn("Kind::Group | Kind::Conference if st.twilight_mmo => Icon::GroupDisc", sidebar)
        self.assertIn("sidebar::tab_order(world, st)", pane)
        self.assertIn("sidebar::tab_title(world, &id)", pane)
        self.assertIn("if tab.clicked() { st.select_tab(id); }", pane)
        self.assertIn("conversation_lines(ui, p, lines, st, Rows::Classic(style))", chat)
        self.assertIn("bubbles::draw(ui, env, line, look, mark, names)", chat)
        self.assertIn("if line.kind.is_automated()", function(chat, "fn conversation_lines("))
        self.assertIn("object_row::centered", function(chat, "fn conversation_lines("))
        people = function(pane, "pub(super) fn people(")
        self.assertLess(people.index('world.rlva.has("shownames")'), people.index("people::nearby"))
        self.assertLess(people.index('world.rlva.has("shownearby")'), people.index("people::nearby"))
        self.assertLess(people.index("rlva_can_start_im(id)"), people.index("PeopleAction::OpenIm(id)"))


    def test_centered_first_person_prompts_and_both_login_layouts(self):
        alerts = (SRC / "ui/notifications.rs").read_text()
        self.assertIn("first_person_tips(ui, settings);", (SRC / "ui/login.rs").read_text())
        self.assertIn("super::first_person_tips(ui, settings);", (SRC / "ui/login/carousel.rs").read_text())
        methods = [function(alerts, name) for name in ["fn first_person_question(", "pub(crate) fn first_person_prompt("]]
        with TemporaryDirectory() as directory:
            path = Path(directory) / "prompt.rs"
            path.write_text("\n".join(methods))
            with patch.dict(os.environ, {"TWILIGHT_CENTERED_PROMPT": str(path)}):
                test_profile_tab.ProfileTabTests().run_harness("first_person_dialog_harness.rs")
