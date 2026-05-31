use std::path::PathBuf;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CompareOp {
    LessThan,
    GreaterThan,
    Equals,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SizeUnit {
    Bytes,
    KB,
    MB,
    GB,
}

impl SizeUnit {
    pub fn to_bytes(&self, value: f64) -> u64 {
        let multiplier = match self {
            SizeUnit::Bytes => 1.0,
            SizeUnit::KB => 1_024.0,
            SizeUnit::MB => 1_048_576.0,
            SizeUnit::GB => 1_073_741_824.0,
        };
        (value * multiplier) as u64
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DateRef {
    DaysAgo(u32),
    Timestamp(i64),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum FileKind {
    File,
    Folder,
    Any,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RenamePattern(pub String);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SortSubfolderBy {
    /// strftime-style format, e.g. "%Y/%m"
    DatePattern(String),
    NamePrefix(usize),
    Extension,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Condition {
    NameGlob(String),
    NameRegex(String),
    Extension(String),
    Kind(FileKind),
    Size(CompareOp, f64, SizeUnit),
    DateModified(CompareOp, DateRef),
    DateCreated(CompareOp, DateRef),
    Not(Box<Condition>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Action {
    MoveToFolder(PathBuf),
    CopyToFolder(PathBuf),
    Rename(RenamePattern),
    MoveToTrash,
    RunScript(String),
    SortIntoSubfolder(SortSubfolderBy),
    Notify(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ConditionLogic {
    All,
    Any,
}

impl Default for ConditionLogic {
    fn default() -> Self {
        ConditionLogic::All
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Rule {
    pub id: uuid::Uuid,
    pub name: String,
    pub enabled: bool,
    pub condition_logic: ConditionLogic,
    pub conditions: Vec<Condition>,
    pub actions: Vec<Action>,
    pub continue_on_error: bool,
}

impl Rule {
    pub fn new(name: impl Into<String>) -> Self {
        Rule {
            id: uuid::Uuid::new_v4(),
            name: name.into(),
            enabled: true,
            condition_logic: ConditionLogic::All,
            conditions: Vec::new(),
            actions: Vec::new(),
            continue_on_error: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WatchedFolder {
    pub path: PathBuf,
    pub rules: Vec<Rule>,
    pub enabled: bool,
}

impl WatchedFolder {
    pub fn new(path: PathBuf) -> Self {
        WatchedFolder {
            path,
            rules: Vec::new(),
            enabled: true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Config {
    pub watched_folders: Vec<WatchedFolder>,
}
