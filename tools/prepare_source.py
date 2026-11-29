#!/usr/bin/env python3
"""Apply reviewed Twilight changes to the exact upstream revision.

No network, login, secret handling or installed-viewer changes. Every textual
patch checks its anchor before writing; a changed upstream must be reviewed.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]


def digest(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def once(text: str, before: str, after: str, path: str) -> str:
    count = text.count(before)
    if count != 1:
        raise ValueError(f"{path}: expected one patch anchor, found {count}: {before[:70]!r}")
    return text.replace(before, after, 1)


def prepare(source: Path, verify_git: bool = True) -> dict[str, str]:
    source = source.resolve(strict=True)
    lock = json.loads((ROOT / "upstream.lock.json").read_text())
    marker = source / ".twilight-patched.json"
    if marker.exists():
        manifest = json.loads(marker.read_text())
        if manifest["patch_sha256"] != patch_digest():
            raise ValueError("Twilight changes differ from the prepared source. Use a fresh upstream checkout.")
        for path, expected in manifest["files"].items():
            if digest((source / path).read_bytes()) != expected:
                raise ValueError(f"Prepared file changed: {path}. Use a fresh checkout; nothing overwritten.")
        return manifest["files"]
    if verify_git:
        actual = subprocess.check_output(["git", "-C", str(source), "rev-parse", "HEAD"], text=True).strip()
        if actual != lock["commit"]:
            raise ValueError(f"Wrong upstream revision: expected {lock['commit']}, got {actual}")
        subprocess.run(["git", "-C", str(source), "diff", "--exit-code", "--quiet"], check=True)

    changes: dict[str, bytes] = {}

    def read(path: str) -> str:
        return changes.get(path, (source / path).read_bytes()).decode("utf-8-sig")

    def write(path: str, text: str) -> None:
        changes[path] = text.encode("utf-8")

    def edit(path: str, before: str, after: str) -> None:
        write(path, once(read(path), before, after, path))

    app = "crates/aurora-viewer/src/app.rs"
    settings = "crates/aurora-viewer/src/settings.rs"
    keys = "crates/aurora-viewer/src/keybinds.rs"
    edit(app, "mod gaming_mode;", "mod gaming_mode;\nmod twilight;")
    edit(app, "mod twilight;", "mod twilight;\nmod twilight_scripts;")
    edit(app, "    gaming_mode: gaming_mode::GamingMode,", "    gaming_mode: gaming_mode::GamingMode,\n    twilight_input: twilight::TwilightInput,")
    edit(app, "    twilight_input: twilight::TwilightInput,", "    twilight_input: twilight::TwilightInput,\n    twilight_scripts: twilight_scripts::BulkScripts,")
    edit(app, "            gaming_mode: Default::default(),", "            gaming_mode: Default::default(),\n            twilight_input: Default::default(),")
    edit(app, "            twilight_input: Default::default(),", "            twilight_input: Default::default(),\n            twilight_scripts: Default::default(),")
    edit(app, "        self.mouselook_alt_cursor();", "        self.twilight_frame();\n        self.mouselook_alt_cursor();")
    edit(app, "        self.twilight_frame();", "        self.twilight_frame();\n        self.twilight_scripts_frame();")
    edit(app, "                self.show_script_recovery(&ctx, &p);", "                self.show_script_recovery(&ctx, &p);\n                self.show_twilight_scripts(&ctx, &p);")
    edit(app, "        if let NetEvent::InventoryContentSaved { request, item, result } = ev {", "        if let NetEvent::InventoryContentSaved { request, item, result } = ev {\n            if self.twilight_script_saved(request, &result) {\n                return;\n            }")
    edit(app, "            Action::Mouselook => self.toggle_mouselook(),", "            Action::Mouselook => self.toggle_mouselook(),\n            Action::TwilightBuild => self.twilight_toggle_build(),")
    edit(app, "            Action::PhotoWindow => self.photo_window_shortcut(),", "            Action::PhotoWindow => self.twilight_photo(),")
    write("crates/aurora-viewer/src/app/twilight.rs", (ROOT / "overlay/twilight.rs").read_text())
    write("crates/aurora-viewer/src/app/twilight_state.rs", (ROOT / "overlay/twilight_state.rs").read_text())
    write("crates/aurora-viewer/src/app/twilight_scripts.rs", (ROOT / "overlay/twilight_scripts.rs").read_text())
    write("crates/aurora-viewer/src/app/script_files.rs", (ROOT / "overlay/script_files.rs").read_text())
    edit("crates/aurora-viewer/src/imports/mod.rs", "mod file_picker;", "pub(crate) mod file_picker;")
    picker = "crates/aurora-viewer/src/imports/file_picker.rs"
    edit(picker, "pub(super) enum Kind {", "pub(crate) enum Kind {")
    edit(picker, "pub(super) struct Cancellation", "pub(crate) struct Cancellation")
    write("crates/aurora-viewer/src/links.rs", (ROOT / "overlay/links.rs").read_text())

    login = "crates/aurora-viewer/src/ui/login.rs"
    edit(login, "mod chrome;", "mod chrome;\nmod twilight_background;")
    edit(login, "pub fn draw_background(ui: &egui::Ui, p: &Palette) {", "pub fn draw_background(ui: &egui::Ui, p: &Palette) {\n    if twilight_background::paint(ui) {\n        return;\n    }")
    write("crates/aurora-viewer/src/ui/login/twilight_background.rs", (ROOT / "overlay/twilight_background.rs").read_text())

    inventory_view = "crates/aurora-viewer/src/ui/inventory/view.rs"
    edit(inventory_view, "            separate_searches: false,", "            separate_searches: true,")
    if "show_favorites: true" not in read(inventory_view):
        raise ValueError("The Favorites tab must remain visible by default")
    inventory = "crates/aurora-viewer/src/ui/inventory.rs"
    edit(inventory, "pub struct InventoryUi {", "pub struct InventoryUi {\n    pub twilight_bulk_scripts: bool,\n    pub twilight_asset_workspace: bool,")
    edit(inventory, "    floater.show(ctx, p, open, |ui| {\n        if let Some(dual) = dual.as_deref_mut() {", '''    floater.show(ctx, p, open, |ui| {
        ui.horizontal_wrapped(|ui| {
            if super::widgets::action_button(ui, p, "file-import", aurora_i18n::tr!("twilight-script-title"), super::widgets::ActionKind::Flat, Vec2::new(0.0, 28.0)).clicked() {
                st.twilight_bulk_scripts = true;
            }
            if super::widgets::action_button(ui, p, "cube-3d-sphere", aurora_i18n::tr!("twilight-asset-workspace"), super::widgets::ActionKind::Flat, Vec2::new(0.0, 28.0)).clicked() {
                st.twilight_asset_workspace = true;
            }
        });
        if let Some(dual) = dual.as_deref_mut() {''')

    edit(settings, "pub struct Settings {", "pub struct Settings {\n    /// Twilight: enter ordinary mouse-look once after login; local only.\n    pub twilight_first_person: bool,")
    edit(settings, "        Settings {\n            update_mode:", "        Settings {\n            twilight_first_person: true,\n            update_mode:")
    edit(settings, "    pub twilight_first_person: bool,", "    pub twilight_first_person: bool,\n    pub twilight_fae_mist: bool,\n    pub twilight_mist_strength: f32,")
    edit(settings, "            twilight_first_person: true,", "            twilight_first_person: true,\n            twilight_fae_mist: true,\n            twilight_mist_strength: 0.55,")
    edit(settings, "            keybinds: Default::default(),", "            keybinds: crate::keybinds::KeyBindings::twilight(),")
    edit(keys, "    Mouselook,\n    ResetCamera,", "    Mouselook,\n    /// Twilight: toggle the existing building tools and release the pointer.\n    TwilightBuild,\n    ResetCamera,")
    edit(keys, "                    (Action::Mouselook, aurora_i18n::tr!(\"common-mouselook\")),", "                    (Action::Mouselook, aurora_i18n::tr!(\"common-mouselook\")),\n                    (Action::TwilightBuild, aurora_i18n::tr!(\"twilight-build-mode\")),")
    edit(keys, "            (Action::Mouselook, [k(K::KeyM), None]),", "            (Action::Mouselook, [k(K::KeyM), None]),\n            (Action::TwilightBuild, [k(K::KeyB), None]),")
    insertion = '''impl KeyBindings {
    /// A new Twilight profile. The upstream defaults stay available to tests
    /// and migration logic; the ordinary preferences still rebind each key.
    pub fn twilight() -> Self {
        let mut keys = Self::default();
        keys.set(Action::PhotoWindow, 1, k(KeyCode::KeyP));
        keys.set(Action::StopMoving, 0, None);
        keys.set(Action::Up, 0, k(KeyCode::Space));
        keys.set(Action::Up, 1, k(KeyCode::PageUp));
        keys
    }

'''
    # There are two impl blocks; select the one containing the layout table.
    edit(keys, "impl KeyBindings {\n    /// The defaults for a keyboard layout.", insertion + "    /// The defaults for a keyboard layout.")

    camera = "crates/aurora-viewer/src/ui/options/pages/camera.rs"
    edit(camera, '            cx.group(tr!("common-viewpoint"), |cx| {', '''            cx.group(tr!("common-viewpoint"), |cx| {
                cx.toggle(
                    tr!("twilight-first-person"),
                    tr!("twilight-first-person-help"),
                    &field!(twilight_first_person),
                );''')
    edit(camera, '            cx.group(tr!("common-camera-movement"), |cx| {', '''            cx.group(tr!("twilight-mist-title"), |cx| {
                cx.toggle(tr!("twilight-mist-enabled"), tr!("twilight-mist-help"), &field!(twilight_fae_mist));
                cx.slider(tr!("twilight-mist-strength"), tr!("twilight-mist-help"), &field!(twilight_mist_strength), 0.0..=1.0, "");
            });
            cx.group(tr!("common-camera-movement"), |cx| {''')

    # A transient per-face flag routes mist through the normal blended pool.
    # The source material fields are untouched, and face_mode recomputes the
    # real current pass when the effect ends, including concurrent alpha edits.
    scene = "crates/aurora-viewer/src/scene/mod.rs"
    edit(scene, "pub mod rez;", "pub mod rez;\nmod twilight_mist;")
    write("crates/aurora-viewer/src/scene/twilight_mist.rs", (ROOT / "overlay/scene_mist.rs").read_text())
    edit(scene, "pub struct Scene {", "pub struct Scene {\n    twilight_mist_enabled: bool,")
    edit(scene, "        Scene {\n            snow_detail:", "        Scene {\n            twilight_mist_enabled: false,\n            snow_detail:")
    edit(scene, "    pub rez_glow: bool,", "    pub rez_glow: bool,\n    pub rez_mist: bool,")
    for path in sorted((source / "crates/aurora-viewer/src").rglob("*.rs")):
        rel = path.relative_to(source).as_posix()
        text = read(rel)
        changed = re.sub(r"(?m)^(\s*)rez_glow: ([^,\n]+),", r"\1rez_glow: \2,\n\1rez_mist: false,", text)
        if changed != text:
            write(rel, changed)
    edit(scene, "    (pass, pool)\n}", "    if f.rez_mist && pass != Pass::Hidden && !f.water_exclusion() {\n        pass = Pass::Blend;\n    }\n    (pass, pool)\n}")
    rez = "crates/aurora-viewer/src/scene/rez.rs"
    before = "let (pass, pool) = face_mode(f, alpha, channel, object_auto_mask);"
    text = read(scene)
    if text.count(before) != 2:
        raise ValueError("Expected both fresh-face and texture-change classifiers")
    write(scene, text.replace(before, "f.rez_mist = twilight_mist::face_enabled(self.twilight_mist_enabled, &self.textures, renderer, f);\n            " + before))
    edit(scene, "        self.rez_first_texels(renderer, &changed);", "        self.rez_first_texels(renderer, &changed);\n        self.reclassify_slots(renderer, &changed);")
    edit(rez, "    for f in faces {\n        renderer.records.set_rez(f.record, value);", "    for f in faces {\n        let mist = value[1] & 0xff != rez_mode::NONE && value[1] & 0xff != rez_mode::GLINT;\n        changed |= f.rez_mist != mist;\n        f.rez_mist = mist;\n        renderer.records.set_rez(f.record, value);")
    edit(rez, "            if rez_faces(renderer, &mut g.faces, value, glow) {", '''            let mut changed = rez_faces(renderer, &mut g.faces, value, glow);
            for (fi, face) in g.faces.iter_mut().enumerate() {
                face.rez_mist = super::twilight_mist::face_enabled(self.twilight_mist_enabled, &self.textures, renderer, face);
                let (pass, pool) = super::face_mode(face, &self.textures.alpha_by_slot, &self.textures.alpha_channel_by_slot, !g.rigged && !g.hud);
                if face.pass != pass || face.glow_pool != pool {
                    face.pass = pass;
                    face.glow_pool = pool;
                    changed = true;
                    if let Some(mut record) = renderer.records.get(face.record).copied() {
                        record.flags[0] = (record.flags[0] & !(aurora_render::flags::ALPHA_BLEND | aurora_render::flags::ALPHA_MASK)) | face.record_flags();
                        if !g.rigged && !g.hud { record.set_layer_rank(super::stacked_layer_rank(pass, face.te_index)); }
                        renderer.records.set(face.record, record);
                    }
                    renderer.records.set_face(face.record, super::cull_face(face, m, fi == 0));
                    self.pick.changed(m);
                }
            }
            if changed {''')
    edit(rez, "face_fades: Vec<(u32, [u32; 4], Instant)>", "face_fades: Vec<(u32, [u32; 4], Instant, u32)>")
    edit(rez, "self.rez.face_fades.push((f.record, fade, now + FADE + SWEEP_TAIL));", "self.rez.face_fades.push((f.record, fade, now + FADE + SWEEP_TAIL, f.base_slot));")
    edit(rez, "        rez.face_fades.retain(|&(record, value, until)| {", "        let mut faded_slots = Vec::new();\n        rez.face_fades.retain(|&(record, value, until, slot)| {")
    edit(rez, "                renderer.records.set_rez(record, [0; 4]);", "                renderer.records.set_rez(record, [0; 4]);\n                faded_slots.push(slot);")
    edit(rez, "        if !rez.enabled {\n            let roots:", "        self.reclassify_slots(renderer, &faded_slots);\n        if !rez.enabled {\n            let roots:")
    edit(app, "self.scene.rez.enabled = rez_env.unwrap_or(!self.settings.classic_rez_effect && !self.settings.reduce_motion);", "self.scene.rez.enabled = self.settings.twilight_fae_mist && self.settings.twilight_mist_strength.is_finite() && self.settings.twilight_mist_strength > 0.0 && !self.settings.reduce_motion && rez_env.unwrap_or(!self.settings.classic_rez_effect);")
    edit(app, "            self.scene.rez.log = self.demo;", "            self.scene.set_twilight_mist(&mut gfx.renderer, self.scene.rez.enabled);\n            self.scene.rez.log = self.demo;")
    edit(app, "                let mut g = self.palette.aurora_gradient().map(|c| egui::Rgba::from(c).to_array());", '''                let strength = if self.settings.twilight_mist_strength.is_finite() { self.settings.twilight_mist_strength.clamp(0.0, 1.0) } else { 0.55 };
                // Effect content: moonlit lavender, warm motes and silver mist.
                let mut g = [[0.72, 0.61, 0.90, 4.0], [0.95, 0.85, 0.66, 1.0], [0.65, 0.73, 0.86, strength]];''')
    edit(app, "                g[0][3] = style;", "                let _ = style; // Legacy diagnostic style is superseded by Twilight mist.\n                g[0][3] = 4.0;")
    shader = "crates/aurora-render/src/shaders/object.wgsl"
    edit(shader, "fn rez_apply(rec: DrawRecord, in: VsOut, n: vec3<f32>, col: vec3<f32>) -> vec3<f32> {", "fn rez_apply(rec: DrawRecord, in: VsOut, n: vec3<f32>, col: vec3<f32>) -> vec3<f32> {\n    if (u32(frame.rez_gradient[0].w) == 4u && frame.rez_gradient[1].w >= 0.5) {\n        return twilight_mist_color(rec, in, col);\n    }")
    edit(shader, "fn rez_alpha(rec: DrawRecord, in: VsOut) -> f32 {", "fn rez_alpha(rec: DrawRecord, in: VsOut) -> f32 {\n    if (u32(frame.rez_gradient[0].w) == 4u && frame.rez_gradient[1].w >= 0.5) {\n        return twilight_mist_alpha(rec, in);\n    }")
    edit(shader, "fn rez_glow(rec: DrawRecord, in: VsOut) -> f32 {", "fn rez_glow(rec: DrawRecord, in: VsOut) -> f32 {\n    if (u32(frame.rez_gradient[0].w) == 4u) {\n        if (frame.rez_gradient[1].w < 0.5 || (rec.rez.y & 0xffu) == 0u) { return 0.0; }\n        let mist = twilight_mist(in.world_pos, f32(frame.anim_clock.x) * 0.001);\n        return mist.y * frame.rez_gradient[2].w * (1.0 - twilight_reveal(rec, in)) * 0.12;\n    }")
    write(shader, read(shader) + "\n" + (ROOT / "overlay/fae_mist.wgsl").read_text())

    updater = "crates/aurora-viewer/src/updater.rs"
    text = read(updater)
    start = text.index("pub fn checks_enabled() -> bool {")
    end = text.index("\n}\n", start) + 2
    text = text[:start] + '''pub fn checks_enabled() -> bool {
    // Twilight has no release feed or signing identity yet. It must never
    // offer, require or install an Aurora binary as its own update.
    false
}''' + text[end:]
    write(updater, text)

    # These creator grants name the upstream viewer. Retain notices, but do
    # not compile their tables into Twilight pending permission for this fork.
    packs = "crates/aurora-viewer/src/snapshot/lut_packs.rs"
    text = read(packs)
    text, n = re.subn(r"const FILES: &\[\(&str, &str, &\[u8\]\)\] = &\[.*?\n\];", "const FILES: &[(&str, &str, &[u8])] = &[];", text, count=1, flags=re.S)
    if n != 1:
        raise ValueError("Could not identify creator LUT registrations")
    start = text.index("    #[test]\n    fn every_table_of_every_pack_reads()")
    end = text.index("\n    /// A pack of one table", start)
    text = text[:start] + '''    #[test]
    fn twilight_has_no_creator_packs_without_a_fork_license() {
        assert!(FILES.is_empty());
        assert!(packs().is_empty());
        assert!(find("juicybomb/Muse - Velvet").is_none());
    }
''' + text[end:]
    write(packs, text)

    # Runtime product strings, not copyright comments, crate identifiers,
    # asset wire formats, protocol tags or the upstream NOTICE documents.
    for folder, suffix in [(source / "crates", ".rs"), (source / "blender", ".py")]:
        if not folder.exists():
            continue
        for path in sorted(folder.rglob("*" + suffix)):
            rel = path.relative_to(source).as_posix()
            old = read(rel)
            lines = []
            for line in old.splitlines(keepends=True):
                if not line.lstrip().startswith(("//", "#", "*")):
                    line = line.replace("Aurora Viewer", "Twilight Viewer")
                    line = line.replace("AuroraViewer", "TwilightViewer")
                    line = line.replace('"org", "Aurora", "TwilightViewer"', '"org", "Twilight", "TwilightViewer"')
                    line = line.replace("org.Aurora.TwilightViewer", "org.Twilight.TwilightViewer")
                lines.append(line)
            new = "".join(lines)
            if new != old:
                write(rel, new)
    # User-Agent is its own spelling, unlike the visible name.
    version = "crates/aurora-version/src/lib.rs"
    if "TwilightViewer/" not in read(version):
        raise ValueError("User-Agent was not isolated")
    if 'pub const CHANNEL: &str = "Twilight Viewer";' not in read("crates/aurora-net/src/login.rs"):
        raise ValueError("Login viewer channel was not isolated")
    if '"org", "Twilight", "TwilightViewer"' not in read(settings):
        raise ValueError("Twilight settings directory was not isolated")

    locales = json.loads((ROOT / "overlay/locales.json").read_text())
    for path in sorted((source / "crates/aurora-i18n/locales").glob("*.ftl")):
        rel = path.relative_to(source).as_posix()
        original = read(rel)
        # The upstream team badge is attribution, not this fork's identity.
        text = "".join(line if line.startswith("nameplate-aurora-staff-tooltip =") else line.replace("Aurora Viewer", "Twilight Viewer") for line in original.splitlines(keepends=True))
        text = text.replace("aurora-viewer.org", "github.com/annawolf8a/Twilight-Viewer")
        if path.stem == "en":
            text = once(text, "import-local = Local previews", "import-local = Asset Workspace", rel)
        additions = locales.get(path.stem, {})
        if additions:
            text += "\n# Twilight additions\n" + "\n".join(f"{key} = {value}" for key, value in additions.items()) + "\n"
        write(rel, text)
    for lang in locales:
        if not (source / f"crates/aurora-i18n/locales/{lang}.ftl").exists():
            raise ValueError(f"Missing locale {lang}")

    # Preserve original attributions and explicitly identify the modifications.
    notice = "NOTICE.md"
    write(notice, read(notice) + "\n\n## Twilight Viewer modifications — 2026-11-29\n\n"
          "This is a modified build derived from Aurora Viewer v0.9.13. "
          "Twilight adds local first-person/building controls, inventory workspaces, fae mist, separate product "
          "identity and Mac packaging. Original notices above are preserved. "
          "Twilight modifications are GPL-3.0-or-later. No endorsement by the "
          "Aurora team, other viewer projects or Linden Lab is implied.\n")
    for path, data in changes.items():
        dest = source / path
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_bytes(data)
    # Generate a separate product mark; do not ship the upstream wolf as ours.
    sys.path.insert(0, str(ROOT / "tools"))
    from brand_icon import write_brand
    for path in write_brand(source):
        changes[path.relative_to(source).as_posix()] = path.read_bytes()
    artwork = source / "assets/branding/twilight-login.png"
    artwork.write_bytes((ROOT / "assets/twilight-login.png").read_bytes())
    changes[artwork.relative_to(source).as_posix()] = artwork.read_bytes()
    result = {path: digest(data) for path, data in changes.items()}
    marker.write_text(json.dumps({"upstream": lock["commit"], "patch_sha256": patch_digest(), "files": result}, indent=2) + "\n")
    return result


def patch_digest() -> str:
    paths = [ROOT / "upstream.lock.json", *sorted((ROOT / "overlay").rglob("*")), *sorted((ROOT / "assets").rglob("*")), Path(__file__), ROOT / "tools/brand_icon.py"]
    return digest(b"".join(p.relative_to(ROOT).as_posix().encode() + b"\0" + p.read_bytes() for p in paths if p.is_file()))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    args = parser.parse_args()
    try:
        result = prepare(args.source)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Source preparation stopped: {error}", file=sys.stderr)
        return 1
    print(f"Prepared {len(result)} files for Twilight Viewer.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
