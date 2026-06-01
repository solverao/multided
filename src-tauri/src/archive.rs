use std::io::Read;
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct ArchiveEntry {
    pub path: String,
    pub size: u64,
    pub original_name: String,
    pub extension: String,
    pub is_file: bool,
}

pub fn list_zip_entries(path: &Path) -> Result<Vec<ArchiveEntry>, String> {
    let file = std::fs::File::open(path)
        .map_err(|e| format!("Cannot open ZIP: {e}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Cannot read ZIP: {e}"))?;

    let mut entries = Vec::new();
    let limit = 5000;
    let count = archive.len().min(limit);

    for i in 0..count {
        let entry = archive
            .by_index(i)
            .map_err(|e| format!("ZIP entry error: {e}"))?;

        if entry.is_dir() {
            continue;
        }

        let name = entry.name().to_string();
        let size = entry.size();
        let ext = Path::new(&name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        entries.push(ArchiveEntry {
            path: name.clone(),
            size,
            original_name: Path::new(&name)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string(),
            extension: ext,
            is_file: true,
        });
    }

    Ok(entries)
}

pub fn extract_zip_entry_to_memory(
    path: &Path,
    entry_path: &str,
) -> Result<Vec<u8>, String> {
    let file = std::fs::File::open(path)
        .map_err(|e| format!("Cannot open ZIP: {e}"))?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| format!("Cannot read ZIP: {e}"))?;

    let mut entry = archive
        .by_name(entry_path)
        .map_err(|e| format!("Cannot find ZIP entry '{}': {}", entry_path, e))?;

    let mut buf = Vec::with_capacity(entry.size() as usize);
    entry
        .read_to_end(&mut buf)
        .map_err(|e| format!("Cannot read ZIP entry: {e}"))?;

    Ok(buf)
}

pub fn list_7z_entries(path: &Path) -> Result<Vec<ArchiveEntry>, String> {
    let _ = sevenz_rust::SevenZReader::open(path, sevenz_rust::Password::empty())
        .map_err(|e| format!("Cannot open 7z: {e}"))?;
    Ok(Vec::new())
}

pub fn extract_7z_entry_to_memory(
    _path: &Path,
    _entry_path: &str,
) -> Result<Vec<u8>, String> {
    Err("7z extraction not yet supported".to_string())
}

pub fn list_rar_entries(path: &Path) -> Result<Vec<ArchiveEntry>, String> {
    let output = Command::new("unrar")
        .args(["vt", "-v"])
        .arg(path)
        .output()
        .map_err(|e| format!("Cannot run unrar: {e}"))?;

    if !output.status.success() {
        return Ok(Vec::new());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut entries = Vec::new();
    let limit = 5000;
    let mut count = 0;

    for line in stdout.lines() {
        if count >= limit {
            break;
        }

        let trimmed = line.trim();
        if trimmed.is_empty() || !trimmed.contains(':') {
            continue;
        }

        let name = trimmed.to_string();
        let ext = Path::new(&name)
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        entries.push(ArchiveEntry {
            path: name.clone(),
            size: 0,
            original_name: Path::new(&name)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("")
                .to_string(),
            extension: ext,
            is_file: true,
        });

        count += 1;
    }

    Ok(entries)
}

pub fn extract_rar_entry_to_memory(
    _path: &Path,
    _entry_path: &str,
) -> Result<Vec<u8>, String> {
    Err("RAR extraction not yet supported".to_string())
}

pub fn list_archive_entries(
    path: &Path,
) -> Result<Vec<ArchiveEntry>, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "zip" => list_zip_entries(path),
        "7z" => list_7z_entries(path),
        "rar" => list_rar_entries(path),
        _ => Ok(Vec::new()),
    }
}
