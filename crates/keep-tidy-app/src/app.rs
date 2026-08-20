use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::mpsc;

use egui::Context;
use keep_tidy_core::{
    build_watcher, compile_rules, load_config, save_config, ActionExecutor, Config, FileInfo,
    Rule, RuleEngine, WatchedFolder,
};
use uuid::Uuid;

use crate::message::{ActionResult, Message};
use crate::palette;
use crate::views;

// ── Editor state ─────────────────────────────────────────────────────────────

pub struct RuleEditorState {
    pub folder_idx: usize,
    pub rule_id: Option<Uuid>,
    pub draft: Rule,
}

// ── Background events ────────────────────────────────────────────────────────

enum BgEvent {
    FolderPicked(Option<PathBuf>),
    ActionsExecuted(Vec<ActionResult>),
    WatcherError(String),
    ConfigSaved,
    ConfigSaveError(String),
}

// ── App state ────────────────────────────────────────────────────────────────

pub struct AppState {
    pub config: Config,
    pub selected_folder: Option<usize>,
    pub editor: Option<RuleEditorState>,
    pub activity_log: VecDeque<ActionResult>,

    rt: tokio::runtime::Runtime,
    bg_rx: mpsc::Receiver<BgEvent>,
    bg_tx: mpsc::SyncSender<BgEvent>,
    watcher_abort: Option<tokio::task::AbortHandle>,
}

impl AppState {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        setup_fonts(&cc.egui_ctx);
        setup_visuals(&cc.egui_ctx);

        let config = load_config();
        let rt = tokio::runtime::Runtime::new().expect("tokio runtime");
        let (bg_tx, bg_rx) = mpsc::sync_channel(64);

        let mut state = AppState {
            config,
            selected_folder: None,
            editor: None,
            activity_log: VecDeque::new(),
            rt,
            bg_rx,
            bg_tx,
            watcher_abort: None,
        };

        state.restart_watcher(&cc.egui_ctx);
        state
    }

    // ── Async helpers ────────────────────────────────────────────────────────

    fn restart_watcher(&mut self, ctx: &Context) {
        if let Some(abort) = self.watcher_abort.take() {
            abort.abort();
        }

        let folders: Vec<(PathBuf, Vec<keep_tidy_core::Rule>)> = self
            .config
            .watched_folders
            .iter()
            .filter(|f| f.enabled)
            .map(|f| (f.path.clone(), f.rules.clone()))
            .collect();

        if folders.is_empty() {
            return;
        }

        let tx = self.bg_tx.clone();
        let ctx = ctx.clone();
        let paths: Vec<PathBuf> = folders.iter().map(|(p, _)| p.clone()).collect();

        let handle = self.rt.spawn(async move {
            run_watcher(folders, paths, tx, ctx).await;
        });
        self.watcher_abort = Some(handle.abort_handle());
    }

    fn spawn_save_config(&self, ctx: &Context) {
        let config = self.config.clone();
        let tx = self.bg_tx.clone();
        let ctx = ctx.clone();
        self.rt.spawn(async move {
            let ev = match save_config(&config).map_err(|e| e.to_string()) {
                Ok(()) => BgEvent::ConfigSaved,
                Err(e) => BgEvent::ConfigSaveError(e),
            };
            let _ = tx.send(ev);
            ctx.request_repaint();
        });
    }

    fn spawn_folder_picker(&self, ctx: &Context) {
        let tx = self.bg_tx.clone();
        let ctx = ctx.clone();
        self.rt.spawn(async move {
            let path = rfd::AsyncFileDialog::new()
                .set_title("Choose folder to watch")
                .pick_folder()
                .await
                .map(|h| h.path().to_owned());
            let _ = tx.send(BgEvent::FolderPicked(path));
            ctx.request_repaint();
        });
    }

    fn spawn_run_rule(&self, id: Uuid, ctx: &Context) {
        let Some(idx) = self.selected_folder else { return };
        let Some(folder) = self.config.watched_folders.get(idx) else { return };
        let Some(rule) = folder.rules.iter().find(|r| r.id == id) else { return };

        let folder_path = folder.path.clone();
        let compiled = compile_rules(std::slice::from_ref(rule));
        let tx = self.bg_tx.clone();
        let ctx = ctx.clone();

        self.rt.spawn(async move {
            let results = run_rule_on_folder(compiled, folder_path).await;
            let _ = tx.send(BgEvent::ActionsExecuted(results));
            ctx.request_repaint();
        });
    }

    // ── Background event processing ──────────────────────────────────────────

    fn process_bg_events(&mut self, ctx: &Context) {
        while let Ok(ev) = self.bg_rx.try_recv() {
            match ev {
                BgEvent::FolderPicked(Some(path)) => {
                    if !self.config.watched_folders.iter().any(|f| f.path == path) {
                        self.config.watched_folders.push(WatchedFolder::new(path));
                        self.spawn_save_config(ctx);
                        self.restart_watcher(ctx);
                    }
                }
                BgEvent::FolderPicked(None) => {}
                BgEvent::ActionsExecuted(results) => {
                    for r in results {
                        self.activity_log.push_back(r);
                        if self.activity_log.len() > 200 {
                            self.activity_log.pop_front();
                        }
                    }
                }
                BgEvent::WatcherError(e) => eprintln!("Watcher error: {e}"),
                BgEvent::ConfigSaved => {}
                BgEvent::ConfigSaveError(e) => eprintln!("Failed to save config: {e}"),
            }
        }
    }

    // ── Message handler ──────────────────────────────────────────────────────

    fn handle_message(&mut self, msg: Message, ctx: &Context) {
        match msg {
            Message::OpenFolderPicker => self.spawn_folder_picker(ctx),

            Message::SelectFolder(i) => {
                self.selected_folder = Some(i);
            }

            Message::RemoveFolder(i) => {
                self.config.watched_folders.remove(i);
                if self.selected_folder == Some(i) {
                    self.selected_folder = None;
                } else if let Some(s) = self.selected_folder {
                    if s > i {
                        self.selected_folder = Some(s - 1);
                    }
                }
                self.spawn_save_config(ctx);
                self.restart_watcher(ctx);
            }

            Message::ToggleFolder(i, v) => {
                if let Some(f) = self.config.watched_folders.get_mut(i) {
                    f.enabled = v;
                }
                self.spawn_save_config(ctx);
                self.restart_watcher(ctx);
            }

            Message::AddRule => {
                if let Some(idx) = self.selected_folder {
                    let draft = Rule::new("New Rule");
                    self.editor = Some(RuleEditorState {
                        folder_idx: idx,
                        rule_id: None,
                        draft,
                    });
                }
            }

            Message::EditRule(id) => {
                if let Some(idx) = self.selected_folder {
                    if let Some(folder) = self.config.watched_folders.get(idx) {
                        if let Some(rule) = folder.rules.iter().find(|r| r.id == id) {
                            self.editor = Some(RuleEditorState {
                                folder_idx: idx,
                                rule_id: Some(id),
                                draft: rule.clone(),
                            });
                        }
                    }
                }
            }

            Message::RemoveRule(id) => {
                if let Some(idx) = self.selected_folder {
                    if let Some(folder) = self.config.watched_folders.get_mut(idx) {
                        folder.rules.retain(|r| r.id != id);
                    }
                }
                self.spawn_save_config(ctx);
                self.restart_watcher(ctx);
            }

            Message::ToggleRule(id, v) => {
                if let Some(idx) = self.selected_folder {
                    if let Some(folder) = self.config.watched_folders.get_mut(idx) {
                        if let Some(rule) = folder.rules.iter_mut().find(|r| r.id == id) {
                            rule.enabled = v;
                        }
                    }
                }
                self.spawn_save_config(ctx);
                self.restart_watcher(ctx);
            }

            Message::RunRule(id) => self.spawn_run_rule(id, ctx),

            Message::EditorSave => {
                if let Some(ed) = self.editor.take() {
                    if let Some(folder) = self.config.watched_folders.get_mut(ed.folder_idx) {
                        match ed.rule_id {
                            None => folder.rules.push(ed.draft),
                            Some(id) => {
                                if let Some(rule) =
                                    folder.rules.iter_mut().find(|r| r.id == id)
                                {
                                    *rule = ed.draft;
                                }
                            }
                        }
                    }
                }
                self.spawn_save_config(ctx);
                self.restart_watcher(ctx);
            }

            Message::EditorCancel => {
                self.editor = None;
            }

        }
    }
}

// ── eframe::App impl ─────────────────────────────────────────────────────────

impl eframe::App for AppState {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        self.process_bg_events(ctx);

        let mut msgs: Vec<Message> = Vec::new();

        egui::SidePanel::left("sidebar")
            .exact_width(220.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(palette::MG)
                    .inner_margin(egui::Margin::symmetric(6.0, 8.0)),
            )
            .show(ctx, |ui| {
                views::sidebar::show(
                    ui,
                    &self.config.watched_folders,
                    self.selected_folder,
                    &mut msgs,
                );
            });

        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(palette::BG))
            .show(ctx, |ui| {
                let folder = self
                    .selected_folder
                    .and_then(|i| self.config.watched_folders.get(i));
                views::rules_panel::show(ui, folder, &self.activity_log, &mut msgs);
            });

        if let Some(editor) = &mut self.editor {
            views::rule_editor::show(ctx, editor, &mut msgs);
        }

        for msg in msgs {
            self.handle_message(msg, ctx);
        }
    }
}

// ── Font & visual setup ──────────────────────────────────────────────────────

fn setup_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();

    // Load SF Pro from the macOS system fonts directory at runtime.
    if let Ok(sf_bytes) = std::fs::read("/System/Library/Fonts/SFNS.ttf") {
        fonts.font_data.insert("SFNS".into(), egui::FontData::from_owned(sf_bytes));
        fonts.families
            .entry(egui::FontFamily::Proportional)
            .or_default()
            .insert(0, "SFNS".into());
        // Also register as Monospace so text inputs use the same face.
        fonts.families
            .entry(egui::FontFamily::Monospace)
            .or_default()
            .insert(0, "SFNS".into());
    }

    // Phosphor icon font — kept in its own named family.
    fonts.font_data.insert(
        "Phosphor".into(),
        egui::FontData::from_static(include_bytes!("../assets/fonts/Phosphor.ttf")),
    );
    fonts.families.insert(
        egui::FontFamily::Name("Phosphor".into()),
        vec!["Phosphor".into()],
    );

    ctx.set_fonts(fonts);
}

fn setup_visuals(ctx: &Context) {
    let mut v = egui::Visuals::dark();

    v.panel_fill = palette::BG;
    v.window_fill = palette::FG;
    v.faint_bg_color = palette::MG;
    v.extreme_bg_color = palette::MG;
    v.code_bg_color = palette::MG;

    v.window_rounding = egui::Rounding::same(10.0);
    v.menu_rounding = egui::Rounding::same(8.0);
    v.window_stroke = egui::Stroke::new(1.0, palette::BORDER);

    let rnd = egui::Rounding::same(palette::ROUNDING);
    v.widgets.noninteractive.rounding = rnd;
    v.widgets.inactive.rounding = rnd;
    v.widgets.hovered.rounding = rnd;
    v.widgets.active.rounding = rnd;
    v.widgets.open.rounding = rnd;

    v.widgets.noninteractive.bg_fill = palette::MG;
    v.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0, palette::BORDER);
    v.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0, palette::TEXT_DIM);

    v.widgets.inactive.bg_fill = palette::FG;
    v.widgets.inactive.bg_stroke = egui::Stroke::new(1.0, palette::BORDER);
    v.widgets.inactive.fg_stroke = egui::Stroke::new(1.0, palette::TEXT);

    v.widgets.hovered.bg_fill = palette::FG;
    v.widgets.hovered.bg_stroke = egui::Stroke::new(1.5, palette::ACCENT);
    v.widgets.hovered.fg_stroke = egui::Stroke::new(1.5, palette::TEXT);

    v.widgets.active.bg_fill = palette::ACCENT;
    v.widgets.active.bg_stroke = egui::Stroke::new(1.5, palette::ACCENT);
    v.widgets.active.fg_stroke = egui::Stroke::new(1.5, palette::BG);

    v.selection.bg_fill = egui::Color32::from_rgba_unmultiplied(10, 132, 255, 60);
    v.selection.stroke = egui::Stroke::new(1.0, palette::ACCENT);

    v.hyperlink_color = palette::ACCENT;
    v.override_text_color = Some(palette::TEXT);

    ctx.set_visuals(v);

    let mut style = (*ctx.style()).clone();
    // Bump all default text sizes by 1pt and use SF Pro.
    style.text_styles = [
        (egui::TextStyle::Small,     egui::FontId::proportional(12.0)),
        (egui::TextStyle::Body,      egui::FontId::proportional(15.0)),
        (egui::TextStyle::Button,    egui::FontId::proportional(15.0)),
        (egui::TextStyle::Heading,   egui::FontId::proportional(19.0)),
        (egui::TextStyle::Monospace, egui::FontId::new(15.0, egui::FontFamily::Monospace)),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
    style.spacing.combo_width = 140.0;
    ctx.set_style(style);
}

// ── Async helpers ────────────────────────────────────────────────────────────

async fn run_watcher(
    folders: Vec<(PathBuf, Vec<keep_tidy_core::Rule>)>,
    paths: Vec<PathBuf>,
    tx: mpsc::SyncSender<BgEvent>,
    ctx: Context,
) {
    let (watcher, mut rx) = match build_watcher(&paths) {
        Ok(pair) => pair,
        Err(e) => {
            let _ = tx.send(BgEvent::WatcherError(e.to_string()));
            ctx.request_repaint();
            return;
        }
    };

    let engine = RuleEngine::new();
    let executor = ActionExecutor::new();
    let compiled_folders: Vec<(PathBuf, Vec<keep_tidy_core::CompiledRule>)> = folders
        .iter()
        .map(|(p, rules)| (p.clone(), compile_rules(rules)))
        .collect();

    loop {
        let Some(event) = rx.recv().await else { break };

        let Some((watched_path, compiled)) = compiled_folders
            .iter()
            .find(|(p, _)| event.path.parent() == Some(p.as_path()))
        else {
            continue;
        };

        let info = match FileInfo::from_path(&event.path) {
            Ok(i) => i,
            Err(_) => continue,
        };

        let mut results = Vec::new();
        for crule in compiled {
            if !crule.rule.enabled {
                continue;
            }
            if engine.evaluate(crule, &info) {
                for action in &crule.rule.actions {
                    let outcome = executor
                        .execute(action, &info, watched_path)
                        .await
                        .map_err(|e| e.to_string());
                    results.push(ActionResult {
                        rule_name: crule.rule.name.clone(),
                        file: info.path.clone(),
                        outcome,
                    });
                    if results.last().map(|r| r.outcome.is_err()).unwrap_or(false)
                        && !crule.rule.continue_on_error
                    {
                        break;
                    }
                }
            }
        }

        if !results.is_empty() {
            let _ = tx.send(BgEvent::ActionsExecuted(results));
            ctx.request_repaint();
        }
    }

    drop(watcher);
}

async fn run_rule_on_folder(
    compiled: Vec<keep_tidy_core::CompiledRule>,
    folder_path: PathBuf,
) -> Vec<ActionResult> {
    let engine = RuleEngine::new();
    let executor = ActionExecutor::new();
    let mut results = Vec::new();

    let mut read_dir = match tokio::fs::read_dir(&folder_path).await {
        Ok(rd) => rd,
        Err(_) => return results,
    };

    while let Ok(Some(entry)) = read_dir.next_entry().await {
        let path = entry.path();
        let info = match FileInfo::from_path(&path) {
            Ok(i) => i,
            Err(_) => continue,
        };
        for crule in &compiled {
            if !crule.rule.enabled {
                continue;
            }
            if engine.evaluate(crule, &info) {
                for action in &crule.rule.actions {
                    let outcome = executor
                        .execute(action, &info, &folder_path)
                        .await
                        .map_err(|e| e.to_string());
                    results.push(ActionResult {
                        rule_name: crule.rule.name.clone(),
                        file: info.path.clone(),
                        outcome,
                    });
                    if results.last().map(|r| r.outcome.is_err()).unwrap_or(false)
                        && !crule.rule.continue_on_error
                    {
                        break;
                    }
                }
            }
        }
    }

    results
}
