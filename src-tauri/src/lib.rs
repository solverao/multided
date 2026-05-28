mod db;
mod models;

use db::Database;
use models::*;
use rusqlite::params;
use sha2::{Digest, Sha256};
use std::io::Read;
use tauri::Manager;

fn slugify(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c == '-' { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

fn build_category_tree(categories: &[Category]) -> Vec<CategoryTree> {
    let mut roots: Vec<CategoryTree> = Vec::new();
    for cat in categories {
        if cat.parent_id.is_none() {
            let node = CategoryTree {
                id: cat.id,
                name: cat.name.clone(),
                slug: cat.slug.clone(),
                icon: cat.icon.clone(),
                parent_id: None,
                sort_order: cat.sort_order,
                is_active: cat.is_active,
                description: cat.description.clone(),
                children: build_children(cat.id, categories),
            };
            roots.push(node);
        }
    }
    roots.sort_by_key(|c| c.sort_order);
    roots
}

fn build_children(parent_id: i64, categories: &[Category]) -> Vec<CategoryTree> {
    let mut children: Vec<CategoryTree> = Vec::new();
    for cat in categories {
        if cat.parent_id == Some(parent_id) {
            let node = CategoryTree {
                id: cat.id,
                name: cat.name.clone(),
                slug: cat.slug.clone(),
                icon: cat.icon.clone(),
                parent_id: cat.parent_id,
                sort_order: cat.sort_order,
                is_active: cat.is_active,
                description: cat.description.clone(),
                children: build_children(cat.id, categories),
            };
            children.push(node);
        }
    }
    children.sort_by_key(|c| c.sort_order);
    children
}

fn category_to_type(db: &rusqlite::Connection, category_id: i64) -> Result<String, String> {
    let mut current_id = category_id;
    loop {
        let row = db
            .query_row(
                "SELECT name, parent_id FROM categories WHERE id = ?1 AND deleted_at IS NULL",
                params![current_id],
                |row| {
                    Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?))
                },
            )
            .map_err(|e| format!("Category not found: {e}"))?;

        let (name, parent_id) = row;
        if parent_id.is_none() {
            return Ok(match name.as_str() {
                "3D" => "modelo_3d",
                "Video" => "video",
                "Audio" => "audio",
                "2D" => "imagen",
                "Software y Código" => "software",
                "Documentos" => "documento",
                _ => "otro",
            }
            .to_string());
        }
        current_id = parent_id.unwrap();
    }
}

#[tauri::command]
fn get_user(db: tauri::State<Database>) -> Result<User, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    conn.query_row(
        "SELECT id, name, email, avatar_url, is_active, created_at
         FROM users WHERE deleted_at IS NULL ORDER BY id LIMIT 1",
        [],
        |row| {
            Ok(User {
                id: row.get(0)?,
                name: row.get(1)?,
                email: row.get(2)?,
                avatar_url: row.get(3)?,
                is_active: row.get::<_, i64>(4)? != 0,
                created_at: row.get(5)?,
            })
        },
    )
    .map_err(|e| format!("Query error: {e}"))
}

#[tauri::command]
fn get_categories(db: tauri::State<Database>) -> Result<Vec<CategoryTree>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock error: {e}"))?;
    let mut stmt = conn
        .prepare(
            "SELECT id, name, slug, icon, parent_id, sort_order, is_active, description, created_at
             FROM categories WHERE deleted_at IS NULL ORDER BY sort_order, name",
        )
        .map_err(|e| format!("Query error: {e}"))?;

    let categories: Vec<Category> = stmt
        .query_map([], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                slug: row.get(2)?,
                icon: row.get(3)?,
                parent_id: row.get(4)?,
                sort_order: row.get(5)?,
                is_active: row.get::<_, i64>(6)? != 0,
                description: row.get(7)?,
                created_at: row.get(8)?,
            })
        })
        .map_err(|e| format!("Query error: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(build_category_tree(&categories))
}

#[tauri::command]
fn get_archives(
    db: tauri::State<Database>,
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
fn get_archive(db: tauri::State<Database>, id: i64) -> Result<Archive, String> {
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
fn compute_checksum(path: String) -> Result<FileMetadata, String> {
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

    Ok(FileMetadata {
        checksum,
        size,
        mime_type,
        extension,
        original_name,
        path,
    })
}

#[tauri::command]
fn upload_file(app: tauri::AppHandle, db: tauri::State<Database>, path: String) -> Result<UploadFileResult, String> {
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

#[tauri::command]
fn create_archive(db: tauri::State<Database>, input: CreateArchiveInput) -> Result<Archive, String> {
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

#[tauri::command]
fn check_duplicate(db: tauri::State<Database>, checksum: String) -> Result<Option<DuplicateInfo>, String> {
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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let db_path = app
                .path()
                .app_data_dir()
                .map_err(|e| e.to_string())?
                .join("multided.db");

            let database = Database::init(&db_path)?;
            app.manage(database);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_user,
            get_categories,
            get_archives,
            get_archive,
            compute_checksum,
            upload_file,
            create_archive,
            check_duplicate,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
