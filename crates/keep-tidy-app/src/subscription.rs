use std::path::PathBuf;
use iced::futures::SinkExt;
use iced::Subscription;
use keep_tidy_core::{
    build_watcher, compile_rules, ActionExecutor, Config, FileInfo, RuleEngine,
};

use crate::message::{ActionResult, Message};

pub fn file_watcher_subscription(config: &Config) -> Subscription<Message> {
    let folders: Vec<(PathBuf, Vec<keep_tidy_core::Rule>)> = config
        .watched_folders
        .iter()
        .filter(|f| f.enabled)
        .map(|f| (f.path.clone(), f.rules.clone()))
        .collect();

    if folders.is_empty() {
        return Subscription::none();
    }

    let paths: Vec<PathBuf> = folders.iter().map(|(p, _)| p.clone()).collect();

    Subscription::run_with_id(
        paths.clone(),
        iced::stream::channel(32, move |mut output| async move {
            let (watcher, mut rx) = match build_watcher(&paths) {
                Ok(pair) => pair,
                Err(e) => {
                    let _ = output.send(Message::WatcherError(e.to_string())).await;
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
                                action: action.clone(),
                                file: info.path.clone(),
                                outcome,
                            });
                            // Stop if action failed and rule doesn't continue on error
                            if results.last().map(|r| r.outcome.is_err()).unwrap_or(false)
                                && !crule.rule.continue_on_error
                            {
                                break;
                            }
                        }
                    }
                }

                if !results.is_empty() {
                    let _ = output.send(Message::ActionsExecuted(results)).await;
                }
            }

            drop(watcher);
        }),
    )
}
