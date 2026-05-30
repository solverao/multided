use crate::models::FileMetadata;
use sha2::{Digest, Sha256};
use std::io::Read;

#[tauri::command]
pub fn compute_checksum(path: String) -> Result<FileMetadata, String> {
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
