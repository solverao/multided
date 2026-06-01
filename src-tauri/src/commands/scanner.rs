use crate::archive;
use crate::db::Database;
use crate::models::{ScanOptions, ScanResult};
use crate::scanner::{collect_files, process_file, ProcessedFile};
use crate::indexer::Indexer;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use tauri::{AppHandle, Emitter, Manager, State};

static SCAN_ACTIVE: AtomicBool = AtomicBool::new(false);
static CANCEL_SCAN: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn get_scan_status() -> Result<serde_json::Value, String> {
    Ok(serde_json::json!({
        "active": SCAN_ACTIVE.load(Ordering::SeqCst),
    }))
}

#[tauri::command]
pub fn cancel_scan() -> Result<(), String> {
    if !SCAN_ACTIVE.load(Ordering::SeqCst) {
        return Err("No hay escaneo activo para cancelar".to_string());
    }
    CANCEL_SCAN.store(true, Ordering::SeqCst);
    Ok(())
}

#[tauri::command]
pub fn scan_directory(
    app: AppHandle,
    options: ScanOptions,
) -> Result<(), String> {
    if SCAN_ACTIVE.swap(true, Ordering::SeqCst) {
        SCAN_ACTIVE.store(false, Ordering::SeqCst);
        return Err("Ya hay un escaneo en curso".to_string());
    }
    CANCEL_SCAN.store(false, Ordering::SeqCst);

    let path = std::path::PathBuf::from(&options.path);
    if !path.is_dir() {
        SCAN_ACTIVE.store(false, Ordering::SeqCst);
        return Err("La ruta no es un directorio válido".to_string());
    }

    let app_handle = app.clone();

    tauri::async_runtime::spawn(async move {
        let result = run_scan(&path, &options, &app_handle);
        let _ = app_handle.emit("scan:complete", &result);
        SCAN_ACTIVE.store(false, Ordering::SeqCst);
        CANCEL_SCAN.store(false, Ordering::SeqCst);
    });

    Ok(())
}

fn is_cancelled() -> bool {
    CANCEL_SCAN.load(Ordering::Relaxed)
}

fn run_scan(
    root: &std::path::Path,
    options: &ScanOptions,
    app: &AppHandle,
) -> ScanResult {
    let start = Instant::now();
    let db: State<Database> = app.state();

    let _ = app.emit(
        "scan:progress",
        serde_json::json!({
            "files_found": 0,
            "files_processed": 0,
            "bytes_processed": 0,
            "current_file": "",
            "phase": "walking",
        }),
    );

    let entries = collect_files(root, options.recursive);
    let total_files = entries.len() as u64;

    let _ = app.emit(
        "scan:progress",
        serde_json::json!({
            "files_found": total_files,
            "files_processed": 0,
            "bytes_processed": 0,
            "current_file": "",
            "phase": "processing",
        }),
    );

    let mut all_files: Vec<ProcessedFile> = Vec::new();
    let mut archive_files: Vec<(ProcessedFile, Vec<ProcessedFile>)> = Vec::new();

    for entry in &entries {
        if is_cancelled() {
            break;
        }

        if crate::parsers::is_archive_ext(&entry.extension) && !options.no_archives {
            if let Ok(archive_entries) = archive::list_archive_entries(&entry.path) {
                let mut child_files = Vec::new();

                for ae in &archive_entries {
                    if is_cancelled() {
                        break;
                    }

                    let ext = ae.extension.clone();
                    let original_name = ae.original_name.clone();
                    let size = ae.size;

                    let mtime = std::fs::metadata(&entry.path)
                        .ok()
                        .and_then(|m| m.modified().ok())
                        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);

                    let mime_type = if ext.is_empty() {
                        None
                    } else {
                        mime_guess::from_ext(&ext).first_raw().map(|m| m.to_string())
                    };

                    let media_type = crate::parsers::guess_media_type(&ext);

                    let file_data = archive::extract_zip_entry_to_memory(
                        &entry.path,
                        &ae.path,
                    );

                    if let Ok(data) = file_data {
                        let checksum = compute_hash_from_bytes(&data);
                        let partial = if checksum.len() >= 32 {
                            checksum[..32].to_string()
                        } else {
                            checksum.clone()
                        };

                        let meta = if size > 0 {
                            match media_type {
                                "imagen" => {
                                    crate::parsers::image::parse_image_from_bytes(&data)
                                        .ok()
                                        .map(crate::parsers::MediaMeta::Image)
                                }
                                _ => None,
                            }
                        } else {
                            None
                        };

                        child_files.push(ProcessedFile {
                            path: std::path::PathBuf::from(&ae.path),
                            size,
                            mtime,
                            extension: ext.clone(),
                            original_name,
                            checksum,
                            partial_checksum: partial,
                            mime_type,
                            metadata: meta,
                            media_type: media_type.to_string(),
                        });
                    }
                }

                if let Some(parent) = process_file(entry) {
                    archive_files.push((parent, child_files));
                }
            }
        } else {
            if let Some(pf) = process_file(entry) {
                all_files.push(pf);
            }
        }
    }

    if is_cancelled() {
        return ScanResult {
            stats: crate::models::ScanStats {
                files_found: 0,
                files_processed: 0,
                files_indexed: 0,
                files_skipped: 0,
                files_duplicate: 0,
                bytes_processed: 0,
                images: 0,
                videos: 0,
                audios: 0,
                models_3d: 0,
                archives: 0,
                others: 0,
            },
            path: root.to_string_lossy().to_string(),
            duration_secs: 0.0,
        };
    }

    let indexer = Indexer::new();
    {
        let mut stats = indexer.stats.lock().unwrap();
        stats.files_found = total_files
            + archive_files.len() as u64
            + archive_files
                .iter()
                .map(|(_, c)| c.len() as u64)
                .sum::<u64>();
    }

    for file in &all_files {
        if is_cancelled() {
            break;
        }
        let _ = indexer.index_file(app, &*db, file, options.category_id);
    }

    for (parent, children) in &archive_files {
        if is_cancelled() {
            break;
        }

        if let Some(pf) = process_file(&crate::scanner::FileEntry {
            path: parent.path.clone(),
            size: parent.size,
            mtime: parent.mtime,
            extension: parent.extension.clone(),
        }) {
            let mut parent_with_meta = pf;
            parent_with_meta.media_type = "comprimido".to_string();
            let _ = indexer.index_file(app, &*db, &parent_with_meta, options.category_id);
        }

        for child in children {
            if is_cancelled() {
                break;
            }
            let _ = indexer.index_file(app, &*db, child, options.category_id);
        }
    }

    let stats = indexer.get_stats();
    let duration = start.elapsed().as_secs_f64();

    let _ = app.emit(
        "scan:progress",
        serde_json::json!({
            "files_found": stats.files_found,
            "files_processed": stats.files_processed,
            "bytes_processed": stats.bytes_processed,
            "current_file": "",
            "phase": "complete",
        }),
    );

    if let Ok(conn) = db.0.lock() {
        let _ = conn.execute(
            "INSERT OR REPLACE INTO indexed_paths (path, last_scan_at, file_count, dir_count)
             VALUES (?1, datetime('now'), ?2, 0)",
            rusqlite::params![
                root.to_string_lossy().to_string(),
                stats.files_indexed as i64
            ],
        );
    }

    ScanResult {
        stats: stats.clone(),
        path: root.to_string_lossy().to_string(),
        duration_secs: duration,
    }
}

fn compute_hash_from_bytes(data: &[u8]) -> String {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    hasher.update(data);
    hasher.update(&(data.len() as u64).to_le_bytes());
    format!("{:x}", hasher.finalize())
}
