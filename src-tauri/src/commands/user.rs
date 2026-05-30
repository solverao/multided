use crate::db::Database;
use crate::models::User;
use tauri::State;

#[tauri::command]
pub fn get_user(db: State<Database>) -> Result<User, String> {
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
