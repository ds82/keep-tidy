use std::path::PathBuf;
use std::time::SystemTime;
use chrono::{DateTime, Local, Duration};
use globset::{Glob, GlobSet, GlobSetBuilder};
use regex::Regex;

use crate::types::{
    CompareOp, Condition, ConditionLogic, DateRef, FileKind, Rule,
};

#[derive(Debug, Clone)]
pub struct FileInfo {
    pub path: PathBuf,
    pub name_stem: String,
    pub extension: String,
    pub size_bytes: u64,
    pub kind: FileKind,
    pub modified: SystemTime,
    pub created: SystemTime,
}

impl FileInfo {
    pub fn from_path(path: &PathBuf) -> std::io::Result<Self> {
        let meta = std::fs::metadata(path)?;
        let kind = if meta.is_dir() { FileKind::Folder } else { FileKind::File };
        let _name = path.file_name().unwrap_or_default().to_string_lossy();
        let stem = path.file_stem().unwrap_or_default().to_string_lossy().to_string();
        let ext = path
            .extension()
            .unwrap_or_default()
            .to_string_lossy()
            .to_lowercase();

        Ok(FileInfo {
            path: path.clone(),
            name_stem: stem,
            extension: ext,
            size_bytes: meta.len(),
            kind,
            modified: meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
            created: meta.created().unwrap_or(SystemTime::UNIX_EPOCH),
        })
    }

    pub fn full_name(&self) -> String {
        self.path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string()
    }
}

pub struct CompiledRule {
    pub rule: Rule,
    globs: Vec<(usize, GlobSet)>,
    regexes: Vec<(usize, Regex)>,
}

impl CompiledRule {
    pub fn new(rule: Rule) -> Self {
        let mut globs = Vec::new();
        let mut regexes = Vec::new();

        for (i, condition) in rule.conditions.iter().enumerate() {
            match condition {
                Condition::NameGlob(pattern) => {
                    if let Ok(glob) = Glob::new(pattern) {
                        let mut builder = GlobSetBuilder::new();
                        builder.add(glob);
                        if let Ok(set) = builder.build() {
                            globs.push((i, set));
                        }
                    }
                }
                Condition::NameRegex(pattern) => {
                    if let Ok(re) = Regex::new(pattern) {
                        regexes.push((i, re));
                    }
                }
                _ => {}
            }
        }

        CompiledRule { rule, globs, regexes }
    }
}

pub struct RuleEngine;

impl RuleEngine {
    pub fn new() -> Self {
        RuleEngine
    }

    pub fn evaluate(&self, compiled: &CompiledRule, info: &FileInfo) -> bool {
        if compiled.rule.conditions.is_empty() {
            return true;
        }

        let results: Vec<bool> = compiled
            .rule
            .conditions
            .iter()
            .enumerate()
            .map(|(i, cond)| self.check_condition(i, cond, compiled, info))
            .collect();

        match compiled.rule.condition_logic {
            ConditionLogic::All => results.iter().all(|&r| r),
            ConditionLogic::Any => results.iter().any(|&r| r),
        }
    }

    fn check_condition(
        &self,
        idx: usize,
        cond: &Condition,
        compiled: &CompiledRule,
        info: &FileInfo,
    ) -> bool {
        match cond {
            Condition::NameGlob(_) => compiled
                .globs
                .iter()
                .find(|(i, _)| *i == idx)
                .map(|(_, set)| set.is_match(&info.name_stem) || set.is_match(&info.full_name()))
                .unwrap_or(false),

            Condition::NameRegex(_) => compiled
                .regexes
                .iter()
                .find(|(i, _)| *i == idx)
                .map(|(_, re)| re.is_match(&info.name_stem) || re.is_match(&info.full_name()))
                .unwrap_or(false),

            Condition::Extension(ext) => info.extension.eq_ignore_ascii_case(ext.trim_start_matches('.')),

            Condition::Kind(k) => match k {
                FileKind::Any => true,
                FileKind::File => matches!(info.kind, FileKind::File),
                FileKind::Folder => matches!(info.kind, FileKind::Folder),
            },

            Condition::Size(op, value, unit) => {
                let threshold = unit.to_bytes(*value);
                compare_u64(op, info.size_bytes, threshold)
            }

            Condition::DateModified(op, date_ref) => {
                compare_time(op, info.modified, date_ref)
            }

            Condition::DateCreated(op, date_ref) => {
                compare_time(op, info.created, date_ref)
            }
        }
    }
}

impl Default for RuleEngine {
    fn default() -> Self {
        RuleEngine::new()
    }
}

fn compare_u64(op: &CompareOp, actual: u64, threshold: u64) -> bool {
    match op {
        CompareOp::LessThan => actual < threshold,
        CompareOp::GreaterThan => actual > threshold,
        CompareOp::Equals => actual == threshold,
    }
}

fn compare_time(op: &CompareOp, file_time: SystemTime, date_ref: &DateRef) -> bool {
    let file_dt: DateTime<Local> = file_time.into();
    let threshold_dt: DateTime<Local> = match date_ref {
        DateRef::DaysAgo(days) => Local::now() - Duration::days(*days as i64),
        DateRef::Timestamp(ts) => DateTime::from_timestamp(*ts, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(|| Local::now()),
    };

    match op {
        CompareOp::LessThan => file_dt < threshold_dt,
        CompareOp::GreaterThan => file_dt > threshold_dt,
        CompareOp::Equals => file_dt.date_naive() == threshold_dt.date_naive(),
    }
}

pub fn compile_rules(rules: &[Rule]) -> Vec<CompiledRule> {
    rules.iter().cloned().map(CompiledRule::new).collect()
}
