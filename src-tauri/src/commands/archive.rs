use crate::commands::category::category_to_type;
use crate::db::Database;
use crate::models::{Archive, ArchiveBlob, CreateArchiveInput, Paginated};
use crate::utils::slugify;
use rusqlite::params;
use tauri::State;

#[tauri::command]
pub fn get_archives(
    db: State<Database>,
    category_id: Option<i64>,
    status: Option<String>,
    page: Option<i64>,
    per_page: Option<i64>,
    include_children: Option<bool>,
) -> Result<Paginated<Archive>, String> {
    let page = page.unwrap_or(1).max(1);
    let per_page = per_page.unwrap_or(20).max(1).min(100);
    let offset = (page - 1) * per_page;

    let conn = db.0.lock().map_err(|e| format!("Lock error: {e}"))?;

    let mut conditions = vec!["a.deleted_at IS NULL".to_string()];
    let mut bind_values: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    if let Some(ref cid) = category_id {
        conditions.push(format!("a.category_id = ?{}", bind_values.len() + 1));
        bind_values.push(Box::new(*cid));
    }
    if let Some(ref s) = status {
        conditions.push(format!("a.status = ?{}", bind_values.len() + 1));
        bind_values.push(Box::new(s.clone()));
    }
    if !include_children.unwrap_or(false) {
        conditions.push("a.parent_id IS NULL".to_string());
    }

    let where_clause = conditions.join(" AND ");

    let count_sql = format!("SELECT COUNT(*) FROM archives a WHERE {where_clause}");
    let total: i64 = {
        let mut count_stmt = conn.prepare(&count_sql).map_err(|e| format!("Query error: {e}"))?;
        let params_refs: Vec<&dyn rusqlite::types::ToSql> = bind_values.iter().map(|v| v.as_ref()).collect();
        count_stmt.query_row(params_refs.as_slice(), |row| row.get(0))
            .map_err(|e| format!("Query error: {e}"))?
    };

    let query_sql = format!(
        "SELECT a.id, a.user_id, u.name, a.category_id, c.name,
                a.parent_id, a.archive_blob_id,
                a.type, a.slug, a.name, a.description, a.meta_data, a.author,
                a.content_created_at, a.version, a.is_public, a.is_featured,
                a.status, a.views_count, a.downloads_count, a.likes_count,
                a.published_at, a.archived_at, a.created_at, a.updated_at,
                (SELECT COUNT(*) FROM archives child WHERE child.parent_id = a.id AND child.deleted_at IS NULL) AS child_count
         FROM archives a
         LEFT JOIN users u ON a.user_id = u.id
         LEFT JOIN categories c ON a.category_id = c.id
         WHERE {where_clause}
         ORDER BY a.created_at DESC
         LIMIT ?{} OFFSET ?{}",
        bind_values.len() + 1,
        bind_values.len() + 2,
    );

    bind_values.push(Box::new(per_page));
    bind_values.push(Box::new(offset));

    let mut stmt = conn.prepare(&query_sql).map_err(|e| format!("Query error: {e}"))?;
    let params_refs: Vec<&dyn rusqlite::types::ToSql> = bind_values.iter().map(|v| v.as_ref()).collect();

    let items: Vec<Archive> = stmt
        .query_map(params_refs.as_slice(), |row| {
            Ok(Archive {
                id: row.get(0)?,
                user_id: row.get(1)?,
                user_name: row.get(2)?,
                category_id: row.get(3)?,
                category_name: row.get(4)?,
                parent_id: row.get(5)?,
                archive_blob_id: row.get(6)?,
                blob: None,
                r#type: row.get(7)?,
                slug: row.get(8)?,
                name: row.get(9)?,
                description: row.get(10)?,
                meta_data: row.get(11)?,
                author: row.get(12)?,
                content_created_at: row.get(13)?,
                version: row.get(14)?,
                is_public: row.get::<_, i64>(15)? != 0,
                is_featured: row.get::<_, i64>(16)? != 0,
                status: row.get(17)?,
                views_count: row.get(18)?,
                downloads_count: row.get(19)?,
                likes_count: row.get(20)?,
                published_at: row.get(21)?,
                archived_at: row.get(22)?,
                created_at: row.get(23)?,
                updated_at: row.get(24)?,
                child_count: row.get(25)?,
            })
        })
        .map_err(|e| format!("Query error: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(Paginated {
        items,
        total,
        page,
        per_page,
    })
}

#[tauri::command]
pub fn get_archive(db: State<Database>, id: i64) -> Result<Archive, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {e}"))?;

    let mut archive: Archive = conn.query_row(
        "SELECT a.id, a.user_id, u.name, a.category_id, c.name,
                a.parent_id, a.archive_blob_id,
                a.type, a.slug, a.name, a.description, a.meta_data, a.author,
                a.content_created_at, a.version, a.is_public, a.is_featured,
                a.status, a.views_count, a.downloads_count, a.likes_count,
                a.published_at, a.archived_at, a.created_at, a.updated_at,
                (SELECT COUNT(*) FROM archives child WHERE child.parent_id = a.id AND child.deleted_at IS NULL) AS child_count
         FROM archives a
         LEFT JOIN users u ON a.user_id = u.id
         LEFT JOIN categories c ON a.category_id = c.id
         WHERE a.id = ?1 AND a.deleted_at IS NULL",
        params![id],
        |row| {
            Ok(Archive {
                id: row.get(0)?,
                user_id: row.get(1)?,
                user_name: row.get(2)?,
                category_id: row.get(3)?,
                category_name: row.get(4)?,
                parent_id: row.get(5)?,
                archive_blob_id: row.get(6)?,
                blob: None,
                r#type: row.get(7)?,
                slug: row.get(8)?,
                name: row.get(9)?,
                description: row.get(10)?,
                meta_data: row.get(11)?,
                author: row.get(12)?,
                content_created_at: row.get(13)?,
                version: row.get(14)?,
                is_public: row.get::<_, i64>(15)? != 0,
                is_featured: row.get::<_, i64>(16)? != 0,
                status: row.get(17)?,
                views_count: row.get(18)?,
                downloads_count: row.get(19)?,
                likes_count: row.get(20)?,
                published_at: row.get(21)?,
                archived_at: row.get(22)?,
                created_at: row.get(23)?,
                updated_at: row.get(24)?,
                child_count: row.get(25)?,
            })
        },
    )
    .map_err(|e| format!("Archive not found: {e}"))?;

    if let Some(blob_id) = archive.archive_blob_id {
        archive.blob = conn.query_row(
            "SELECT id, checksum, partial_checksum, size, disk, path, mime_type, extension, original_name, width, height, duration
             FROM archive_blobs WHERE id = ?1 AND deleted_at IS NULL",
            params![blob_id],
            |row| {
                Ok(ArchiveBlob {
                    id: row.get(0)?,
                    checksum: row.get(1)?,
                    partial_checksum: row.get(2)?,
                    size: row.get(3)?,
                    disk: row.get(4)?,
                    path: row.get(5)?,
                    mime_type: row.get(6)?,
                    extension: row.get(7)?,
                    original_name: row.get(8)?,
                    width: row.get(9)?,
                    height: row.get(10)?,
                    duration: row.get(11)?,
                })
            },
        )
        .ok();
    }

    Ok(archive)
}

#[tauri::command]
pub fn create_archive(db: State<Database>, input: CreateArchiveInput) -> Result<Archive, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {e}"))?;

    let user_id: i64 = conn
        .query_row(
            "SELECT id FROM users WHERE deleted_at IS NULL ORDER BY id LIMIT 1",
            [],
            |row| row.get(0),
        )
        .map_err(|e| format!("No users found: {e}"))?;

    let archive_type = match &input.r#type {
        Some(t) if !t.is_empty() => t.clone(),
        _ => {
            if let Some(cid) = input.category_id {
                category_to_type(&conn, cid)?
            } else {
                return Err("Selecciona una categoría antes de guardar".to_string());
            }
        }
    };

    let mut slug = slugify(&input.name);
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

    let version = input.version.unwrap_or_else(|| "1.0".to_string());
    let status = input.status.unwrap_or_else(|| "draft".to_string());
    let is_public = if input.is_public.unwrap_or(false) { 1 } else { 0 };

    conn.execute(
        "INSERT INTO archives (user_id, category_id, archive_blob_id, parent_id, type, slug, name, description, meta_data, author, version, content_created_at, status, is_public)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            user_id,
            input.category_id,
            input.archive_blob_id,
            input.parent_id,
            archive_type,
            slug,
            input.name,
            input.description,
            input.meta_data,
            input.author,
            version,
            input.content_created_at,
            status,
            is_public,
        ],
    )
    .map_err(|e| format!("Insert error: {e}"))?;

    let id = conn.last_insert_rowid();
    drop(conn);

    get_archive(db, id)
}

#[derive(Debug, serde::Serialize, Clone)]
pub struct ArchiveDetail {
    pub id: i64,
    pub user_id: i64,
    pub user_name: Option<String>,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub parent_id: Option<i64>,
    pub archive_blob_id: Option<i64>,
    pub blob: Option<ArchiveBlob>,
    pub r#type: String,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub meta_data: Option<String>,
    pub author: Option<String>,
    pub content_created_at: Option<String>,
    pub version: String,
    pub is_public: bool,
    pub is_featured: bool,
    pub status: String,
    pub views_count: i64,
    pub downloads_count: i64,
    pub likes_count: i64,
    pub published_at: Option<String>,
    pub archived_at: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub child_count: Option<i64>,
    pub image_meta: Option<serde_json::Value>,
    pub audio_meta: Option<serde_json::Value>,
    pub video_meta: Option<serde_json::Value>,
    pub model_3d_meta: Option<serde_json::Value>,
}

#[tauri::command]
pub fn get_archive_detail(db: State<Database>, id: i64) -> Result<ArchiveDetail, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {e}"))?;

    let mut archive: ArchiveDetail = {
        let mut stmt = conn
            .prepare(
                "SELECT a.id, a.user_id, u.name, a.category_id, c.name,
                        a.parent_id, a.archive_blob_id,
                        a.type, a.slug, a.name, a.description, a.meta_data, a.author,
                        a.content_created_at, a.version, a.is_public, a.is_featured,
                        a.status, a.views_count, a.downloads_count, a.likes_count,
                        a.published_at, a.archived_at, a.created_at, a.updated_at,
                        (SELECT COUNT(*) FROM archives child WHERE child.parent_id = a.id AND child.deleted_at IS NULL) AS child_count
                 FROM archives a
                 LEFT JOIN users u ON a.user_id = u.id
                 LEFT JOIN categories c ON a.category_id = c.id
                 WHERE a.id = ?1 AND a.deleted_at IS NULL",
            )
            .map_err(|e| format!("Query: {e}"))?;

        stmt.query_row(params![id], |row| {
            Ok(ArchiveDetail {
                id: row.get(0)?,
                user_id: row.get(1)?,
                user_name: row.get(2)?,
                category_id: row.get(3)?,
                category_name: row.get(4)?,
                parent_id: row.get(5)?,
                archive_blob_id: row.get(6)?,
                blob: None,
                r#type: row.get(7)?,
                slug: row.get(8)?,
                name: row.get(9)?,
                description: row.get(10)?,
                meta_data: row.get(11)?,
                author: row.get(12)?,
                content_created_at: row.get(13)?,
                version: row.get(14)?,
                is_public: row.get::<_, i64>(15)? != 0,
                is_featured: row.get::<_, i64>(16)? != 0,
                status: row.get(17)?,
                views_count: row.get(18)?,
                downloads_count: row.get(19)?,
                likes_count: row.get(20)?,
                published_at: row.get(21)?,
                archived_at: row.get(22)?,
                created_at: row.get(23)?,
                updated_at: row.get(24)?,
                child_count: row.get(25)?,
                image_meta: None,
                audio_meta: None,
                video_meta: None,
                model_3d_meta: None,
            })
        })
        .map_err(|e| format!("Archive not found: {e}"))?
    };

    if let Some(blob_id) = archive.archive_blob_id {
        archive.blob = conn
            .query_row(
                "SELECT id, checksum, partial_checksum, size, disk, path, mime_type, extension, original_name, width, height, duration
                 FROM archive_blobs WHERE id = ?1 AND deleted_at IS NULL",
                params![blob_id],
                |row| {
                    Ok(ArchiveBlob {
                        id: row.get(0)?,
                        checksum: row.get(1)?,
                        partial_checksum: row.get(2)?,
                        size: row.get(3)?,
                        disk: row.get(4)?,
                        path: row.get(5)?,
                        mime_type: row.get(6)?,
                        extension: row.get(7)?,
                        original_name: row.get(8)?,
                        width: row.get(9)?,
                        height: row.get(10)?,
                        duration: row.get(11)?,
                    })
                },
            )
            .ok();

        if let Ok(row) = conn.query_row(
            "SELECT width, height, phash, exif_make, exif_model, exif_iso, exif_aperture, exif_shutter, exif_focal, color_space
             FROM meta_image WHERE blob_id = ?1",
            params![blob_id],
            |row| {
                Ok(serde_json::json!({
                    "width": row.get::<_, Option<i64>>(0)?,
                    "height": row.get::<_, Option<i64>>(1)?,
                    "phash": row.get::<_, Option<String>>(2)?,
                    "exif_make": row.get::<_, Option<String>>(3)?,
                    "exif_model": row.get::<_, Option<String>>(4)?,
                    "exif_iso": row.get::<_, Option<i32>>(5)?,
                    "exif_aperture": row.get::<_, Option<f64>>(6)?,
                    "exif_shutter": row.get::<_, Option<String>>(7)?,
                    "exif_focal": row.get::<_, Option<f64>>(8)?,
                    "color_space": row.get::<_, Option<String>>(9)?,
                }))
            },
        ) {
            archive.image_meta = Some(row);
        }

        if let Ok(row) = conn.query_row(
            "SELECT title, artist, album, duration_secs, bitrate_kbps, sample_rate, channels, codec
             FROM meta_audio WHERE blob_id = ?1",
            params![blob_id],
            |row| {
                Ok(serde_json::json!({
                    "title": row.get::<_, Option<String>>(0)?,
                    "artist": row.get::<_, Option<String>>(1)?,
                    "album": row.get::<_, Option<String>>(2)?,
                    "duration_secs": row.get::<_, Option<f64>>(3)?,
                    "bitrate_kbps": row.get::<_, Option<i32>>(4)?,
                    "sample_rate": row.get::<_, Option<i32>>(5)?,
                    "channels": row.get::<_, Option<i32>>(6)?,
                    "codec": row.get::<_, Option<String>>(7)?,
                }))
            },
        ) {
            archive.audio_meta = Some(row);
        }

        if let Ok(row) = conn.query_row(
            "SELECT duration_secs, width, height, codec_video, codec_audio, fps
             FROM meta_video WHERE blob_id = ?1",
            params![blob_id],
            |row| {
                Ok(serde_json::json!({
                    "duration_secs": row.get::<_, Option<f64>>(0)?,
                    "width": row.get::<_, Option<i32>>(1)?,
                    "height": row.get::<_, Option<i32>>(2)?,
                    "codec_video": row.get::<_, Option<String>>(3)?,
                    "codec_audio": row.get::<_, Option<String>>(4)?,
                    "fps": row.get::<_, Option<f64>>(5)?,
                }))
            },
        ) {
            archive.video_meta = Some(row);
        }

        if let Ok(row) = conn.query_row(
            "SELECT triangles, vertices, volume_mm3, surface_area_mm2, width_mm, height_mm, depth_mm
             FROM meta_3d WHERE blob_id = ?1",
            params![blob_id],
            |row| {
                Ok(serde_json::json!({
                    "triangles": row.get::<_, Option<i64>>(0)?,
                    "vertices": row.get::<_, Option<i64>>(1)?,
                    "volume_mm3": row.get::<_, Option<f64>>(2)?,
                    "surface_area_mm2": row.get::<_, Option<f64>>(3)?,
                    "width_mm": row.get::<_, Option<f64>>(4)?,
                    "height_mm": row.get::<_, Option<f64>>(5)?,
                    "depth_mm": row.get::<_, Option<f64>>(6)?,
                }))
            },
        ) {
            archive.model_3d_meta = Some(row);
        }
    }

    Ok(archive)
}

#[tauri::command]
pub fn delete_archive(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {e}"))?;

    let affected = conn
        .execute(
            "UPDATE archives SET deleted_at = datetime('now') WHERE id = ?1 AND deleted_at IS NULL",
            params![id],
        )
        .map_err(|e| format!("Delete error: {e}"))?;

    if affected == 0 {
        return Err("Archivo no encontrado".to_string());
    }

    Ok(())
}
