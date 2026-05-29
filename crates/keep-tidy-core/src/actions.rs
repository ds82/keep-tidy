use std::path::PathBuf;
use chrono::Local;

use crate::engine::FileInfo;
use crate::rename::expand_rename_pattern;
use crate::types::{Action, SortSubfolderBy};

#[derive(Debug)]
pub enum ActionError {
    Io(std::io::Error),
    Trash(String),
    Script(String),
    Pattern(String),
}

impl std::fmt::Display for ActionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ActionError::Io(e) => write!(f, "I/O error: {e}"),
            ActionError::Trash(s) => write!(f, "Trash error: {s}"),
            ActionError::Script(s) => write!(f, "Script error: {s}"),
            ActionError::Pattern(s) => write!(f, "Pattern error: {s}"),
        }
    }
}

impl From<std::io::Error> for ActionError {
    fn from(e: std::io::Error) -> Self {
        ActionError::Io(e)
    }
}

pub struct ActionExecutor;

impl ActionExecutor {
    pub fn new() -> Self {
        ActionExecutor
    }

    pub async fn execute(
        &self,
        action: &Action,
        info: &FileInfo,
        watched_folder: &PathBuf,
    ) -> Result<PathBuf, ActionError> {
        match action {
            Action::MoveToFolder(dest) => {
                tokio::fs::create_dir_all(dest).await?;
                let target = unique_path(dest.join(info.path.file_name().unwrap_or_default()));
                tokio::fs::rename(&info.path, &target).await?;
                Ok(target)
            }

            Action::CopyToFolder(dest) => {
                tokio::fs::create_dir_all(dest).await?;
                let target = unique_path(dest.join(info.path.file_name().unwrap_or_default()));
                tokio::fs::copy(&info.path, &target).await?;
                Ok(target)
            }

            Action::Rename(pattern) => {
                let new_name = expand_rename_pattern(pattern, info);
                let target = unique_path(
                    info.path
                        .parent()
                        .unwrap_or_else(|| std::path::Path::new("."))
                        .join(new_name),
                );
                tokio::fs::rename(&info.path, &target).await?;
                Ok(target)
            }

            Action::MoveToTrash => {
                let path = info.path.clone();
                tokio::task::spawn_blocking(move || {
                    trash::delete(&path).map_err(|e| ActionError::Trash(e.to_string()))
                })
                .await
                .map_err(|e| ActionError::Script(e.to_string()))??;
                Ok(info.path.clone())
            }

            Action::RunScript(script) => {
                let expanded = script.replace("%f", &info.path.to_string_lossy().as_ref());
                let status = tokio::process::Command::new("sh")
                    .arg("-c")
                    .arg(&expanded)
                    .status()
                    .await?;
                if !status.success() {
                    return Err(ActionError::Script(format!(
                        "script exited with status {}",
                        status
                    )));
                }
                Ok(info.path.clone())
            }

            Action::SortIntoSubfolder(by) => {
                let subfolder_name = match by {
                    SortSubfolderBy::DatePattern(fmt) => {
                        Local::now().format(fmt).to_string()
                    }
                    SortSubfolderBy::NamePrefix(n) => {
                        info.name_stem.chars().take(*n).collect::<String>()
                    }
                    SortSubfolderBy::Extension => info.extension.clone(),
                };
                let dest = watched_folder.join(subfolder_name);
                tokio::fs::create_dir_all(&dest).await?;
                let target = unique_path(dest.join(info.path.file_name().unwrap_or_default()));
                tokio::fs::rename(&info.path, &target).await?;
                Ok(target)
            }

            Action::Notify(msg) => {
                let text = msg.replace(
                    "%f",
                    &info
                        .path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy(),
                );
                let script = format!(
                    "display notification \"{}\" with title \"keep-tidy\"",
                    text.replace('"', "\\\"")
                );
                tokio::process::Command::new("osascript")
                    .arg("-e")
                    .arg(&script)
                    .status()
                    .await?;
                Ok(info.path.clone())
            }
        }
    }
}

impl Default for ActionExecutor {
    fn default() -> Self {
        ActionExecutor::new()
    }
}

fn unique_path(path: PathBuf) -> PathBuf {
    if !path.exists() {
        return path;
    }
    let stem = path
        .file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_string();
    let ext = path
        .extension()
        .map(|e| format!(".{}", e.to_string_lossy()))
        .unwrap_or_default();
    let parent = path.parent().unwrap_or_else(|| std::path::Path::new(".")).to_owned();
    let mut i = 1u32;
    loop {
        let candidate = parent.join(format!("{stem} ({i}){ext}"));
        if !candidate.exists() {
            return candidate;
        }
        i += 1;
    }
}
