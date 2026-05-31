use std::path::PathBuf;
use std::time::SystemTime;
use chrono::{DateTime, Duration, Local};
use globset::{Glob, GlobSet, GlobSetBuilder};
use log::debug;
use regex::Regex;

use crate::types::{CompareOp, Condition, ConditionLogic, DateRef, FileKind, Rule};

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
            // Unwrap Not so the inner glob/regex is compiled under the same index.
            let inner = match condition {
                Condition::Not(c) => c.as_ref(),
                c => c,
            };
            match inner {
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
        let file = info.path.display();
        let rule = &compiled.rule.name;

        if compiled.rule.conditions.is_empty() {
            debug!("[rule '{rule}'] '{file}': no conditions → matched");
            return true;
        }

        let results: Vec<bool> = compiled
            .rule
            .conditions
            .iter()
            .enumerate()
            .map(|(i, cond)| self.check_condition(i, cond, compiled, info))
            .collect();

        let matched = match compiled.rule.condition_logic {
            ConditionLogic::All => results.iter().all(|&r| r),
            ConditionLogic::Any => results.iter().any(|&r| r),
        };

        let logic = match compiled.rule.condition_logic {
            ConditionLogic::All => "ALL",
            ConditionLogic::Any => "ANY",
        };
        let verdict = if matched { "matched" } else { "no match" };
        debug!("[rule '{rule}'] '{file}': {logic} of {} condition(s) → {verdict}", results.len());

        matched
    }

    fn check_condition(
        &self,
        idx: usize,
        cond: &Condition,
        compiled: &CompiledRule,
        info: &FileInfo,
    ) -> bool {
        let rule = &compiled.rule.name;
        let file = info.path.file_name().unwrap_or_default().to_string_lossy();

        let result = match cond {
            Condition::NameGlob(pattern) => {
                let matched = compiled
                    .globs
                    .iter()
                    .find(|(i, _)| *i == idx)
                    .map(|(_, set)| set.is_match(&info.name_stem) || set.is_match(&info.full_name()))
                    .unwrap_or(false);
                debug!(
                    "[rule '{rule}'] [{idx}] name glob '{pattern}': file='{file}' → {matched}"
                );
                matched
            }

            Condition::NameRegex(pattern) => {
                let matched = compiled
                    .regexes
                    .iter()
                    .find(|(i, _)| *i == idx)
                    .map(|(_, re)| re.is_match(&info.name_stem) || re.is_match(&info.full_name()))
                    .unwrap_or(false);
                debug!(
                    "[rule '{rule}'] [{idx}] name regex '{pattern}': file='{file}' → {matched}"
                );
                matched
            }

            Condition::Extension(ext) => {
                let matched = info.extension.eq_ignore_ascii_case(ext.trim_start_matches('.'));
                debug!(
                    "[rule '{rule}'] [{idx}] extension '{ext}': file ext='{}' → {matched}",
                    info.extension
                );
                matched
            }

            Condition::Kind(k) => {
                let matched = match k {
                    FileKind::Any => true,
                    FileKind::File => matches!(info.kind, FileKind::File),
                    FileKind::Folder => matches!(info.kind, FileKind::Folder),
                };
                debug!(
                    "[rule '{rule}'] [{idx}] kind '{k:?}': file kind='{:?}' → {matched}",
                    info.kind
                );
                matched
            }

            Condition::Size(op, value, unit) => {
                let threshold = unit.to_bytes(*value);
                let matched = compare_u64(op, info.size_bytes, threshold);
                debug!(
                    "[rule '{rule}'] [{idx}] size {op:?} {value}{unit:?} ({threshold}B): \
                     file={} bytes → {matched}",
                    info.size_bytes
                );
                matched
            }

            Condition::DateModified(op, date_ref) => {
                let threshold = resolve_date_ref(date_ref);
                let matched = compare_time(op, info.modified, &threshold);
                let file_dt: DateTime<Local> = info.modified.into();
                debug!(
                    "[rule '{rule}'] [{idx}] date modified {op:?} {}: \
                     file modified={} → {matched}",
                    format_date_ref(date_ref),
                    file_dt.format("%Y-%m-%d %H:%M")
                );
                matched
            }

            Condition::DateCreated(op, date_ref) => {
                let threshold = resolve_date_ref(date_ref);
                let matched = compare_time(op, info.created, &threshold);
                let file_dt: DateTime<Local> = info.created.into();
                debug!(
                    "[rule '{rule}'] [{idx}] date created {op:?} {}: \
                     file created={} → {matched}",
                    format_date_ref(date_ref),
                    file_dt.format("%Y-%m-%d %H:%M")
                );
                matched
            }

            Condition::Not(inner) => {
                let matched = !self.check_condition(idx, inner, compiled, info);
                debug!("[rule '{rule}'] [{idx}] NOT → {matched}");
                matched
            }
        };

        result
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

fn resolve_date_ref(date_ref: &DateRef) -> DateTime<Local> {
    match date_ref {
        DateRef::DaysAgo(days) => Local::now() - Duration::days(*days as i64),
        DateRef::Timestamp(ts) => DateTime::from_timestamp(*ts, 0)
            .map(|dt| dt.with_timezone(&Local))
            .unwrap_or_else(|| Local::now()),
    }
}

fn compare_time(op: &CompareOp, file_time: SystemTime, threshold: &DateTime<Local>) -> bool {
    let file_dt: DateTime<Local> = file_time.into();
    // "modified > N days ago" means the timestamp is *older* than the threshold,
    // so the comparison direction is inverted relative to raw datetime ordering.
    match op {
        CompareOp::LessThan => file_dt > *threshold,
        CompareOp::GreaterThan => file_dt < *threshold,
        CompareOp::Equals => file_dt.date_naive() == threshold.date_naive(),
    }
}

fn format_date_ref(date_ref: &DateRef) -> String {
    match date_ref {
        DateRef::DaysAgo(d) => {
            let dt = Local::now() - Duration::days(*d as i64);
            format!("{d} days ago ({})", dt.format("%Y-%m-%d"))
        }
        DateRef::Timestamp(ts) => DateTime::from_timestamp(*ts, 0)
            .map(|dt| dt.with_timezone(&Local).format("%Y-%m-%d %H:%M").to_string())
            .unwrap_or_else(|| ts.to_string()),
    }
}

pub fn compile_rules(rules: &[Rule]) -> Vec<CompiledRule> {
    rules.iter().cloned().map(CompiledRule::new).collect()
}
