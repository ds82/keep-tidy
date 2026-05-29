use std::collections::VecDeque;
use iced::widget::{row, stack};
use iced::{Element, Length, Subscription, Task};
use keep_tidy_core::{
    compile_rules, load_config, save_config, Action, ActionExecutor, Condition, Config,
    FileInfo, Rule, RuleEngine, WatchedFolder,
};
use uuid::Uuid;

use crate::message::{ActionResult, Message};
use crate::subscription::file_watcher_subscription;
use crate::views::{rule_editor, rules_panel, sidebar};

pub struct RuleEditorState {
    pub folder_idx: usize,
    pub rule_id: Option<Uuid>,
    pub draft: Rule,
}

pub struct AppState {
    pub config: Config,
    pub selected_folder: Option<usize>,
    pub editor: Option<RuleEditorState>,
    pub activity_log: VecDeque<ActionResult>,
}

impl AppState {
    pub fn new() -> (Self, Task<Message>) {
        let config = load_config();
        (
            AppState {
                config,
                selected_folder: None,
                editor: None,
                activity_log: VecDeque::new(),
            },
            Task::none(),
        )
    }

    pub fn title(&self) -> String {
        "keep-tidy".into()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        file_watcher_subscription(&self.config)
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::OpenFolderPicker => {
                return Task::perform(
                    async {
                        rfd::AsyncFileDialog::new()
                            .set_title("Choose folder to watch")
                            .pick_folder()
                            .await
                            .map(|h| h.path().to_owned())
                    },
                    Message::FolderPickerResult,
                );
            }

            Message::FolderPickerResult(Some(path)) => {
                if !self.config.watched_folders.iter().any(|f| f.path == path) {
                    self.config.watched_folders.push(WatchedFolder::new(path));
                    return self.save_config_task();
                }
            }

            Message::FolderPickerResult(None) => {}

            Message::SelectFolder(i) => {
                self.selected_folder = Some(i);
            }

            Message::RemoveFolder(i) => {
                self.config.watched_folders.remove(i);
                if self.selected_folder == Some(i) {
                    self.selected_folder = None;
                }
                return self.save_config_task();
            }

            Message::ToggleFolder(i, v) => {
                if let Some(f) = self.config.watched_folders.get_mut(i) {
                    f.enabled = v;
                }
                return self.save_config_task();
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

            Message::RemoveRule(id) => {
                if let Some(idx) = self.selected_folder {
                    if let Some(folder) = self.config.watched_folders.get_mut(idx) {
                        folder.rules.retain(|r| r.id != id);
                    }
                }
                return self.save_config_task();
            }

            Message::ToggleRule(id, v) => {
                if let Some(idx) = self.selected_folder {
                    if let Some(folder) = self.config.watched_folders.get_mut(idx) {
                        if let Some(rule) = folder.rules.iter_mut().find(|r| r.id == id) {
                            rule.enabled = v;
                        }
                    }
                }
                return self.save_config_task();
            }

            Message::RunRule(id) => {
                if let Some(idx) = self.selected_folder {
                    if let Some(folder) = self.config.watched_folders.get(idx) {
                        if let Some(rule) = folder.rules.iter().find(|r| r.id == id) {
                            let folder_path = folder.path.clone();
                            let compiled = compile_rules(std::slice::from_ref(rule));
                            return Task::perform(
                                async move {
                                    run_rule_on_folder(compiled, folder_path).await
                                },
                                Message::ActionsExecuted,
                            );
                        }
                    }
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

            Message::EditorSetName(name) => {
                if let Some(ed) = &mut self.editor {
                    ed.draft.name = name;
                }
            }

            Message::EditorSetLogic(logic) => {
                if let Some(ed) = &mut self.editor {
                    ed.draft.condition_logic = logic;
                }
            }

            Message::EditorAddCondition => {
                if let Some(ed) = &mut self.editor {
                    ed.draft.conditions.push(Condition::NameGlob(String::new()));
                }
            }

            Message::EditorRemoveCondition(i) => {
                if let Some(ed) = &mut self.editor {
                    if i < ed.draft.conditions.len() {
                        ed.draft.conditions.remove(i);
                    }
                }
            }

            Message::EditorUpdateCondition(i, cond) => {
                if let Some(ed) = &mut self.editor {
                    if i < ed.draft.conditions.len() {
                        ed.draft.conditions[i] = cond;
                    }
                }
            }

            Message::EditorAddAction => {
                if let Some(ed) = &mut self.editor {
                    ed.draft.actions.push(Action::MoveToTrash);
                }
            }

            Message::EditorRemoveAction(i) => {
                if let Some(ed) = &mut self.editor {
                    if i < ed.draft.actions.len() {
                        ed.draft.actions.remove(i);
                    }
                }
            }

            Message::EditorUpdateAction(i, action) => {
                if let Some(ed) = &mut self.editor {
                    if i < ed.draft.actions.len() {
                        ed.draft.actions[i] = action;
                    }
                }
            }

            Message::EditorSave => {
                if let Some(ed) = self.editor.take() {
                    if let Some(folder) = self.config.watched_folders.get_mut(ed.folder_idx) {
                        match ed.rule_id {
                            None => folder.rules.push(ed.draft),
                            Some(id) => {
                                if let Some(rule) = folder.rules.iter_mut().find(|r| r.id == id) {
                                    *rule = ed.draft;
                                }
                            }
                        }
                    }
                }
                return self.save_config_task();
            }

            Message::EditorCancel => {
                self.editor = None;
            }

            Message::ActionsExecuted(results) => {
                for r in results {
                    self.activity_log.push_back(r);
                    if self.activity_log.len() > 200 {
                        self.activity_log.pop_front();
                    }
                }
            }

            Message::WatcherError(e) => {
                eprintln!("Watcher error: {e}");
            }

            Message::ConfigSaved => {}
            Message::ConfigSaveError(e) => {
                eprintln!("Failed to save config: {e}");
            }
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let sidebar = sidebar::view(&self.config.watched_folders, self.selected_folder);

        let selected_folder = self
            .selected_folder
            .and_then(|i| self.config.watched_folders.get(i));

        let panel = rules_panel::view(selected_folder, &self.activity_log);

        let main_layout: Element<Message> = row![sidebar, panel]
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        if let Some(editor) = &self.editor {
            stack![main_layout, rule_editor::view(editor)]
                .width(Length::Fill)
                .height(Length::Fill)
                .into()
        } else {
            main_layout
        }
    }

    fn save_config_task(&self) -> Task<Message> {

        let config = self.config.clone();
        Task::perform(
            async move { save_config(&config).map_err(|e| e.to_string()) },
            |result| match result {
                Ok(()) => Message::ConfigSaved,
                Err(e) => Message::ConfigSaveError(e),
            },
        )
    }
}

async fn run_rule_on_folder(
    compiled: Vec<keep_tidy_core::CompiledRule>,
    folder_path: std::path::PathBuf,
) -> Vec<ActionResult> {
    let engine = RuleEngine::new();
    let executor = ActionExecutor::new();
    let mut results = Vec::new();

    let mut read_dir = match tokio::fs::read_dir(&folder_path).await {
        Ok(rd) => rd,
        Err(_) => return results,
    };

    while let Ok(Some(entry)) = read_dir.next_entry().await {
        // Skip directories — renaming a dir into a subfolder of itself causes EINVAL
        let file_type = match entry.file_type().await {
            Ok(ft) => ft,
            Err(_) => continue,
        };
        if !file_type.is_file() {
            continue;
        }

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
                        action: action.clone(),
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
