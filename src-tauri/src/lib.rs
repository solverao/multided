mod commands;
mod db;
mod models;
mod utils;

use commands::archive::*;
use commands::category::*;
use commands::checksum::*;
use commands::dedup::*;
use commands::upload::*;
use commands::user::*;
use db::Database;
use tauri::Manager;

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
