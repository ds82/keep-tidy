use std::path::PathBuf;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum Message {
    // Folder management
    OpenFolderPicker,
    SelectFolder(usize),
    RemoveFolder(usize),
    ToggleFolder(usize, bool),

    // Rule management
    AddRule,
    RemoveRule(Uuid),
    ToggleRule(Uuid, bool),
    EditRule(Uuid),
    RunRule(Uuid),

    // Rule editor (save/cancel; draft mutations happen directly on RuleEditorState)
    EditorSave,
    EditorCancel,
}

#[derive(Debug, Clone)]
pub struct ActionResult {
    pub rule_name: String,
    pub file: PathBuf,
    pub outcome: Result<PathBuf, String>,
}
