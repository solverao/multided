use crate::db::Database;
use crate::models::{Category, CategoryTree};
use rusqlite::params;
use tauri::State;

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

pub fn category_to_type(db: &rusqlite::Connection, category_id: i64) -> Result<String, String> {
    let mut current_id = category_id;
    loop {
        let row = db
            .query_row(
                "SELECT name, parent_id FROM categories WHERE id = ?1 AND deleted_at IS NULL",
                params![current_id],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, Option<i64>>(1)?)),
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
pub fn get_categories(db: State<Database>) -> Result<Vec<CategoryTree>, String> {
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
