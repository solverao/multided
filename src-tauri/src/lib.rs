mod archive;
mod commands;
mod db;
mod indexer;
mod models;
mod parsers;
mod scanner;
mod similar;
mod thumbs;
mod utils;

use commands::archive::*;
use commands::category::*;
use commands::checksum::*;
use commands::dedup::*;
use commands::org::*;
use commands::scanner::*;
use commands::similar::*;
use commands::thumb::*;
use commands::upload::*;
use commands::user::*;
use commands::verify::*;
use commands::watch::*;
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
            get_archive_detail,
            delete_archive,
            update_archive,
            compute_checksum,
            upload_file,
            create_archive,
            check_duplicate,
            scan_directory,
            get_scan_status,
            cancel_scan,
            generate_thumbnails,
            get_thumbnail_path,
            read_thumbnail_base64,
            find_similar_images,
            find_similar_audio,
            verify_integrity,
            watch_directory,
            stop_watching,
            toggle_favorite,
            get_favorites,
            check_favorite,
            get_tags,
            create_tag,
            delete_tag,
            assign_tag,
            unassign_tag,
            get_archives_by_tag,
            get_collections,
            create_collection,
            delete_collection,
            add_to_collection,
            remove_from_collection,
            get_collection_items,
            get_stats,
            search,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
