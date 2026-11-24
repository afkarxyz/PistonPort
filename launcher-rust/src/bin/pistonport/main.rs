#![cfg_attr(windows, windows_subsystem = "windows")]

mod profile;
mod trophies;
#[allow(dead_code)]
mod trophy_data;
mod view;

use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use astryx_gpui::{OverlayHost, TextFieldState, Theme, Toast, Tone};
use gpui::{prelude::*, *};
use profile::{
    BackdropInfo, HardwareInfo, Paths, Preset, Settings, Slot, SourceInspection, UpdateInfo,
};
use rfd::FileDialog;
use trophies::{Trophy, TrophyPage};
use trophy_data::read_unlocked_trophies;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Page {
    Welcome,
    Garage,
    Saves,
    Settings,
    Controls,
    Trophies,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SettingsTab {
    Graphics,
    Upscaling,
    Gameplay,
    System,
}

#[derive(Clone, Copy)]
pub(crate) enum Picker {
    Package,
    Folder,
    Save,
}

#[derive(Clone, Copy)]
enum GamepadAction {
    PrevTab,
    NextTab,
    Confirm,
    Back,
}

#[derive(Clone)]
pub(crate) struct GameSource {
    pub(crate) identity: String,
}

fn load_game_source(paths: &Paths, source: &str) -> Result<GameSource, String> {
    let SourceInspection { identity, .. } = paths.inspect(source)?;
    Ok(GameSource { identity })
}

pub(crate) struct Launcher {
    pub(crate) paths: Paths,
    pub(crate) overlays: Entity<OverlayHost>,
    pub(crate) source_field: Entity<TextFieldState>,
    suppress_source_dirty: bool,
    pub(crate) focus: FocusHandle,
    pub(crate) page: Page,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) settings: Settings,
    pub(crate) hardware: HardwareInfo,
    pub(crate) update_info: Option<Result<UpdateInfo, String>>,
    pub(crate) checking_update: bool,
    pub(crate) installing_update: bool,
    playing_flag: Arc<AtomicBool>,
    pub(crate) saved_source: String,
    pub(crate) game_identity: Option<(String, String)>,
    pub(crate) assets: view::Artwork,
    backdrops: Vec<BackdropInfo>,
    backdrop_index: usize,
    pub(crate) backdrop_seq: u64,
    backdrop_timer_gen: u64,
    backdrop_loading: bool,
    pub(crate) pad: [Pad; 15],
    pub(crate) slots: Vec<Slot>,
    pub(crate) selected: Slot,
    pub(crate) trophies: TrophyPage,
    pub(crate) busy: bool,
    pub(crate) playing: bool,
    pub(crate) stopping: bool,
    pub(crate) status: String,
    pub(crate) error: bool,
    window: AnyWindowHandle,
}

impl Launcher {
    fn new(paths: Paths, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let migration_error = paths.migrate_retired_save_selection().err();
        let (slots, selected) = profile::slots(&paths.profile);
        let source = profile::read(&paths.profile.join("game-folder.txt"));
        let has_source = !source.is_empty();
        let overlays = cx.new(|cx| OverlayHost::new(cx));
        let initial_source = source.clone();
        let source_field = cx.new(|cx| {
            let mut field = TextFieldState::new(cx);
            field.set_value(&initial_source, cx);
            field
        });
        cx.observe(&source_field, |this, _, cx| {
            if !this.suppress_source_dirty {
                this.dirty(cx);
            }
        })
        .detach();

        let focus = cx.focus_handle();
        focus.focus(window);

        let mut app = Self {
            settings: Settings::load(&paths.profile),
            hardware: HardwareInfo::default(),
            update_info: None,
            checking_update: true,
            installing_update: false,
            playing_flag: Arc::new(AtomicBool::new(false)),
            pad: load_bindings(&paths.profile.join("controller.map")),
            page: Page::Welcome,
            settings_tab: SettingsTab::Graphics,
            overlays,
            source_field,
            suppress_source_dirty: false,
            focus,
            saved_source: source.clone(),
            game_identity: None,
            assets: view::Artwork::load(),
            backdrops: Vec::new(),
            backdrop_index: 0,
            backdrop_seq: 0,
            backdrop_timer_gen: 0,
            backdrop_loading: false,
            paths,
            slots,
            selected,
            trophies: TrophyPage::default(),
            busy: has_source,
            playing: false,
            stopping: false,
            status: if has_source {
                "Loading Cars 3: Driven to Win…".into()
            } else {
                "Ready to Play".into()
            },
            error: false,
            window: window.window_handle(),
        };

        if let Ok(raw) = std::env::var("PISTONPORT_SMOKE_TOAST")
            && !raw.is_empty()
        {
            let (title, detail) = match raw.split_once('|') {
                Some((t, d)) => (t.to_owned(), Some(d.to_owned())),
                None => (raw, None),
            };
            app.push_toast(title, detail, Tone::Negative, true, cx);
        } else if let Some(detail) = migration_error {
            app.push_toast(
                "Save Migration Notice",
                Some(detail),
                Tone::Negative,
                false,
                cx,
            );
        }

        let hw_paths = app.paths.clone();
        app.spawn_work(
            cx,
            move || hw_paths.list_hardware(),
            |this, info, _| {
                this.hardware = info;
            },
        );

        let update_paths = app.paths.clone();
        app.spawn_work(
            cx,
            move || update_paths.check_update(env!("CARGO_PKG_VERSION")),
            |this, result, cx| this.on_update_checked(result, false, cx),
        );

        #[cfg(windows)]
        start_gamepad_poller(app.playing_flag.clone(), cx);

        if has_source {
            app.inspect(source, false, cx);
        }

        app
    }

    pub(crate) fn source_text(&self, cx: &App) -> String {
        self.source_field.read(cx).value().to_owned()
    }

    fn set_source_text(&mut self, value: &str, cx: &mut Context<Self>) {
        self.suppress_source_dirty = true;
        self.source_field.update(cx, |f, cx| f.set_value(value, cx));
        self.suppress_source_dirty = false;
    }

    fn spawn_work<T: Send + 'static>(
        &self,
        cx: &mut Context<Self>,
        work: impl FnOnce() -> T + Send + 'static,
        on_done: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        cx.spawn(async move |this, cx| {
            let result = cx.background_executor().spawn(async move { work() }).await;
            let _ = this.update(cx, |app, cx| {
                on_done(app, result, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn report(&mut self, message: impl Into<String>, error: bool, cx: &mut Context<Self>) {
        let text = message.into();
        if error {
            self.push_toast("Operation Failed", Some(text), Tone::Negative, false, cx);
            if self.status.is_empty() || self.busy {
                self.status = "Ready to Play".into();
            }
            self.error = false;
        } else {
            self.status = text;
            self.error = false;
        }
    }

    pub(crate) fn push_toast(
        &mut self,
        title: impl Into<SharedString>,
        detail: Option<String>,
        tone: Tone,
        crash_action: bool,
        cx: &mut Context<Self>,
    ) {
        let mut toast = Toast::new(title, tone);
        if let Some(detail) = detail {
            toast = toast.detail(detail);
        }
        let secs = if crash_action {
            10
        } else if matches!(tone, Tone::Negative) {
            6
        } else {
            4
        };
        toast = toast.timeout(Some(Duration::from_secs(secs)));
        if crash_action {
            let weak = cx.entity().downgrade();
            toast = toast.action("Copy Crash Report", move |_w, cx| {
                let _ = weak.update(cx, |app, cx| app.copy_crash_report(cx));
            });
        }
        self.overlays.update(cx, |host, cx| host.push(toast, cx));
    }

    pub(crate) fn dirty(&mut self, cx: &mut Context<Self>) {
        self.report("Unsaved Changes", false, cx);
        cx.notify();
    }

    pub(crate) fn set_page(&mut self, page: Page, cx: &mut Context<Self>) {
        if self.page == Page::Welcome {
            return;
        }
        self.page = page;
        if page == Page::Trophies {
            self.open_trophies(cx);
        }
        cx.notify();
    }

    pub(crate) fn set_settings_tab(&mut self, tab: SettingsTab, cx: &mut Context<Self>) {
        self.settings_tab = tab;
        cx.notify();
    }

    fn refresh_trophy_progress(&mut self) {
        self.trophies.unlocked.clear();
        if !self.slots.contains(&self.selected) {
            return;
        }
        let root = if self.selected.id == "default" {
            self.paths.profile.clone()
        } else {
            self.paths
                .profile
                .join("save-slots")
                .join(&self.selected.id)
        };
        self.trophies.unlocked = read_unlocked_trophies(&root.join("trophies.dat"));
    }

    fn open_trophies(&mut self, cx: &mut Context<Self>) {
        self.refresh_trophy_progress();
        let source = self.source_text(cx).trim().to_owned();
        if source == self.trophies.source && !matches!(self.trophies.catalog, Some(Err(_))) {
            return;
        }
        self.trophies.source = source.clone();
        self.trophies.catalog = None;
        if source.is_empty() {
            return;
        }
        let paths = self.paths.clone();
        let src = source.clone();
        self.spawn_work(
            cx,
            move || {
                paths
                    .inspect_trophies(&src)
                    .and_then(|bytes| trophies::parse_catalog(&bytes))
            },
            move |this, catalog: Result<Vec<Trophy>, String>, _| {
                if source == this.trophies.source {
                    this.trophies.catalog = Some(catalog);
                }
            },
        );
    }

    fn set_source_info(
        &mut self,
        source: &str,
        inspection: Option<GameSource>,
        cx: &mut Context<Self>,
    ) {
        if let Some(inspection) = inspection {
            self.game_identity = Some((source.to_owned(), inspection.identity));
        } else {
            self.game_identity = None;
        }
        self.backdrop_index = 0;
        self.backdrop_loading = false;
        self.assets.cover = None;
        if self.game_identity.is_some() {
            let paths = self.paths.clone();
            let src = source.to_owned();
            let src_done = src.clone();
            self.spawn_work(
                cx,
                move || paths.list_backdrops(&src),
                move |this, list, cx| this.on_backdrops_ready(&src_done, list, cx),
            );
            self.open_trophies(cx);
        } else {
            self.backdrops.clear();
        }
    }

    fn random_backdrop_index(&self, exclude: usize) -> usize {
        let count = self.backdrops.len();
        if count <= 1 {
            return count;
        }
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos() as usize ^ (d.as_secs() as usize).wrapping_mul(2654435761))
            .unwrap_or(1);
        let mut pick = (nanos % count) + 1;
        if pick == exclude {
            pick = (pick % count) + 1;
        }
        pick
    }

    fn schedule_backdrop_timer(&mut self, cx: &mut Context<Self>) {
        self.backdrop_timer_gen += 1;
        let token = self.backdrop_timer_gen;
        let secs: u64 = std::env::var("PISTONPORT_BACKDROP_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .filter(|&s| s >= 1)
            .unwrap_or(2);
        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_secs(secs))
                .await;
            let _ = this.update(cx, |app, cx| {
                app.on_auto_cycle_backdrop(token, cx);
                cx.notify();
            });
        })
        .detach();
    }

    fn on_backdrops_ready(
        &mut self,
        source: &str,
        list: Vec<BackdropInfo>,
        cx: &mut Context<Self>,
    ) {
        if source == self.saved_source {
            self.backdrops = list;
            if !self.backdrops.is_empty() {
                let start = std::env::var("PISTONPORT_SMOKE_BACKDROP")
                    .ok()
                    .filter(|v| !v.is_empty())
                    .and_then(|wanted| self.backdrops.iter().position(|b| b.id == wanted))
                    .map(|pos| pos + 1)
                    .unwrap_or_else(|| self.random_backdrop_index(0));
                self.apply_backdrop_index(start, cx);
            }
        }
    }

    fn on_auto_cycle_backdrop(&mut self, token: u64, cx: &mut Context<Self>) {
        if token != self.backdrop_timer_gen || self.backdrops.is_empty() {
            return;
        }
        if self.page == Page::Garage && !self.playing && !self.busy && !self.backdrop_loading {
            let next = (self.backdrop_index % self.backdrops.len()) + 1;
            self.apply_backdrop_index(next, cx);
        } else {
            self.schedule_backdrop_timer(cx);
        }
    }

    fn apply_backdrop_index(&mut self, index: usize, cx: &mut Context<Self>) {
        let count = self.backdrops.len();
        if count == 0 {
            return;
        }
        let idx = ((index.saturating_sub(1)) % count) + 1;
        self.backdrop_index = idx;
        let Some(entry) = self.backdrops.get(idx - 1).cloned() else {
            return;
        };
        let source = self.saved_source.clone();
        if source.is_empty() {
            return;
        }
        self.backdrop_loading = true;
        let paths = self.paths.clone();
        let id = entry.id.clone();
        self.spawn_work(
            cx,
            move || {
                paths
                    .load_backdrop(&source, &entry)
                    .map(|bytes| Arc::new(Image::from_bytes(ImageFormat::Jpeg, bytes)))
            },
            move |this, result, cx| {
                let matches_current = this.backdrop_index > 0
                    && this
                        .backdrops
                        .get(this.backdrop_index - 1)
                        .is_some_and(|b| b.id == id);
                if matches_current {
                    this.backdrop_loading = false;
                    match result {
                        Ok(image) => {
                            this.backdrop_seq += 1;
                            this.assets.cover = Some(image);
                        }
                        Err(error) => {
                            this.push_toast("Backdrop Error", Some(error), Tone::Negative, false, cx);
                        }
                    }
                    this.schedule_backdrop_timer(cx);
                }
            },
        );
    }

    fn inspect(&mut self, path: String, picked: bool, cx: &mut Context<Self>) {
        let paths = self.paths.clone();
        let first_selection = picked && self.page == Page::Welcome;
        let path_work = path.clone();
        self.spawn_work(
            cx,
            move || {
                load_game_source(&paths, &path_work).and_then(|inspection| {
                    if first_selection {
                        profile::write(&paths.profile.join("game-folder.txt"), &path_work)
                            .map_err(|error| format!("Could not save the game source: {error}"))?;
                    }
                    Ok(inspection)
                })
            },
            move |this, result, cx| this.on_inspected(path, result, picked, cx),
        );
    }

    fn on_inspected(
        &mut self,
        path: String,
        result: Result<GameSource, String>,
        picked: bool,
        cx: &mut Context<Self>,
    ) {
        if self.page == Page::Welcome {
            self.busy = false;
            match result {
                Ok(inspection) => {
                    self.set_source_text(&path, cx);
                    self.saved_source = path.clone();
                    self.set_source_info(&path, Some(inspection), cx);
                    self.page = Page::Garage;
                    if let Ok(start) = std::env::var("PISTONPORT_START_PAGE") {
                        match start.as_str() {
                            "settings" | "settings:graphics" => {
                                self.page = Page::Settings;
                                self.settings_tab = SettingsTab::Graphics;
                            }
                            "settings:upscaling" => {
                                self.page = Page::Settings;
                                self.settings_tab = SettingsTab::Upscaling;
                            }
                            "settings:gameplay" => {
                                self.page = Page::Settings;
                                self.settings_tab = SettingsTab::Gameplay;
                            }
                            "settings:system" => {
                                self.page = Page::Settings;
                                self.settings_tab = SettingsTab::System;
                            }
                            "saves" => self.page = Page::Saves,
                            "controls" => self.page = Page::Controls,
                            "trophies" => {
                                self.page = Page::Trophies;
                                self.open_trophies(cx);
                            }
                            _ => {}
                        }
                    }
                    self.report("Ready to Play", false, cx);
                    if let Ok(test_toast) = std::env::var("PISTONPORT_TEST_TOAST")
                        && !test_toast.is_empty()
                    {
                        self.push_toast(
                            "Game Exited With an Error",
                            Some(test_toast),
                            Tone::Negative,
                            true,
                            cx,
                        );
                    }
                }
                Err(error) => {
                    self.push_toast("Invalid Game Source", Some(error), Tone::Negative, false, cx);
                }
            }
        } else if picked {
            self.busy = false;
            match result {
                Ok(inspection) => {
                    self.set_source_text(&path, cx);
                    self.set_source_info(&path, Some(inspection), cx);
                    self.dirty(cx);
                    if self.page == Page::Trophies {
                        self.open_trophies(cx);
                    }
                }
                Err(error) => {
                    self.push_toast("Invalid Game Source", Some(error), Tone::Negative, false, cx);
                }
            }
        } else if self.source_text(cx) == path
            && let Ok(inspection) = result
        {
            self.set_source_info(&path, Some(inspection), cx);
        }
    }

    pub(crate) fn choose(&mut self, kind: Picker, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        if self.page == Page::Welcome {
            self.status.clear();
            self.error = false;
        }
        let directory = PathBuf::from(self.source_text(cx).trim());
        cx.notify();
        self.spawn_work(
            cx,
            move || {
                let mut dialog = FileDialog::new();
                if directory.is_dir() {
                    dialog = dialog.set_directory(&directory);
                } else if let Some(parent) = directory.parent().filter(|p| p.is_dir()) {
                    dialog = dialog.set_directory(parent);
                }
                match kind {
                    Picker::Package => dialog
                        .set_title("Choose Your Cars 3 PS4 Game Package")
                        .add_filter("PlayStation 4 Game Package", &["pkg"])
                        .pick_file(),
                    Picker::Folder => dialog
                        .set_title("Select the Extracted PS4 Game Folder")
                        .pick_folder(),
                    Picker::Save => dialog
                        .set_title("Load a Cars 3 Save Into a New Slot")
                        .add_filter("Cars 3 Save ZIP", &["zip"])
                        .add_filter("All Files (Includes P0)", &["*"])
                        .pick_file(),
                }
            },
            move |this, picked, cx| {
                this.busy = false;
                if let Some(path) = picked {
                    if matches!(kind, Picker::Save) {
                        this.save_action("--import-save", path, true, cx);
                    } else {
                        this.busy = true;
                        this.report("Checking Game Source…", false, cx);
                        this.inspect(path.to_string_lossy().into_owned(), true, cx);
                    }
                }
            },
        );
    }

    fn save_action(
        &mut self,
        command: &'static str,
        path: PathBuf,
        is_import: bool,
        cx: &mut Context<Self>,
    ) {
        self.busy = true;
        let paths = self.paths.clone();
        cx.notify();
        self.spawn_work(
            cx,
            move || paths.save_action(command, &path),
            move |this, result, cx| {
                this.busy = false;
                (this.slots, this.selected) = profile::slots(&this.paths.profile);
                this.refresh_trophy_progress();
                match result {
                    Ok(_) => {
                        let msg = if is_import {
                            "Imported Save Selected"
                        } else {
                            "Save Slot Selected"
                        };
                        this.report("Ready to Play", false, cx);
                        this.push_toast(
                            msg,
                            Some(this.selected.label.clone()),
                            Tone::Positive,
                            false,
                            cx,
                        );
                    }
                    Err(error) => {
                        this.push_toast("Save Slot Error", Some(error), Tone::Negative, false, cx);
                    }
                }
            },
        );
    }

    pub(crate) fn select_slot(&mut self, slot: Slot, cx: &mut Context<Self>) {
        if self.busy || slot.id == self.selected.id {
            return;
        }
        self.save_action("--select", PathBuf::from(slot.id), false, cx);
    }

    pub(crate) fn export_save(&mut self, slot: Slot, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        let default_name = format!(
            "PistonPort-{}.zip",
            slot.label
                .chars()
                .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
                .collect::<String>()
                .trim_matches('-')
        );
        cx.notify();
        self.spawn_work(
            cx,
            move || {
                FileDialog::new()
                    .set_title("Export Cars 3 Save Archive")
                    .set_file_name(&default_name)
                    .add_filter("Cars 3 Save ZIP", &["zip"])
                    .save_file()
            },
            move |this, picked, cx| {
                if let Some(dest) = picked {
                    let paths = this.paths.clone();
                    let slot_id = slot.id.clone();
                    this.report("Exporting Save…", false, cx);
                    this.spawn_work(
                        cx,
                        move || paths.export_save(&slot_id, &dest).map(|_| dest),
                        |this, result, cx| {
                            this.busy = false;
                            match result {
                                Ok(path) => {
                                    let name = path
                                        .file_name()
                                        .and_then(|n| n.to_str())
                                        .unwrap_or("ZIP archive")
                                        .to_owned();
                                    this.report("Ready to Play", false, cx);
                                    this.push_toast(
                                        "Save Exported",
                                        Some(name),
                                        Tone::Positive,
                                        false,
                                        cx,
                                    );
                                }
                                Err(error) => {
                                    this.push_toast(
                                        "Could Not Export Save",
                                        Some(error),
                                        Tone::Negative,
                                        false,
                                        cx,
                                    );
                                }
                            }
                        },
                    );
                } else {
                    this.busy = false;
                }
            },
        );
    }

    pub(crate) fn check_update(&mut self, cx: &mut Context<Self>) {
        if self.checking_update || self.installing_update {
            return;
        }
        self.checking_update = true;
        self.report("Checking GitHub Releases…", false, cx);
        let paths = self.paths.clone();
        cx.notify();
        self.spawn_work(
            cx,
            move || paths.check_update(env!("CARGO_PKG_VERSION")),
            |this, result, cx| this.on_update_checked(result, true, cx),
        );
    }

    fn on_update_checked(
        &mut self,
        result: Result<UpdateInfo, String>,
        manual: bool,
        cx: &mut Context<Self>,
    ) {
        self.checking_update = false;
        if manual {
            self.report("Ready to Play", false, cx);
        }
        if let Ok(info) = &result {
            if info.available {
                if manual {
                    self.push_toast(
                        format!("Update Available: {}", info.tag),
                        Some(info.title.clone()),
                        Tone::Positive,
                        false,
                        cx,
                    );
                }
            } else if manual {
                let msg = format!("PistonPort is Up to Date (v{})", env!("CARGO_PKG_VERSION"));
                self.push_toast(
                    msg,
                    Some(format!("Latest release: {}", info.tag)),
                    Tone::Neutral,
                    false,
                    cx,
                );
            }
        } else if let (true, Err(error)) = (manual, &result) {
            self.push_toast(
                "Update Check Unavailable",
                Some(error.clone()),
                Tone::Negative,
                false,
                cx,
            );
        }
        self.update_info = Some(result);
    }

    pub(crate) fn install_update(
        &mut self,
        asset_url: String,
        fallback_url: String,
        cx: &mut Context<Self>,
    ) {
        if self.busy || self.installing_update {
            return;
        }
        if asset_url.is_empty() {
            if let Err(error) = profile::open_url(&fallback_url) {
                self.push_toast(
                    "Could Not Open Browser",
                    Some(error),
                    Tone::Negative,
                    false,
                    cx,
                );
            }
            return;
        }
        self.installing_update = true;
        self.busy = true;
        self.report("Downloading Update…", false, cx);
        self.push_toast(
            "Downloading Update…",
            Some(
                "PistonPort will close, extract the new version, and restart automatically.".into(),
            ),
            Tone::Neutral,
            false,
            cx,
        );
        let paths = self.paths.clone();
        cx.notify();
        self.spawn_work(
            cx,
            move || paths.install_update(&asset_url),
            |this, result, cx| {
                this.installing_update = false;
                this.busy = false;
                match result {
                    Ok(()) => std::process::exit(0),
                    Err(error) => {
                        this.report("Ready to Play", false, cx);
                        this.push_toast("Update Failed", Some(error), Tone::Negative, false, cx);
                    }
                }
            },
        );
    }

    pub(crate) fn open_coffee(&mut self, cx: &mut Context<Self>) {
        if let Err(error) = profile::open_url("https://afkarxyz.gumroad.com/coffee") {
            self.push_toast(
                "Could Not Open Browser",
                Some(error),
                Tone::Negative,
                false,
                cx,
            );
        }
    }

    pub(crate) fn open_log(&mut self, cx: &mut Context<Self>) {
        if let Err(error) = self.paths.open_log() {
            self.push_toast("Could Not Open Log", Some(error), Tone::Negative, false, cx);
        }
    }

    pub(crate) fn copy_crash_report(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.report("Preparing Crash Report…", false, cx);
        let paths = self.paths.clone();
        cx.notify();
        self.spawn_work(
            cx,
            move || {
                paths
                    .crash_report()
                    .and_then(|report| profile::copy_to_clipboard(&report))
            },
            |this, result, cx| {
                this.busy = false;
                match result {
                    Ok(()) => {
                        this.report("Ready to Play", false, cx);
                        this.push_toast(
                            "Crash Report Copied",
                            Some(
                                "System specs, settings, and log details are on your clipboard."
                                    .into(),
                            ),
                            Tone::Positive,
                            false,
                            cx,
                        );
                    }
                    Err(error) => {
                        this.push_toast(
                            "Could Not Copy Crash Report",
                            Some(error),
                            Tone::Negative,
                            false,
                            cx,
                        );
                    }
                }
            },
        );
    }

    pub(crate) fn apply_preset(&mut self, preset: Preset, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.settings.apply_preset(preset);
        let label = match preset {
            Preset::Handheld => "Applied Handheld Preset (Unsaved)",
            Preset::Balanced => "Applied Balanced Preset (Unsaved)",
            Preset::HighRefresh => "Applied High Refresh Preset (Unsaved)",
            Preset::Ultra => "Applied Ultra Preset (Unsaved)",
        };
        self.report(label, false, cx);
        cx.notify();
    }

    pub(crate) fn mutate_settings(
        &mut self,
        f: impl FnOnce(&mut Settings),
        cx: &mut Context<Self>,
    ) {
        if self.busy {
            return;
        }
        f(&mut self.settings);
        self.dirty(cx);
    }

    pub(crate) fn map_pad(&mut self, index: usize, pad: Pad, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if let Some(previous) = self.pad.iter().position(|mapped| *mapped == pad) {
            self.pad.swap(index, previous);
        } else {
            self.pad[index] = pad;
        }
        self.dirty(cx);
    }

    pub(crate) fn reset_controls(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.pad = DEFAULT_PAD;
        self.dirty(cx);
    }

    pub(crate) fn reset_settings(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.settings = Settings::default();
        self.report("Default Settings Restored (Unsaved)", false, cx);
        self.push_toast(
            "Default Settings Restored",
            Some("Click Save Settings to persist the default configuration.".into()),
            Tone::Neutral,
            false,
            cx,
        );
        cx.notify();
    }

    pub(crate) fn commit(&mut self, play: bool, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let source = self.source_text(cx).trim().to_owned();
        if play && source.is_empty() {
            self.page = Page::Settings;
            self.choose(Picker::Package, cx);
            return;
        }
        self.busy = true;
        self.report(
            if play {
                "Checking Game Source…"
            } else {
                "Saving Settings…"
            },
            false,
            cx,
        );
        let changed_source = source != self.saved_source;
        let paths = self.paths.clone();
        let settings = self.settings.clone();
        let pad = self.pad;
        let source_work = source.clone();
        cx.notify();
        self.spawn_work(
            cx,
            move || {
                let inspection = if !source_work.is_empty() && (changed_source || play) {
                    Some(load_game_source(&paths, &source_work)?)
                } else {
                    None
                };
                settings.save(&paths.profile).map_err(|e| e.to_string())?;
                let map = bindings_value(&pad);
                let map_file = paths.profile.join("controller.map");
                if profile::read(&map_file) != map {
                    profile::write(&map_file, &map).map_err(|e| e.to_string())?;
                }
                if changed_source || !paths.profile.join("game-folder.txt").exists() {
                    profile::write(&paths.profile.join("game-folder.txt"), &source_work)
                        .map_err(|e| e.to_string())?;
                }
                Ok(inspection)
            },
            move |this, result: Result<Option<GameSource>, String>, cx| {
                this.busy = false;
                match result {
                    Err(error) => {
                        this.push_toast(
                            "Could Not Save Settings",
                            Some(error),
                            Tone::Negative,
                            false,
                            cx,
                        );
                    }
                    Ok(inspection) => {
                        if source != this.saved_source || play {
                            this.set_source_info(&source, inspection, cx);
                        }
                        this.set_source_text(&source, cx);
                        this.saved_source = source.clone();
                        this.report("Ready to Play", false, cx);
                        if !play {
                            this.push_toast("Settings Saved", None, Tone::Positive, false, cx);
                        }
                        if play {
                            this.busy = true;
                            this.playing = true;
                            this.playing_flag.store(true, Ordering::Relaxed);
                            this.report("Game Running", false, cx);
                            let _ = this.window.update(cx, |_, window, _| {
                                window.minimize_window();
                            });
                            let paths = this.paths.clone();
                            this.spawn_work(
                                cx,
                                move || paths.play(&source),
                                |this, result, cx| this.on_game_done(result, cx),
                            );
                        } else if source.is_empty() {
                            this.page = Page::Welcome;
                            this.status.clear();
                        }
                    }
                }
            },
        );
    }

    pub(crate) fn stop_game(&mut self, cx: &mut Context<Self>) {
        if !self.playing || self.stopping {
            return;
        }
        self.stopping = true;
        self.report("Stopping Game…", false, cx);
        cx.notify();
        cx.background_executor()
            .spawn(async move {
                Paths::stop_game();
            })
            .detach();
    }

    fn on_game_done(&mut self, result: Result<Vec<u8>, String>, cx: &mut Context<Self>) {
        self.busy = false;
        self.playing = false;
        let was_stopping = std::mem::take(&mut self.stopping);
        self.playing_flag.store(false, Ordering::Relaxed);
        self.settings = Settings::load(&self.paths.profile);
        self.pad = load_bindings(&self.paths.profile.join("controller.map"));
        (self.slots, self.selected) = profile::slots(&self.paths.profile);
        self.refresh_trophy_progress();
        if was_stopping {
            self.report("Ready to Play", false, cx);
        } else {
            match result {
                Ok(_) => self.report("Ready to Play", false, cx),
                Err(error) => {
                    self.report("Ready to Play", false, cx);
                    self.push_toast(
                        "Game Exited With an Error",
                        Some(error),
                        Tone::Negative,
                        true,
                        cx,
                    );
                }
            }
        }
        let _ = self.window.update(cx, |_, window, cx| {
            window.activate_window();
            cx.activate(true);
        });
    }

    fn handle_gamepad(&mut self, action: GamepadAction, cx: &mut Context<Self>) {
        if self.busy || self.page == Page::Welcome {
            return;
        }
        let order = [
            Page::Garage,
            Page::Settings,
            Page::Controls,
            Page::Saves,
            Page::Trophies,
        ];
        match action {
            GamepadAction::PrevTab | GamepadAction::NextTab => {
                if let Some(pos) = order.iter().position(|p| *p == self.page) {
                    let next = if matches!(action, GamepadAction::NextTab) {
                        (pos + 1) % order.len()
                    } else {
                        (pos + order.len() - 1) % order.len()
                    };
                    self.set_page(order[next], cx);
                }
            }
            GamepadAction::Confirm => {
                if self.page == Page::Garage {
                    self.commit(true, cx);
                } else if matches!(self.page, Page::Settings | Page::Controls) {
                    self.commit(false, cx);
                }
            }
            GamepadAction::Back => {
                if self.page != Page::Garage {
                    self.set_page(Page::Garage, cx);
                }
            }
        }
    }
}

impl Render for Launcher {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        view::render(self, window, cx)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Pad {
    pub(crate) virtual_button: &'static str,
    pub(crate) physical: &'static str,
    pub(crate) label: &'static str,
    pub(crate) action: &'static str,
    pub(crate) key: &'static str,
}

impl std::fmt::Display for Pad {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.label)
    }
}

const fn pad(
    virtual_button: &'static str,
    physical: &'static str,
    label: &'static str,
    action: &'static str,
    key: &'static str,
) -> Pad {
    Pad {
        virtual_button,
        physical,
        label,
        action,
        key,
    }
}

pub(crate) const DEFAULT_PAD: [Pad; 15] = [
    pad("r2", "righttrigger", "R2", "Accelerate", "F"),
    pad("l2", "lefttrigger", "L2", "Brake / Reverse", "R"),
    pad("square", "x", "Square", "Boost", "E"),
    pad("cross", "a", "Cross", "Select", "Space"),
    pad("circle", "b", "Circle", "Back", "Left Shift"),
    pad("options", "start", "Options", "Pause", "Enter"),
    pad("triangle", "y", "Triangle", "Triangle", "Q"),
    pad("l1", "leftshoulder", "L1", "Left Bumper", "1"),
    pad("r1", "rightshoulder", "R1", "Right Bumper", "3"),
    pad("l3", "leftstick", "L3", "Left Stick Click", "Z"),
    pad("r3", "rightstick", "R3", "Right Stick Click", "C"),
    pad("up", "dpup", "Up", "D-Pad Up", "I"),
    pad("down", "dpdown", "Down", "D-Pad Down", "K"),
    pad("left", "dpleft", "Left", "D-Pad Left", "J"),
    pad("right", "dpright", "Right", "D-Pad Right", "L"),
];

fn load_bindings(file: &std::path::Path) -> [Pad; 15] {
    let mut mapping = DEFAULT_PAD;
    for (key, physical) in profile::read(file)
        .split(',')
        .filter_map(|s| s.split_once('='))
    {
        if let (Some(index), Some(assigned)) = (
            DEFAULT_PAD.iter().position(|pad| pad.virtual_button == key),
            DEFAULT_PAD.iter().find(|pad| pad.physical == physical),
        ) {
            mapping[index] = *assigned;
        }
    }
    mapping
}

fn bindings_value(mapping: &[Pad; 15]) -> String {
    DEFAULT_PAD
        .iter()
        .zip(mapping)
        .filter(|(default, assigned)| default.physical != assigned.physical)
        .map(|(default, assigned)| format!("{}={}", default.virtual_button, assigned.physical))
        .collect::<Vec<_>>()
        .join(",")
}

#[cfg(windows)]
fn poll_next_gamepad_action(
    playing: Arc<AtomicBool>,
    mut prev: [u16; 4],
) -> Option<(GamepadAction, [u16; 4])> {
    use std::ffi::c_void;

    #[repr(C)]
    #[derive(Default)]
    struct XInputGamepad {
        buttons: u16,
        left_trigger: u8,
        right_trigger: u8,
        thumb_lx: i16,
        thumb_ly: i16,
        thumb_rx: i16,
        thumb_ry: i16,
    }

    #[repr(C)]
    #[derive(Default)]
    struct XInputState {
        packet_number: u32,
        gamepad: XInputGamepad,
    }

    unsafe extern "system" {
        fn LoadLibraryA(name: *const u8) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *const c_void;
    }

    type GetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;

    let get_state: GetStateFn = unsafe {
        let mut module = LoadLibraryA(c"xinput1_4.dll".as_ptr().cast());
        if module.is_null() {
            module = LoadLibraryA(c"xinput9_1_0.dll".as_ptr().cast());
        }
        if module.is_null() {
            return None;
        }
        let symbol = GetProcAddress(module, c"XInputGetState".as_ptr().cast());
        if symbol.is_null() {
            return None;
        }
        std::mem::transmute(symbol)
    };

    loop {
        std::thread::sleep(Duration::from_millis(50));
        if playing.load(Ordering::Relaxed) {
            prev = [0u16; 4];
            continue;
        }
        for (slot, previous) in prev.iter_mut().enumerate() {
            let mut state = XInputState::default();
            let status = unsafe { get_state(slot as u32, &mut state) };
            if status != 0 {
                *previous = 0;
                continue;
            }
            let buttons = state.gamepad.buttons;
            let pressed = buttons & !*previous;
            *previous = buttons;
            let action = if pressed & 0x0100 != 0 {
                Some(GamepadAction::PrevTab)
            } else if pressed & 0x0200 != 0 {
                Some(GamepadAction::NextTab)
            } else if pressed & (0x1000 | 0x0010) != 0 {
                Some(GamepadAction::Confirm)
            } else if pressed & 0x2000 != 0 {
                Some(GamepadAction::Back)
            } else {
                None
            };
            if let Some(action) = action {
                return Some((action, prev));
            }
        }
    }
}

#[cfg(windows)]
fn start_gamepad_poller(playing: Arc<AtomicBool>, cx: &mut Context<Launcher>) {
    cx.spawn(async move |this, cx| {
        let mut prev = [0u16; 4];
        loop {
            let playing_flag = playing.clone();
            let result = cx
                .background_executor()
                .spawn(async move { poll_next_gamepad_action(playing_flag, prev) })
                .await;
            let Some((action, next_prev)) = result else {
                break;
            };
            prev = next_prev;
            if this
                .update(cx, |app, cx| {
                    app.handle_gamepad(action, cx);
                    cx.notify();
                })
                .is_err()
            {
                break;
            }
        }
    })
    .detach();
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let paths = Paths::discover()?;
    let direct_play = std::env::args()
        .skip(1)
        .any(|arg| arg == "--play" || arg == "--launch");
    if direct_play {
        let source = profile::read(&paths.profile.join("game-folder.txt"));
        if !source.is_empty() {
            let _ = paths.migrate_retired_save_selection();
            return match paths.play(&source) {
                Ok(_) => Ok(()),
                Err(error) => Err(error.into()),
            };
        }
    }
    let instance = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(paths.profile.join(".pistonport-launcher.lock"))?;
    if fs2::FileExt::try_lock_exclusive(&instance).is_err() {
        return Ok(());
    }

    Application::new().run(move |cx| {
        Theme::neutral_dark().apply(cx);
        cx.on_window_closed(|cx| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(1024.), px(600.)), cx);
        let paths = paths.clone();
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(860.), px(525.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("PistonPort".into()),
                    appears_transparent: true,
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |window, cx| cx.new(|cx| Launcher::new(paths, window, cx)),
        )
        .expect("open PistonPort launcher window");
        cx.activate(true);
    });
    Ok(())
}
