use std::path::PathBuf;
use notify::{Event as NotifyEvent, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use tokio::sync::mpsc;

#[derive(Debug, Clone)]
pub enum WatchEventKind {
    Created,
    Modified,
    Renamed { from: PathBuf },
}

#[derive(Debug, Clone)]
pub struct WatchEvent {
    pub path: PathBuf,
    pub kind: WatchEventKind,
}

pub fn build_watcher(
    paths: &[PathBuf],
) -> notify::Result<(RecommendedWatcher, mpsc::Receiver<WatchEvent>)> {
    let (tx, rx) = mpsc::channel(256);

    let mut watcher = notify::recommended_watcher(move |res: notify::Result<NotifyEvent>| {
        let Ok(event) = res else { return };
        let kind = match &event.kind {
            EventKind::Create(_) => WatchEventKind::Created,
            EventKind::Modify(_) => WatchEventKind::Modified,
            EventKind::Remove(_) => return,
            _ => return,
        };
        for path in event.paths {
            if path.is_file() || path.is_dir() {
                let _ = tx.blocking_send(WatchEvent { path, kind: kind.clone() });
            }
        }
    })?;

    for path in paths {
        watcher.watch(path, RecursiveMode::NonRecursive)?;
    }

    Ok((watcher, rx))
}
