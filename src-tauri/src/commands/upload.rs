use crate::db::Database;
use crate::models::UploadFileResult;
use rusqlite::params;
use sha2::{Digest, Sha256};
use std::io::Read;
use tauri::{AppHandle, Manager, State};

#[tauri::command]
pub fn upload_file(app: AppHandle, db: State<Database>, path: String) -> Result<UploadFileResult, String> {
    let file_path = std::path::Path::new(&path);

    let original_name = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let extension = file_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase());

    let mime_type = extension
        .as_deref()
        .and_then(|ext| mime_guess::from_ext(ext).first_raw())
        .map(|m| m.to_string());

    let mut file = std::fs::File::open(&file_path)
        .map_err(|e| format!("Cannot open file: {e}"))?;
    let metadata = file
        .metadata()
        .map_err(|e| format!("Cannot read metadata: {e}"))?;
    let size = metadata.len() as i64;

    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 8192];
    loop {
        let n = file.read(&mut buffer).map_err(|e| format!("Read error: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }
    let checksum = format!("{:x}", hasher.finalize());
    let partial_checksum = if checksum.len() >= 32 {
        checksum[..32].to_string()
    } else {
        checksum.clone()
    };

    let files_dir = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?
        .join("files");
    std::fs::create_dir_all(&files_dir)
        .map_err(|e| format!("Cannot create files dir: {e}"))?;

    let dest_path = files_dir.join(&checksum);
    if !dest_path.exists() {
        std::fs::copy(&file_path, &dest_path)
            .map_err(|e| format!("Cannot copy file: {e}"))?;
    }

    let conn = db.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    conn.execute(
        "INSERT OR IGNORE INTO archive_blobs (checksum, partial_checksum, size, disk, path, mime_type, extension, original_name)
         VALUES (?1, ?2, ?3, 'local', ?4, ?5, ?6, ?7)",
        params![
            checksum,
            partial_checksum,
            size,
            dest_path.to_string_lossy().to_string(),
            mime_type,
            extension,
            original_name,
        ],
    )
    .map_err(|e| format!("Insert blob error: {e}"))?;

    let blob_id: i64 = conn.query_row(
        "SELECT id FROM archive_blobs WHERE checksum = ?1",
        params![checksum],
        |row| row.get(0),
    )
    .map_err(|e| format!("Query blob error: {e}"))?;

    Ok(UploadFileResult {
        id: blob_id,
        checksum,
        size,
        mime_type,
        extension,
        original_name,
    })
}
