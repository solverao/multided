use crate::thumbs::{self, ThumbOptions};
use crate::db::Database;
use tauri::{AppHandle, Emitter, Manager, State};

#[derive(serde::Deserialize)]
pub struct ThumbInput {
    pub tipo: Option<String>,
    pub size: Option<u32>,
    pub quality: Option<u8>,
    pub force: Option<bool>,
}

#[tauri::command]
pub fn generate_thumbnails(
    app: AppHandle,
    db: State<Database>,
    input: ThumbInput,
) -> Result<serde_json::Value, String> {
    let opts = ThumbOptions {
        size: input.size.unwrap_or(256),
        quality: input.quality.unwrap_or(85),
        force: input.force.unwrap_or(false),
    };

    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

    let mut sql = String::from(
        "SELECT b.id, b.checksum, b.path, b.extension, b.mime_type
         FROM archive_blobs b
         JOIN archives a ON a.archive_blob_id = b.id
         WHERE b.deleted_at IS NULL AND a.deleted_at IS NULL",
    );

    if let Some(ref t) = input.tipo {
        match t.as_str() {
            "imagen" => sql.push_str(" AND (b.mime_type LIKE 'image/%')"),
            "video" => sql.push_str(" AND (b.mime_type LIKE 'video/%')"),
            "3d" => sql.push_str(" AND b.extension IN ('stl', 'obj', '3mf')"),
            _ => {}
        }
    }

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| format!("Query: {e}"))?;

    let rows: Vec<(i64, String, String, String, String)> = stmt
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .map_err(|e| format!("Query: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    let total = rows.len() as u64;
    let mut generated = 0u64;
    let mut skipped = 0u64;
    let mut errors = 0u64;

    for (i, row) in rows.iter().enumerate() {
        let (_blob_id, checksum, path, extension, mime_type) = row;

        let dest = thumbs::thumb_path(&app_data, checksum);

        let _ = app.emit(
            "thumb:progress",
            serde_json::json!({
                "done": i as u64 + 1,
                "total": total,
                "generated": generated,
                "skipped": skipped,
                "errors": errors,
            }),
        );

        let source = std::path::Path::new(path);

        let result = if mime_type.starts_with("image/") {
            thumbs::generate_image_thumb(source, &dest, &opts)
        } else if mime_type.starts_with("video/") {
            thumbs::generate_video_thumb(source, &dest, &opts)
        } else if extension == "stl" || extension == "obj" || extension == "3mf" {
            thumbs::generate_3d_thumb(source, &dest, &opts)
        } else {
            continue;
        };

        match result {
            Ok(()) => {
                if dest.exists() && !opts.force {
                    skipped += 1;
                } else {
                    generated += 1;
                }
            }
            Err(_) => {
                errors += 1;
            }
        }
    }

    Ok(serde_json::json!({
        "total": total,
        "generated": generated,
        "skipped": skipped,
        "errors": errors,
    }))
}

#[tauri::command]
pub fn get_thumbnail_path(
    app: AppHandle,
    checksum: String,
) -> Result<Option<String>, String> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    let path = thumbs::thumb_path(&app_data, &checksum);
    if path.exists() {
        Ok(Some(path.to_string_lossy().to_string()))
    } else {
        Ok(None)
    }
}

#[tauri::command]
pub fn read_thumbnail_base64(
    app: AppHandle,
    checksum: String,
) -> Result<Option<String>, String> {
    let app_data = app
        .path()
        .app_data_dir()
        .map_err(|e| e.to_string())?;

    let path = thumbs::thumb_path(&app_data, &checksum);
    if !path.exists() {
        return Ok(None);
    }

    let data = std::fs::read(&path)
        .map_err(|e| format!("Cannot read thumb: {e}"))?;

    let b64 = base64_encode(&data);
    Ok(Some(format!("data:image/jpeg;base64,{}", b64)))
}

fn base64_encode(data: &[u8]) -> String {
    let alphabet: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    let mut remaining = data.len();
    let mut idx = 0;

    while remaining >= 3 {
        let b0 = data[idx] as u32;
        let b1 = data[idx + 1] as u32;
        let b2 = data[idx + 2] as u32;
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(alphabet[((triple >> 18) & 0x3F) as usize] as char);
        result.push(alphabet[((triple >> 12) & 0x3F) as usize] as char);
        result.push(alphabet[((triple >> 6) & 0x3F) as usize] as char);
        result.push(alphabet[(triple & 0x3F) as usize] as char);
        idx += 3;
        remaining -= 3;
    }

    if remaining == 2 {
        let b0 = data[idx] as u32;
        let b1 = data[idx + 1] as u32;
        let pair = (b0 << 16) | (b1 << 8);
        result.push(alphabet[((pair >> 18) & 0x3F) as usize] as char);
        result.push(alphabet[((pair >> 12) & 0x3F) as usize] as char);
        result.push(alphabet[((pair >> 6) & 0x3F) as usize] as char);
        result.push('=');
    } else if remaining == 1 {
        let b0 = data[idx] as u32;
        result.push(alphabet[((b0 >> 2) & 0x3F) as usize] as char);
        result.push(alphabet[((b0 << 4) & 0x3F) as usize] as char);
        result.push('=');
        result.push('=');
    }

    result
}
