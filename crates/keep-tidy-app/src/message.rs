use std::path::PathBuf;
use keep_tidy_core::{Action, Condition, ConditionLogic};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum Message {
    // Folder management
    OpenFolderPicker,
    FolderPickerResult(Option<PathBuf>),
    SelectFolder(usize),
    RemoveFolder(usize),
    ToggleFolder(usize, bool),

    // Rule management
    AddRule,
    RemoveRule(Uuid),
    ToggleRule(Uuid, bool),
    EditRule(Uuid),
    RunRule(Uuid),

    // Rule editor
    EditorSetName(String),
    EditorSetLogic(ConditionLogic),
    EditorAddCondition,
    EditorRemoveCondition(usize),
    EditorUpdateCondition(usize, Condition),
    EditorAddAction,
    EditorRemoveAction(usize),
    EditorUpdateAction(usize, Action),
    EditorSave,
    EditorCancel,

    // From file watcher subscription
    ActionsExecuted(Vec<ActionResult>),
    WatcherError(String),

    // Config persistence
    ConfigSaved,
    ConfigSaveError(String),
}

#[derive(Debug, Clone)]
pub struct ActionResult {
    pub rule_name: String,
    pub action: Action,
    pub file: PathBuf,
    pub outcome: Result<PathBuf, String>,
}
