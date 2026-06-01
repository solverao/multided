use crate::parsers::{self, MediaMeta};
use crate::parsers::{
    audio::parse_audio, image::parse_image, print3d::parse_3d, video::parse_video,
};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

#[derive(Debug, Clone)]
pub struct FileEntry {
    pub path: PathBuf,
    pub size: u64,
    pub mtime: i64,
    pub extension: String,
}

#[derive(Debug, Clone)]
pub struct ProcessedFile {
    pub path: PathBuf,
    pub size: u64,
    pub mtime: i64,
    pub extension: String,
    pub original_name: String,
    pub checksum: String,
    pub partial_checksum: String,
    pub mime_type: Option<String>,
    pub metadata: Option<MediaMeta>,
    pub media_type: String,
}

pub fn collect_files(root: &Path, recursive: bool) -> Vec<FileEntry> {
    let mut entries = Vec::new();

    let mut walker = walkdir::WalkDir::new(root)
        .follow_links(false);
    if !recursive {
        walker = walker.max_depth(1);
    }

    for entry in walker.into_iter().filter_map(|e| e.ok()) {
        if !entry.file_type().is_file() {
            continue;
        }

        let path = entry.path().to_path_buf();
        let metadata = match fs::metadata(&path) {
            Ok(m) => m,
            Err(_) => continue,
        };

        let size = metadata.len();
        let mtime = metadata
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let extension = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();

        entries.push(FileEntry {
            path,
            size,
            mtime,
            extension,
        });
    }

    entries
}

pub fn process_file(entry: &FileEntry) -> Option<ProcessedFile> {
    let path = &entry.path;

    let original_name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string();

    let mime_type = if entry.extension.is_empty() {
        None
    } else {
        mime_guess::from_ext(&entry.extension)
            .first_raw()
            .map(|m| m.to_string())
    };

    let media_type = parsers::guess_media_type(&entry.extension);

    let (checksum, partial_checksum) = match hash_file(path) {
        Ok(h) => h,
        Err(_) => return None,
    };

    let metadata = if entry.size > 0 {
        match media_type {
            "imagen" => parse_image(path)
                .map(MediaMeta::Image)
                .ok(),
            "audio" => parse_audio(path)
                .map(MediaMeta::Audio)
                .ok(),
            "video" => parse_video(path)
                .map(MediaMeta::Video)
                .ok(),
            "modelo_3d" => parse_3d(path)
                .map(MediaMeta::ThreeD)
                .ok(),
            _ => None,
        }
    } else {
        None
    };

    Some(ProcessedFile {
        path: path.clone(),
        size: entry.size,
        mtime: entry.mtime,
        extension: entry.extension.clone(),
        original_name,
        checksum,
        partial_checksum,
        mime_type,
        metadata,
        media_type: media_type.to_string(),
    })
}

pub fn hash_file(path: &Path) -> Result<(String, String), String> {
    let mut file = fs::File::open(path).map_err(|e| format!("Cannot open: {e}"))?;
    let metadata = file.metadata().map_err(|e| format!("Metadata: {e}"))?;
    let size = metadata.len();

    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 65536];

    if size > 100_000_000 {
        let mut bytes_read: u64 = 0;
        let head_limit = 4_194_304; // 4 MB
        while bytes_read < head_limit {
            let n = file
                .read(&mut buffer)
                .map_err(|e| format!("Read: {e}"))?;
            if n == 0 {
                break;
            }
            let take = n.min((head_limit - bytes_read) as usize);
            hasher.update(&buffer[..take]);
            bytes_read += take as u64;
            if bytes_read >= head_limit {
                break;
            }
        }

        let tail_limit = 4_194_304;
        let seek_pos = if size > tail_limit {
            size - tail_limit
        } else {
            bytes_read
        };
        if seek_pos > bytes_read {
            std::io::Seek::seek(
                &mut file,
                std::io::SeekFrom::Start(seek_pos),
            )
            .map_err(|e| format!("Seek: {e}"))?;
        }

        loop {
            let n = file
                .read(&mut buffer)
                .map_err(|e| format!("Read: {e}"))?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }

        hasher.update(&size.to_le_bytes());
    } else {
        loop {
            let n = file
                .read(&mut buffer)
                .map_err(|e| format!("Read: {e}"))?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }
    }

    let checksum = format!("{:x}", hasher.finalize());
    let partial = if checksum.len() >= 32 {
        checksum[..32].to_string()
    } else {
        checksum.clone()
    };

    Ok((checksum, partial))
}
