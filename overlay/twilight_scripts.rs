//! Batch-create local LSL files as inventory scripts using the existing
//! CreateScriptItem path (LLScriptRecoverQueue's normal asset creation).
//! One request at a time, with explicit human start and no automatic retry.
use super::*;
use crate::imports::file_picker::{Cancellation, Kind as PickerKind};
use crate::theme::Palette;
use std::path::PathBuf;
use uuid::Uuid;

#[path = "script_files.rs"]
mod files;

#[derive(Default)]
enum Status {
    #[default]
    Waiting,
    Uploading,
    Done,
    Failed(String),
    Cancelled,
    Unknown,
}

struct Row { path: PathBuf, status: Status }
struct Upload { request: Uuid, row: usize, since: Instant }

#[derive(Default)]
pub(super) struct BulkScripts {
    open: bool,
    rows: Vec<Row>,
    scan: Option<crossbeam_channel::Receiver<files::Scan>>,
    picker: Option<Cancellation>,
    read: Option<(usize, crossbeam_channel::Receiver<Result<(String, String), String>>)>,
    upload: Option<Upload>,
    retired: HashSet<Uuid>,
    folder: Option<Uuid>,
    owner: Uuid,
    running: bool,
    next: Option<Instant>,
    message: String,
}

impl BulkScripts {
    fn stop(&mut self) {
        self.running = false;
        if let Some(picker) = self.picker.take() { picker.cancel(); }
        self.scan = None;
        self.read = None;
        for row in &mut self.rows {
            if matches!(row.status, Status::Waiting) { row.status = Status::Cancelled; }
        }
    }

    fn choose(&mut self, folder: bool, ctx: &egui::Context) {
        if self.upload.is_some() { return; }
        self.stop();
        let cancel = Cancellation::default();
        self.picker = Some(cancel.clone());
        let (tx, rx) = crossbeam_channel::bounded(1);
        self.scan = Some(rx);
        let wake = ctx.clone();
        let work = std::thread::Builder::new().name("twilight-script-picker".into()).spawn(move || {
            let paths = cancel.select(
                if folder { PickerKind::Folder } else { PickerKind::Files },
                aurora_i18n::tr!("twilight-script-title"), "LSL", &["lsl"],
            );
            let result = files::scan(paths, || cancel.cancelled());
            let _ = tx.send(result);
            wake.request_repaint();
        });
        if let Err(error) = work {
            self.scan = None;
            self.message = error.to_string();
        }
    }
}

impl App {
    pub(super) fn twilight_scripts_demo_open(&self) -> bool { self.twilight_scripts.open }

    // UI-only fixture. This path is called solely by the offline demo and
    // never starts a queue, opens a picker or sends a network command.
    pub(super) fn twilight_scripts_demo(&mut self) {
        if !self.demo { return; }
        self.twilight_scripts.open = true;
        self.twilight_scripts.rows = vec![
            Row { path: PathBuf::from("Fae lantern.lsl"), status: Status::Done },
            Row { path: PathBuf::from("Moon gate.lsl"), status: Status::Waiting },
            Row { path: PathBuf::from("Misty garden.lsl"), status: Status::Cancelled },
        ];
    }

    pub(super) fn twilight_scripts_frame(&mut self) {
        if !self.in_world() {
            self.twilight_scripts.stop();
            self.twilight_scripts.open = false;
            if let Some(upload) = self.twilight_scripts.upload.take() {
                self.twilight_scripts.retired.insert(upload.request);
                if let Some(row) = self.twilight_scripts.rows.get_mut(upload.row) { row.status = Status::Unknown; }
            }
            return;
        }
        if std::mem::take(&mut self.inventory_ui.twilight_bulk_scripts) {
            self.twilight_scripts.open = true;
        }
        if std::mem::take(&mut self.inventory_ui.twilight_asset_workspace) {
            self.imports.open(crate::imports::Choice::Local);
            self.imports.open_window(&self.egui_ctx);
        }
        if self.twilight_scripts.folder.is_none() {
            self.twilight_scripts.folder = crate::world::inventory::actions::system(&self.world.inventory, 10);
        }
        if let Some(scan) = self.twilight_scripts.scan.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.twilight_scripts.scan = None;
            self.twilight_scripts.picker = None;
            self.twilight_scripts.rows = scan.paths.into_iter().map(|path| Row { path, status: Status::Waiting }).collect();
            self.twilight_scripts.message = scan.errors.join("\n");
        }
        if self.twilight_scripts.upload.as_ref().is_some_and(|u| u.since.elapsed() > Duration::from_secs(120)) {
            if let Some(upload) = self.twilight_scripts.upload.take() {
                self.twilight_scripts.retired.insert(upload.request);
                self.twilight_scripts.rows[upload.row].status = Status::Unknown;
            }
            self.twilight_scripts.stop();
            self.twilight_scripts.message = aurora_i18n::tr!("twilight-script-timeout").into();
        }
        let loaded = self.twilight_scripts.read.as_ref().and_then(|(row, rx)| rx.try_recv().ok().map(|result| (*row, result)));
        if let Some((row, result)) = loaded {
            self.twilight_scripts.read = None;
            if self.twilight_scripts.running {
                let allowed = self.twilight_scripts.folder.filter(|folder| crate::world::inventory::actions::destination(&self.world.inventory, *folder));
                match (allowed, result) {
                    (Some(parent), Ok((name, source))) => {
                        let request = Uuid::new_v4();
                        self.twilight_scripts.rows[row].status = Status::Uploading;
                        self.twilight_scripts.upload = Some(Upload { request, row, since: Instant::now() });
                        self.send(NetCommand::CreateScriptItem { request, parent, name, description: String::new(), source });
                    }
                    (_, Err(error)) => self.twilight_scripts.rows[row].status = Status::Failed(error),
                    _ => {
                        self.twilight_scripts.stop();
                        self.twilight_scripts.message = aurora_i18n::tr!("twilight-script-folder-denied").into();
                    }
                }
            }
        }
        if !self.twilight_scripts.running || self.twilight_scripts.upload.is_some() || self.twilight_scripts.read.is_some()
            || self.twilight_scripts.next.is_some_and(|at| Instant::now() < at) { return; }
        let Some(index) = self.twilight_scripts.rows.iter().position(|r| matches!(r.status, Status::Waiting)) else {
            self.twilight_scripts.running = false;
            return;
        };
        let path = self.twilight_scripts.rows[index].path.clone();
        let (tx, rx) = crossbeam_channel::bounded(1);
        let wake = self.egui_ctx.clone();
        match std::thread::Builder::new().name("twilight-script-read".into()).spawn(move || {
            let _ = tx.send(files::read_source(&path));
            wake.request_repaint();
        }) {
            Ok(_) => self.twilight_scripts.read = Some((index, rx)),
            Err(error) => self.twilight_scripts.rows[index].status = Status::Failed(error.to_string()),
        }
    }

    pub(super) fn twilight_script_saved(&mut self, request: Uuid, result: &Result<aurora_net::inventory::InvItem, String>) -> bool {
        if self.twilight_scripts.retired.remove(&request) { return true; }
        if !self.twilight_scripts.upload.as_ref().is_some_and(|u| u.request == request) { return false; }
        let Some(upload) = self.twilight_scripts.upload.take() else { return false };
        if self.world.agent_id != self.twilight_scripts.owner {
            self.twilight_scripts.rows[upload.row].status = Status::Unknown;
            return true;
        }
        match result {
            Ok(item) => {
                self.world.inventory.add_items(vec![item.clone()]);
                self.twilight_scripts.rows[upload.row].status = Status::Done;
            }
            Err(error) => self.twilight_scripts.rows[upload.row].status = Status::Failed(error.clone()),
        }
        self.twilight_scripts.next = Some(Instant::now() + Duration::from_secs(1));
        true
    }

    pub(super) fn show_twilight_scripts(&mut self, ctx: &egui::Context, p: &Palette) {
        if !self.twilight_scripts.open { return; }
        let mut open = true;
        let (mut pick_files, mut pick_folder, mut start, mut cancel, mut destination, mut retry) = (false, false, false, false, false, false);
        let state = &self.twilight_scripts;
        let busy = state.running || state.upload.is_some() || state.scan.is_some();
        ui::widgets::Floater::new("twilight_bulk_scripts", aurora_i18n::tr!("twilight-script-title"),
            egui::pos2(200.0, 150.0), egui::vec2(660.0, 480.0)).show(ctx, p, &mut open, |ui| {
            ui.label(aurora_i18n::tr!("twilight-script-intro"));
            let folder = state.folder.and_then(|id| self.world.inventory.folders.get(&id)).map(|f| f.info.name.clone()).unwrap_or_default();
            ui.label(format!("{}: {folder}", aurora_i18n::tr!("twilight-script-destination")));
            ui.add_enabled_ui(!busy, |ui| {
                ui.horizontal_wrapped(|ui| {
                    let button = |ui: &mut egui::Ui, icon, text| ui::widgets::action_button(ui, p, icon, text, ui::widgets::ActionKind::Flat, egui::vec2(0.0, 28.0)).clicked();
                    pick_files = button(ui, "file-import", aurora_i18n::tr!("twilight-script-files"));
                    pick_folder = button(ui, "folder-open-filled", aurora_i18n::tr!("twilight-script-folder"));
                    destination = button(ui, "folder-filled", aurora_i18n::tr!("twilight-script-use-folder"));
                });
            });
            let done = state.rows.iter().filter(|r| matches!(r.status, Status::Done)).count();
            ui.label(format!("{done} / {}", state.rows.len()));
            egui::ScrollArea::vertical().max_height(260.0).show_rows(ui, 23.0, state.rows.len(), |ui, range| {
                for index in range {
                    let row = &state.rows[index];
                    let status = match &row.status {
                        Status::Waiting => aurora_i18n::tr!("twilight-script-waiting").to_owned(),
                        Status::Uploading => aurora_i18n::tr!("twilight-script-uploading").to_owned(),
                        Status::Done => aurora_i18n::tr!("twilight-script-done").to_owned(),
                        Status::Cancelled => aurora_i18n::tr!("twilight-script-cancelled").to_owned(),
                        Status::Unknown => aurora_i18n::tr!("twilight-script-unknown").to_owned(),
                        Status::Failed(error) => error.clone(),
                    };
                    ui.horizontal(|ui| {
                        ui.label(row.path.file_name().unwrap_or_default().to_string_lossy()).on_hover_text(row.path.display().to_string());
                        ui.label(status);
                    });
                }
            });
            if !state.message.is_empty() { ui.label(&state.message); }
            ui.horizontal_wrapped(|ui| {
                ui.add_enabled_ui(!busy && !state.rows.is_empty(), |ui| {
                    start = ui::widgets::primary_button_sized(ui, p, aurora_i18n::tr!("twilight-script-start"), egui::vec2(140.0, 28.0)).clicked();
                    retry = ui::widgets::action_button(ui, p, "refresh", aurora_i18n::tr!("twilight-script-retry"), ui::widgets::ActionKind::Flat, egui::vec2(0.0, 28.0)).clicked();
                });
                cancel = ui::widgets::action_button(ui, p, "x", aurora_i18n::tr!("common-cancel"), ui::widgets::ActionKind::Flat, egui::vec2(0.0, 28.0)).clicked();
            });
        });
        self.twilight_scripts.open = open;
        if !open || cancel { self.twilight_scripts.stop(); }
        if destination {
            let folder = self.inventory_ui.selected.filter(|id| crate::world::inventory::actions::destination(&self.world.inventory, *id));
            if let Some(folder) = folder { self.twilight_scripts.folder = Some(folder); }
            else { self.twilight_scripts.message = aurora_i18n::tr!("twilight-script-folder-denied").into(); }
        }
        if retry && !busy {
            for row in &mut self.twilight_scripts.rows {
                if matches!(row.status, Status::Failed(_) | Status::Cancelled) { row.status = Status::Waiting; }
            }
        }
        if start && !busy {
            let allowed = self.twilight_scripts.folder.is_some_and(|id| crate::world::inventory::actions::destination(&self.world.inventory, id));
            if allowed {
                self.twilight_scripts.owner = self.world.agent_id;
                self.twilight_scripts.running = true;
            } else { self.twilight_scripts.message = aurora_i18n::tr!("twilight-script-folder-denied").into(); }
        }
        if pick_files || pick_folder { self.twilight_scripts.choose(pick_folder, ctx); }
    }
}
