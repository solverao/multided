use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Clone)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub avatar_url: Option<String>,
    pub is_active: bool,
    pub created_at: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub parent_id: Option<i64>,
    pub sort_order: i64,
    pub is_active: bool,
    pub description: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct CategoryTree {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub icon: Option<String>,
    pub parent_id: Option<i64>,
    pub sort_order: i64,
    pub is_active: bool,
    pub description: Option<String>,
    pub children: Vec<CategoryTree>,
}

#[derive(Debug, Serialize, Clone)]
pub struct ArchiveBlob {
    pub id: i64,
    pub checksum: String,
    pub partial_checksum: Option<String>,
    pub size: i64,
    pub disk: String,
    pub path: String,
    pub mime_type: Option<String>,
    pub extension: Option<String>,
    pub original_name: Option<String>,
    pub width: Option<i64>,
    pub height: Option<i64>,
    pub duration: Option<i64>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Archive {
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
}


#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateArchiveInput {
    #[serde(rename = "type")]
    pub r#type: Option<String>,
    pub name: String,
    pub description: Option<String>,
    pub category_id: Option<i64>,
    pub meta_data: Option<String>,
    pub author: Option<String>,
    pub version: Option<String>,
    pub content_created_at: Option<String>,
    pub status: Option<String>,
    pub is_public: Option<bool>,
    pub archive_blob_id: Option<i64>,
    pub parent_id: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct UploadFileResult {
    pub id: i64,
    pub checksum: String,
    pub size: i64,
    pub mime_type: Option<String>,
    pub extension: Option<String>,
    pub original_name: String,
}

#[derive(Debug, Serialize)]
pub struct FileMetadata {
    pub checksum: String,
    pub size: i64,
    pub mime_type: Option<String>,
    pub extension: Option<String>,
    pub original_name: String,
    pub path: String,
}

#[derive(Debug, Serialize)]
pub struct Paginated<T: Serialize> {
    pub items: Vec<T>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
}

#[derive(Debug, Serialize, Clone)]
pub struct DuplicateArchiveRef {
    pub id: i64,
    pub name: String,
    pub category_name: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct DuplicateInfo {
    pub blob_id: i64,
    pub existing_archives: Vec<DuplicateArchiveRef>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Tag {
    pub id: i64,
    pub context: String,
    pub name: String,
    pub color: Option<String>,
}

#[derive(Debug, Serialize, Clone)]
pub struct Collection {
    pub id: i64,
    pub context: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct ScanStats {
    pub files_found: u64,
    pub files_processed: u64,
    pub files_indexed: u64,
    pub files_skipped: u64,
    pub files_duplicate: u64,
    pub bytes_processed: u64,
    pub images: u64,
    pub videos: u64,
    pub audios: u64,
    pub models_3d: u64,
    pub archives: u64,
    pub others: u64,
}

#[derive(Debug, Serialize, Clone)]
pub struct ScanProgress {
    pub files_found: u64,
    pub files_processed: u64,
    pub bytes_processed: u64,
    pub current_file: String,
    pub phase: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct ScanResult {
    pub stats: ScanStats,
    pub path: String,
    pub duration_secs: f64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanOptions {
    pub path: String,
    #[serde(default)]
    pub recursive: bool,
    #[serde(default = "default_true")]
    pub no_archives: bool,
    pub category_id: Option<i64>,
}

fn default_true() -> bool {
    false
}

#[derive(Debug, Serialize, Clone)]
pub struct VerifyFileStatus {
    pub archive_id: i64,
    pub archive_name: String,
    pub blob_id: i64,
    pub status: String,
}

#[derive(Debug, Serialize, Clone)]
pub struct VerifyResult {
    pub total: u64,
    pub ok: u64,
    pub missing: u64,
    pub modified: u64,
    pub files: Vec<VerifyFileStatus>,
}
