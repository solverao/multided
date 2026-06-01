use crate::db::Database;
use crate::models::{VerifyFileStatus, VerifyResult};
use sha2::Digest;
use std::io::Read;
use tauri::{AppHandle, Emitter, State};

#[tauri::command]
pub fn verify_integrity(
    app: AppHandle,
    db: State<Database>,
    prune: Option<bool>,
) -> Result<VerifyResult, String> {
    let prune = prune.unwrap_or(false);
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.name, b.id, b.checksum, b.path, b.size
             FROM archive_blobs b
             JOIN archives a ON a.archive_blob_id = b.id
             WHERE b.deleted_at IS NULL AND a.deleted_at IS NULL
             ORDER BY b.id",
        )
        .map_err(|e| format!("Query: {e}"))?;

    let rows: Vec<(i64, String, i64, String, String, i64)> = stmt
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
            ))
        })
        .map_err(|e| format!("Query: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    let total = rows.len() as u64;
    let mut ok = 0u64;
    let mut missing = 0u64;
    let mut modified = 0u64;
    let mut files: Vec<VerifyFileStatus> = Vec::new();

    for (i, row) in rows.iter().enumerate() {
        let (archive_id, archive_name, blob_id, checksum, path, size) = row;

        let _ = app.emit(
            "verify:progress",
            serde_json::json!({
                "checked": i as u64 + 1,
                "total": total,
                "current": archive_name,
            }),
        );

        let target = std::path::Path::new(path);
        if !target.exists() {
            missing += 1;
            files.push(VerifyFileStatus {
                archive_id: *archive_id,
                archive_name: archive_name.clone(),
                blob_id: *blob_id,
                status: "missing".to_string(),
            });
            if prune {
                conn.execute(
                    "UPDATE archive_blobs SET deleted_at = datetime('now') WHERE id = ?1",
                    rusqlite::params![blob_id],
                )
                .ok();
            }
            continue;
        }

        let disk_size = target.metadata().ok().map(|m| m.len() as i64).unwrap_or(0);
        if disk_size != *size {
            modified += 1;
            files.push(VerifyFileStatus {
                archive_id: *archive_id,
                archive_name: archive_name.clone(),
                blob_id: *blob_id,
                status: "modified".to_string(),
            });
            if prune {
                conn.execute(
                    "UPDATE archive_blobs SET deleted_at = datetime('now') WHERE id = ?1",
                    rusqlite::params![blob_id],
                )
                .ok();
            }
            continue;
        }

        let current_hash = match hash_file_quick(target) {
            Ok(h) => h,
            Err(_) => {
                modified += 1;
                files.push(VerifyFileStatus {
                    archive_id: *archive_id,
                    archive_name: archive_name.clone(),
                    blob_id: *blob_id,
                    status: "modified".to_string(),
                });
                continue;
            }
        };

        if current_hash != *checksum {
            modified += 1;
            files.push(VerifyFileStatus {
                archive_id: *archive_id,
                archive_name: archive_name.clone(),
                blob_id: *blob_id,
                status: "modified".to_string(),
            });
            if prune {
                conn.execute(
                    "UPDATE archive_blobs SET deleted_at = datetime('now') WHERE id = ?1",
                    rusqlite::params![blob_id],
                )
                .ok();
            }
        } else {
            ok += 1;
        }
    }

    Ok(VerifyResult {
        total,
        ok,
        missing,
        modified,
        files,
    })
}

fn hash_file_quick(path: &std::path::Path) -> Result<String, String> {
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("Cannot open: {e}"))?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf).map_err(|e| format!("Read: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}
