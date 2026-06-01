use crate::db::Database;
use crate::models::Archive;
use rusqlite::params;
use serde::{Deserialize, Serialize};
use tauri::State;

#[derive(Debug, Deserialize)]
pub struct UpdateArchiveInput {
    pub name: Option<String>,
    pub description: Option<String>,
    pub author: Option<String>,
    pub category_id: Option<i64>,
    pub status: Option<String>,
    pub version: Option<String>,
    pub is_public: Option<bool>,
}

#[tauri::command]
pub fn update_archive(
    db: State<Database>,
    id: i64,
    input: UpdateArchiveInput,
) -> Result<Archive, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

    if let Some(ref s) = input.status {
        if !["draft", "published", "archived"].contains(&s.as_str()) {
            return Err("Estado inválido".to_string());
        }
    }

    let mut sets = Vec::new();
    let mut vals: Vec<Box<dyn rusqlite::types::ToSql>> = Vec::new();

    sets.push("updated_at = datetime('now')".to_string());

    if let Some(ref name) = input.name {
        sets.push(format!("name = ?{}", vals.len() + 1));
        vals.push(Box::new(name.clone()));
    }
    if let Some(ref desc) = input.description {
        sets.push(format!("description = ?{}", vals.len() + 1));
        vals.push(Box::new(desc.clone()));
    }
    if let Some(ref author) = input.author {
        sets.push(format!("author = ?{}", vals.len() + 1));
        vals.push(Box::new(author.clone()));
    }
    if let Some(cid) = input.category_id {
        sets.push(format!("category_id = ?{}", vals.len() + 1));
        vals.push(Box::new(cid));
    }
    if let Some(ref status) = input.status {
        sets.push(format!("status = ?{}", vals.len() + 1));
        vals.push(Box::new(status.clone()));
        if status == "published" {
            sets.push("published_at = COALESCE(published_at, datetime('now'))".to_string());
        }
    }
    if let Some(ref ver) = input.version {
        sets.push(format!("version = ?{}", vals.len() + 1));
        vals.push(Box::new(ver.clone()));
    }
    if let Some(is_pub) = input.is_public {
        sets.push(format!("is_public = ?{}", vals.len() + 1));
        vals.push(Box::new(if is_pub { 1 } else { 0 }));
    }

    if sets.is_empty() {
        return Err("Sin campos para actualizar".to_string());
    }

    let vals_count = vals.len();
    vals.push(Box::new(id));

    let sql = format!(
        "UPDATE archives SET {} WHERE id = ?{} AND deleted_at IS NULL",
        sets.join(", "),
        vals_count + 1,
    );

    let params_refs: Vec<&dyn rusqlite::types::ToSql> = vals.iter().map(|v| v.as_ref()).collect();
    let affected = conn.execute(&sql, params_refs.as_slice())
        .map_err(|e| format!("Update error: {e}"))?;

    if affected == 0 {
        return Err("Archivo no encontrado".to_string());
    }

    drop(conn);
    crate::commands::archive::get_archive(db, id)
}

#[tauri::command]
pub fn toggle_favorite(db: State<Database>, archive_id: i64) -> Result<bool, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM favorites WHERE item_id = ?1",
            params![archive_id],
            |row| row.get(0),
        )
        .unwrap_or(false);

    if exists {
        conn.execute("DELETE FROM favorites WHERE item_id = ?1", params![archive_id])
            .map_err(|e| format!("Delete error: {e}"))?;
        Ok(false)
    } else {
        conn.execute("INSERT INTO favorites (item_id) VALUES (?1)", params![archive_id])
            .map_err(|e| format!("Insert error: {e}"))?;
        Ok(true)
    }
}

#[tauri::command]
pub fn get_favorites(db: State<Database>) -> Result<Vec<Archive>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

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
             JOIN favorites f ON f.item_id = a.id
             LEFT JOIN users u ON a.user_id = u.id
             LEFT JOIN categories c ON a.category_id = c.id
             WHERE a.deleted_at IS NULL
             ORDER BY f.created_at DESC",
        )
        .map_err(|e| format!("Query: {e}"))?;

    let items = stmt
        .query_map([], |row| {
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
        .map_err(|e| format!("Query: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(items)
}

#[tauri::command]
pub fn check_favorite(db: State<Database>, archive_id: i64) -> Result<bool, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    let exists: bool = conn
        .query_row(
            "SELECT COUNT(*) > 0 FROM favorites WHERE item_id = ?1",
            params![archive_id],
            |row| row.get(0),
        )
        .unwrap_or(false);
    Ok(exists)
}

#[derive(Debug, Serialize)]
pub struct TagWithCount {
    pub id: i64,
    pub context: String,
    pub name: String,
    pub color: Option<String>,
    pub count: i64,
}

#[tauri::command]
pub fn get_tags(
    db: State<Database>,
    context: Option<String>,
) -> Result<Vec<TagWithCount>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

    let ctx = context.unwrap_or_else(|| "archivos".to_string());

    let mut stmt = conn
        .prepare(
            "SELECT t.id, t.context, t.name, t.color,
                    (SELECT COUNT(*) FROM item_tags it WHERE it.tag_id = t.id) AS cnt
             FROM tags t
             WHERE t.context = ?1
             ORDER BY cnt DESC, t.name",
        )
        .map_err(|e| format!("Query: {e}"))?;

    let items = stmt
        .query_map(params![ctx], |row| {
            Ok(TagWithCount {
                id: row.get(0)?,
                context: row.get(1)?,
                name: row.get(2)?,
                color: row.get(3)?,
                count: row.get(4)?,
            })
        })
        .map_err(|e| format!("Query: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(items)
}

#[tauri::command]
pub fn create_tag(
    db: State<Database>,
    context: String,
    name: String,
    color: Option<String>,
) -> Result<i64, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    conn.execute(
        "INSERT OR IGNORE INTO tags (context, name, color) VALUES (?1, ?2, ?3)",
        params![context, name, color],
    )
    .map_err(|e| format!("Insert: {e}"))?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn delete_tag(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    conn.execute("DELETE FROM item_tags WHERE tag_id = ?1", params![id]).ok();
    conn.execute("DELETE FROM tags WHERE id = ?1", params![id])
        .map_err(|e| format!("Delete: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn assign_tag(db: State<Database>, tag_id: i64, archive_id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    conn.execute(
        "INSERT OR IGNORE INTO item_tags (item_id, tag_id) VALUES (?1, ?2)",
        params![archive_id, tag_id],
    )
    .map_err(|e| format!("Assign: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn unassign_tag(db: State<Database>, tag_id: i64, archive_id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    conn.execute(
        "DELETE FROM item_tags WHERE item_id = ?1 AND tag_id = ?2",
        params![archive_id, tag_id],
    )
    .map_err(|e| format!("Unassign: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn get_archives_by_tag(db: State<Database>, tag_id: i64) -> Result<Vec<Archive>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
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
             JOIN item_tags it ON it.item_id = a.id
             LEFT JOIN users u ON a.user_id = u.id
             LEFT JOIN categories c ON a.category_id = c.id
             WHERE it.tag_id = ?1 AND a.deleted_at IS NULL
             ORDER BY a.created_at DESC",
        )
        .map_err(|e| format!("Query: {e}"))?;

    let items = stmt
        .query_map(params![tag_id], |row| {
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
        .map_err(|e| format!("Query: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(items)
}

#[derive(Debug, Serialize)]
pub struct CollectionWithCount {
    pub id: i64,
    pub context: String,
    pub name: String,
    pub description: Option<String>,
    pub item_count: i64,
    pub created_at: String,
}

#[tauri::command]
pub fn get_collections(
    db: State<Database>,
    context: Option<String>,
) -> Result<Vec<CollectionWithCount>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    let ctx = context.unwrap_or_else(|| "archivos".to_string());

    let mut stmt = conn
        .prepare(
            "SELECT c.id, c.context, c.name, c.description,
                    (SELECT COUNT(*) FROM collection_items ci WHERE ci.collection_id = c.id) AS cnt,
                    c.created_at
             FROM collections c
             WHERE c.context = ?1
             ORDER BY c.created_at DESC",
        )
        .map_err(|e| format!("Query: {e}"))?;

    let items = stmt
        .query_map(params![ctx], |row| {
            Ok(CollectionWithCount {
                id: row.get(0)?,
                context: row.get(1)?,
                name: row.get(2)?,
                description: row.get(3)?,
                item_count: row.get(4)?,
                created_at: row.get(5)?,
            })
        })
        .map_err(|e| format!("Query: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(items)
}

#[tauri::command]
pub fn create_collection(
    db: State<Database>,
    context: String,
    name: String,
    description: Option<String>,
) -> Result<i64, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    conn.execute(
        "INSERT INTO collections (context, name, description) VALUES (?1, ?2, ?3)",
        params![context, name, description],
    )
    .map_err(|e| format!("Insert: {e}"))?;
    Ok(conn.last_insert_rowid())
}

#[tauri::command]
pub fn delete_collection(db: State<Database>, id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    conn.execute("DELETE FROM collection_items WHERE collection_id = ?1", params![id]).ok();
    conn.execute("DELETE FROM collections WHERE id = ?1", params![id])
        .map_err(|e| format!("Delete: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn add_to_collection(db: State<Database>, collection_id: i64, archive_id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    conn.execute(
        "INSERT OR IGNORE INTO collection_items (collection_id, item_id) VALUES (?1, ?2)",
        params![collection_id, archive_id],
    )
    .map_err(|e| format!("Insert: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn remove_from_collection(db: State<Database>, collection_id: i64, archive_id: i64) -> Result<(), String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    conn.execute(
        "DELETE FROM collection_items WHERE collection_id = ?1 AND item_id = ?2",
        params![collection_id, archive_id],
    )
    .map_err(|e| format!("Delete: {e}"))?;
    Ok(())
}

#[tauri::command]
pub fn get_collection_items(db: State<Database>, collection_id: i64) -> Result<Vec<Archive>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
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
             JOIN collection_items ci ON ci.item_id = a.id
             LEFT JOIN users u ON a.user_id = u.id
             LEFT JOIN categories c ON a.category_id = c.id
             WHERE ci.collection_id = ?1 AND a.deleted_at IS NULL
             ORDER BY ci.added_at DESC",
        )
        .map_err(|e| format!("Query: {e}"))?;

    let items = stmt
        .query_map(params![collection_id], |row| {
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
        .map_err(|e| format!("Query: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(items)
}

#[derive(Debug, Serialize)]
pub struct CollectionStats {
    pub total_archives: i64,
    pub total_size: i64,
    pub total_blobs: i64,
    pub by_type: Vec<TypeStat>,
    pub favorites: i64,
    pub tags: i64,
    pub collections: i64,
    pub recent_count: i64,
}

#[derive(Debug, Serialize)]
pub struct TypeStat {
    pub r#type: String,
    pub count: i64,
    pub size: i64,
}

#[tauri::command]
pub fn get_stats(db: State<Database>) -> Result<CollectionStats, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

    let total_archives: i64 = conn
        .query_row("SELECT COUNT(*) FROM archives WHERE deleted_at IS NULL", [], |r| r.get(0))
        .unwrap_or(0);

    let total_size: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(b.size), 0) FROM archive_blobs b
             JOIN archives a ON a.archive_blob_id = b.id
             WHERE a.deleted_at IS NULL AND b.deleted_at IS NULL",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let total_blobs: i64 = conn
        .query_row("SELECT COUNT(*) FROM archive_blobs WHERE deleted_at IS NULL", [], |r| r.get(0))
        .unwrap_or(0);

    let favorites: i64 = conn
        .query_row("SELECT COUNT(*) FROM favorites", [], |r| r.get(0))
        .unwrap_or(0);

    let tags: i64 = conn
        .query_row("SELECT COUNT(*) FROM tags", [], |r| r.get(0))
        .unwrap_or(0);

    let collections: i64 = conn
        .query_row("SELECT COUNT(*) FROM collections", [], |r| r.get(0))
        .unwrap_or(0);

    let recent_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM archives WHERE deleted_at IS NULL AND created_at > datetime('now', '-7 days')",
            [],
            |r| r.get(0),
        )
        .unwrap_or(0);

    let mut stmt = conn
        .prepare(
            "SELECT a.type, COUNT(*), COALESCE(SUM(b.size), 0)
             FROM archives a
             LEFT JOIN archive_blobs b ON a.archive_blob_id = b.id AND b.deleted_at IS NULL
             WHERE a.deleted_at IS NULL
             GROUP BY a.type
             ORDER BY COUNT(*) DESC",
        )
        .map_err(|e| format!("Query: {e}"))?;

    let by_type = stmt
        .query_map([], |row| {
            Ok(TypeStat {
                r#type: row.get(0)?,
                count: row.get(1)?,
                size: row.get(2)?,
            })
        })
        .map_err(|e| format!("Query: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(CollectionStats {
        total_archives,
        total_size,
        total_blobs,
        by_type,
        favorites,
        tags,
        collections,
        recent_count,
    })
}

#[derive(Debug, Serialize)]
pub struct SearchResult {
    pub id: i64,
    pub name: String,
    pub r#type: String,
    pub category_name: Option<String>,
    pub status: String,
    pub extension: Option<String>,
    pub size: Option<i64>,
}

#[tauri::command]
pub fn search(db: State<Database>, query: String) -> Result<Vec<SearchResult>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;
    let pattern = format!("%{}%", query);

    let mut stmt = conn
        .prepare(
            "SELECT a.id, a.name, a.type, c.name, a.status, b.extension, b.size
             FROM archives a
             LEFT JOIN categories c ON a.category_id = c.id
             LEFT JOIN archive_blobs b ON a.archive_blob_id = b.id AND b.deleted_at IS NULL
             WHERE a.deleted_at IS NULL
               AND (a.name LIKE ?1 OR a.description LIKE ?1 OR a.author LIKE ?1 OR a.slug LIKE ?1)
             ORDER BY a.created_at DESC
             LIMIT 200",
        )
        .map_err(|e| format!("Query: {e}"))?;

    let items = stmt
        .query_map(params![pattern], |row| {
            Ok(SearchResult {
                id: row.get(0)?,
                name: row.get(1)?,
                r#type: row.get(2)?,
                category_name: row.get(3)?,
                status: row.get(4)?,
                extension: row.get(5)?,
                size: row.get(6)?,
            })
        })
        .map_err(|e| format!("Query: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    Ok(items)
}
