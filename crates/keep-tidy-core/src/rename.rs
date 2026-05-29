use chrono::Local;
use crate::engine::FileInfo;
use crate::types::RenamePattern;

pub fn expand_rename_pattern(pattern: &RenamePattern, info: &FileInfo) -> String {
    let now = Local::now();
    pattern.0
        .replace("{name}", &info.name_stem)
        .replace("{ext}", &info.extension)
        .replace("{date}", &now.format("%Y-%m-%d").to_string())
        .replace("{datetime}", &now.format("%Y-%m-%dT%H-%M-%S").to_string())
        .replace("{year}", &now.format("%Y").to_string())
        .replace("{month}", &now.format("%m").to_string())
        .replace("{day}", &now.format("%d").to_string())
}
