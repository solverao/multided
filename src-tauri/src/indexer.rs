use crate::commands::category::category_to_type;
use crate::db::Database;
use crate::models::ScanStats;
use crate::parsers::{AudioMeta, ImageMeta, MediaMeta, ThreeDMeta, VideoMeta};
use crate::scanner::ProcessedFile;
use crate::utils::slugify;
use rusqlite::params;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter};

pub struct Indexer {
    pub stats: Mutex<ScanStats>,
}

impl Indexer {
    pub fn new() -> Self {
        Self {
            stats: Mutex::new(ScanStats {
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
            }),
        }
    }

    pub fn index_file(
        &self,
        app: &AppHandle,
        db: &Database,
        file: &ProcessedFile,
        category_id: Option<i64>,
    ) -> Result<(), String> {
        let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

        let mut stats = self.stats.lock().map_err(|e| format!("Lock: {e}"))?;

        match (|| -> Result<(), String> {
            let user_id: i64 = conn
                .query_row(
                    "SELECT id FROM users WHERE deleted_at IS NULL ORDER BY id LIMIT 1",
                    [],
                    |row| row.get(0),
                )
                .map_err(|e| format!("No users: {e}"))?;

            let dest_path = std::path::Path::new("")
                .join("files")
                .join(&file.checksum);

            let blob_exists: bool = conn
                .query_row(
                    "SELECT COUNT(*) > 0 FROM archive_blobs WHERE checksum = ?1",
                    params![file.checksum],
                    |row| row.get(0),
                )
                .unwrap_or(false);

            let blob_id: i64 = if blob_exists {
                conn.query_row(
                    "SELECT id FROM archive_blobs WHERE checksum = ?1",
                    params![file.checksum],
                    |row| row.get(0),
                )
                .map_err(|e| format!("Blob query: {e}"))?
            } else {
                conn.execute(
                    "INSERT INTO archive_blobs (checksum, partial_checksum, size, disk, path, mime_type, extension, original_name, mtime)
                     VALUES (?1, ?2, ?3, 'local', ?4, ?5, ?6, ?7, ?8)",
                    params![
                        file.checksum,
                        file.partial_checksum,
                        file.size as i64,
                        dest_path.to_string_lossy().to_string(),
                        file.mime_type,
                        file.extension,
                        file.original_name,
                        file.mtime,
                    ],
                )
                .map_err(|e| format!("Blob insert: {e}"))?;
                conn.last_insert_rowid()
            };

            let archive_type = if let Some(cid) = category_id {
                category_to_type(&conn, cid).unwrap_or_else(|_| file.media_type.clone())
            } else {
                file.media_type.clone()
            };

            let mut slug = slugify(&file.original_name);
            let slug_base = slug.clone();
            let mut counter = 1;
            loop {
                let exists: bool = conn
                    .query_row(
                        "SELECT COUNT(*) > 0 FROM archives WHERE user_id = ?1 AND slug = ?2 AND deleted_at IS NULL",
                        params![user_id, slug],
                        |row| row.get(0),
                    )
                    .unwrap_or(false);
                if !exists {
                    break;
                }
                counter += 1;
                slug = format!("{}-{}", slug_base, counter);
            }

            conn.execute(
                "INSERT INTO archives (user_id, category_id, archive_blob_id, type, slug, name, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'published')",
                params![user_id, category_id, blob_id, archive_type, slug, file.original_name],
            )
            .map_err(|e| format!("Archive insert: {e}"))?;

            let archive_id = conn.last_insert_rowid();

            if let Some(ref meta) = file.metadata {
                match meta {
                    MediaMeta::Image(m) => insert_image_meta(&conn, blob_id, m)?,
                    MediaMeta::Audio(m) => insert_audio_meta(&conn, blob_id, m)?,
                    MediaMeta::Video(m) => insert_video_meta(&conn, blob_id, m)?,
                    MediaMeta::ThreeD(m) => insert_3d_meta(&conn, blob_id, m)?,
                }
            }

            let _ = archive_id;

            match file.media_type.as_str() {
                "imagen" => stats.images += 1,
                "video" => stats.videos += 1,
                "audio" => stats.audios += 1,
                "modelo_3d" => stats.models_3d += 1,
                "comprimido" => stats.archives += 1,
                _ => stats.others += 1,
            }

            stats.files_indexed += 1;
            stats.bytes_processed += file.size;

            Ok(())
        })() {
            Ok(()) => {}
            Err(e) => {
                let _ = app.emit("scan:warning", serde_json::json!({
                    "file": file.path.to_string_lossy(),
                    "error": e,
                }));
            }
        }

        stats.files_processed += 1;

        let _ = app.emit(
            "scan:progress",
            serde_json::json!({
                "files_found": stats.files_found,
                "files_processed": stats.files_processed,
                "bytes_processed": stats.bytes_processed,
                "current_file": file.path.to_string_lossy().to_string(),
                "phase": "indexing",
            }),
        );

        Ok(())
    }

    pub fn get_stats(&self) -> ScanStats {
        self.stats.lock().map(|s| s.clone()).unwrap_or(ScanStats {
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
        })
    }
}

fn insert_image_meta(
    conn: &rusqlite::Connection,
    blob_id: i64,
    m: &ImageMeta,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO meta_image (blob_id, width, height, phash, exif_make, exif_model, exif_iso, exif_aperture, exif_shutter, exif_focal, color_space)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            blob_id,
            m.width as i64,
            m.height as i64,
            m.phash,
            m.exif_make,
            m.exif_model,
            m.exif_iso,
            m.exif_aperture,
            m.exif_shutter,
            m.exif_focal,
            m.color_space,
        ],
    )
    .map_err(|e| format!("meta_image insert: {e}"))?;
    Ok(())
}

fn insert_audio_meta(
    conn: &rusqlite::Connection,
    blob_id: i64,
    m: &AudioMeta,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO meta_audio (blob_id, title, artist, album, duration_secs, bitrate_kbps, sample_rate, channels, codec)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            blob_id,
            m.title,
            m.artist,
            m.album,
            m.duration_secs,
            m.bitrate_kbps,
            m.sample_rate,
            m.channels,
            m.codec,
        ],
    )
    .map_err(|e| format!("meta_audio insert: {e}"))?;
    Ok(())
}

fn insert_video_meta(
    conn: &rusqlite::Connection,
    blob_id: i64,
    m: &VideoMeta,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO meta_video (blob_id, duration_secs, width, height, codec_video, codec_audio, fps)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            blob_id,
            m.duration_secs,
            m.width,
            m.height,
            m.codec_video,
            m.codec_audio,
            m.fps,
        ],
    )
    .map_err(|e| format!("meta_video insert: {e}"))?;
    Ok(())
}

fn insert_3d_meta(
    conn: &rusqlite::Connection,
    blob_id: i64,
    m: &ThreeDMeta,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO meta_3d (blob_id, triangles, vertices, volume_mm3, surface_area_mm2, width_mm, height_mm, depth_mm)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            blob_id,
            m.triangles,
            m.vertices,
            m.volume_mm3,
            m.surface_area_mm2,
            m.width_mm,
            m.height_mm,
            m.depth_mm,
        ],
    )
    .map_err(|e| format!("meta_3d insert: {e}"))?;
    Ok(())
}
