use crate::db::Database;
use crate::similar;
use tauri::State;

#[tauri::command]
pub fn find_similar_images(
    db: State<Database>,
    threshold: Option<u32>,
) -> Result<Vec<similar::SimilarGroup>, String> {
    similar::find_similar_images(&db, threshold.unwrap_or(10))
}

#[tauri::command]
pub fn find_similar_audio(
    db: State<Database>,
) -> Result<Vec<similar::SimilarAudioGroup>, String> {
    similar::find_similar_audio(&db)
}
