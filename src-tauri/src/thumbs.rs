use image::GenericImageView;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct ThumbOptions {
    pub size: u32,
    pub quality: u8,
    pub force: bool,
}

impl Default for ThumbOptions {
    fn default() -> Self {
        Self {
            size: 256,
            quality: 85,
            force: false,
        }
    }
}

pub fn thumbs_dir(app_data: &Path) -> PathBuf {
    app_data.join("thumbs")
}

pub fn thumb_path(app_data: &Path, checksum: &str) -> PathBuf {
    let prefix = &checksum[..2.min(checksum.len())];
    thumbs_dir(app_data).join(prefix).join(format!("{}.jpg", checksum))
}

pub fn generate_image_thumb(
    source: &Path,
    dest: &Path,
    opts: &ThumbOptions,
) -> Result<(), String> {
    if dest.exists() && !opts.force {
        return Ok(());
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create thumb dir: {e}"))?;
    }

    let img = image::open(source).map_err(|e| format!("Cannot open image: {e}"))?;

    let (w, h) = img.dimensions();
    let (nw, nh) = if w > h {
        (opts.size, (h as f64 * opts.size as f64 / w as f64) as u32)
    } else {
        ((w as f64 * opts.size as f64 / h as f64) as u32, opts.size)
    };

    let thumb = img.resize_exact(nw, nh, image::imageops::FilterType::Lanczos3);
    thumb
        .save(dest)
        .map_err(|e| format!("Cannot save thumb: {e}"))?;

    Ok(())
}

pub fn generate_video_thumb(
    source: &Path,
    dest: &Path,
    opts: &ThumbOptions,
) -> Result<(), String> {
    if dest.exists() && !opts.force {
        return Ok(());
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create thumb dir: {e}"))?;
    }

    let size_str = format!("{}x{}", opts.size, opts.size);

    let output = Command::new("ffmpeg")
        .args([
            "-y",
            "-ss", "5",
            "-i",
        ])
        .arg(source)
        .args([
            "-vframes", "1",
            "-q:v", &opts.quality.to_string(),
            "-vf", &format!("scale={}:-1", size_str),
        ])
        .arg(dest)
        .output()
        .map_err(|_| "ffmpeg not available".to_string())?;

    if !output.status.success() {
        return Err("ffmpeg failed to generate thumbnail".to_string());
    }

    Ok(())
}

pub fn generate_3d_thumb(
    source: &Path,
    dest: &Path,
    opts: &ThumbOptions,
) -> Result<(), String> {
    if dest.exists() && !opts.force {
        return Ok(());
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("Cannot create thumb dir: {e}"))?;
    }

    let result = Command::new("stl-thumb")
        .args(["-s", &opts.size.to_string()])
        .arg(source)
        .arg(dest)
        .output();

    match result {
        Ok(output) if output.status.success() => Ok(()),
        _ => {
            if dest.exists() {
                std::fs::remove_file(dest).ok();
            }
            Err("stl-thumb not available".to_string())
        }
    }
}
