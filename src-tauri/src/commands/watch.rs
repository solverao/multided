use crate::db::Database;
use crate::scanner::FileEntry;
use crate::scanner::process_file;
use crate::indexer::Indexer;
use notify::RecursiveMode;
use notify::Watcher;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Emitter, Manager};

static WATCH_ACTIVE: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn stop_watching() -> Result<(), String> {
    if !WATCH_ACTIVE.swap(false, Ordering::SeqCst) {
        return Err("No hay vigilancia activa".to_string());
    }
    Ok(())
}

#[tauri::command]
pub fn watch_directory(
    app: AppHandle,
    path: String,
    debounce: Option<u64>,
) -> Result<(), String> {
    if WATCH_ACTIVE.swap(true, Ordering::SeqCst) {
        WATCH_ACTIVE.store(false, Ordering::SeqCst);
        return Err("Ya hay una vigilancia activa".to_string());
    }

    let debounce_secs = debounce.unwrap_or(2).max(1);
    let watch_path = PathBuf::from(&path);

    if !watch_path.is_dir() {
        WATCH_ACTIVE.store(false, Ordering::SeqCst);
        return Err("Ruta no válida".to_string());
    }

    let app_handle = app.clone();
    let debounce_dur = std::time::Duration::from_secs(debounce_secs);

    tauri::async_runtime::spawn(async move {
        let _ = app_handle.emit("watch:started", serde_json::json!({ "path": path }));

        let mut last_event = std::time::Instant::now()
            .checked_sub(debounce_dur * 2)
            .unwrap_or(std::time::Instant::now());
        let mut pending: Vec<PathBuf> = Vec::new();

        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();

        let mut watcher = match notify::recommended_watcher(
            move |event: Result<notify::Event, notify::Error>| {
                let _ = tx.send(event);
            },
        ) {
            Ok(w) => w,
            Err(e) => {
                let _ = app_handle.emit("watch:error", serde_json::json!({ "error": e.to_string() }));
                WATCH_ACTIVE.store(false, Ordering::SeqCst);
                return;
            }
        };

        if let Err(e) = watcher.watch(&watch_path, RecursiveMode::Recursive) {
            let _ = app_handle.emit("watch:error", serde_json::json!({ "error": e.to_string() }));
            WATCH_ACTIVE.store(false, Ordering::SeqCst);
            return;
        }

        loop {
            if !WATCH_ACTIVE.load(Ordering::Relaxed) {
                break;
            }

            let timeout = tokio::time::sleep(std::time::Duration::from_millis(500));
            tokio::select! {
                maybe_event = rx.recv() => {
                    match maybe_event {
                        Some(Ok(event)) => {
                            for path in &event.paths {
                                if path.is_file() {
                                    pending.push(path.clone());
                                }
                            }
                        }
                        Some(Err(_)) => {}
                        None => break,
                    }
                }
                _ = timeout => {}
            }

            let now = std::time::Instant::now();
            if !pending.is_empty() && now.duration_since(last_event) >= debounce_dur {
                let files: Vec<_> = pending.drain(..).collect();
                last_event = now;

                let db = app_handle.state::<Database>();
                let indexer = Indexer::new();

                for path in &files {
                    if !WATCH_ACTIVE.load(Ordering::Relaxed) {
                        break;
                    }

                    let metadata = match std::fs::metadata(path) {
                        Ok(m) => m,
                        Err(_) => continue,
                    };
                    if !metadata.is_file() {
                        continue;
                    }

                    let size = metadata.len();
                    let mtime = metadata
                        .modified()
                        .ok()
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);

                    let extension = path
                        .extension()
                        .and_then(|e| e.to_str())
                        .unwrap_or("")
                        .to_lowercase();

                    let entry = FileEntry {
                        path: path.clone(),
                        size,
                        mtime,
                        extension,
                    };

                    if let Some(pf) = process_file(&entry) {
                        let _ = indexer.index_file(&app_handle, &db, &pf, None);
                    }
                }

                let stats = indexer.get_stats();
                let _ = app_handle.emit("watch:indexed", serde_json::json!({
                    "count": files.len() as u64,
                    "stats": stats,
                }));
            }
        }

        let _ = watcher.unwatch(&watch_path);
        WATCH_ACTIVE.store(false, Ordering::SeqCst);
    });

    Ok(())
}
