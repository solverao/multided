use crate::db::Database;
use crate::models::{DuplicateArchiveRef, DuplicateInfo};
use rusqlite::params;
use tauri::State;

#[tauri::command]
pub fn check_duplicate(db: State<Database>, checksum: String) -> Result<Option<DuplicateInfo>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {e}"))?;

    let blob_id: Option<i64> = conn
        .query_row(
            "SELECT id FROM archive_blobs WHERE checksum = ?1 AND deleted_at IS NULL",
            params![checksum],
            |row| row.get(0),
        )
        .ok();

    match blob_id {
        None => Ok(None),
        Some(bid) => {
            let mut stmt = conn
                .prepare(
                    "SELECT a.id, a.name, c.name
                     FROM archives a
                     LEFT JOIN categories c ON a.category_id = c.id
                     WHERE a.archive_blob_id = ?1 AND a.deleted_at IS NULL
                     ORDER BY a.created_at DESC",
                )
                .map_err(|e| format!("Query error: {e}"))?;

            let existing: Vec<DuplicateArchiveRef> = stmt
                .query_map(params![bid], |row| {
                    Ok(DuplicateArchiveRef {
                        id: row.get(0)?,
                        name: row.get(1)?,
                        category_name: row.get(2)?,
                    })
                })
                .map_err(|e| format!("Query error: {e}"))?
                .filter_map(|r| r.ok())
                .collect();

            Ok(Some(DuplicateInfo {
                blob_id: bid,
                existing_archives: existing,
            }))
        }
    }
}
