pub mod audio;
pub mod image;
pub mod print3d;
pub mod video;

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct ImageMeta {
    pub width: u32,
    pub height: u32,
    pub phash: Option<String>,
    pub exif_make: Option<String>,
    pub exif_model: Option<String>,
    pub exif_iso: Option<i32>,
    pub exif_aperture: Option<f64>,
    pub exif_shutter: Option<String>,
    pub exif_focal: Option<f64>,
    pub color_space: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct AudioMeta {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration_secs: Option<f64>,
    pub bitrate_kbps: Option<i32>,
    pub sample_rate: Option<i32>,
    pub channels: Option<i32>,
    pub codec: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct VideoMeta {
    pub duration_secs: Option<f64>,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub codec_video: Option<String>,
    pub codec_audio: Option<String>,
    pub fps: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ThreeDMeta {
    pub triangles: Option<i64>,
    pub vertices: Option<i64>,
    pub volume_mm3: Option<f64>,
    pub surface_area_mm2: Option<f64>,
    pub width_mm: Option<f64>,
    pub height_mm: Option<f64>,
    pub depth_mm: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "meta")]
pub enum MediaMeta {
    Image(ImageMeta),
    Audio(AudioMeta),
    Video(VideoMeta),
    ThreeD(ThreeDMeta),
}

pub fn guess_media_type(extension: &str) -> &'static str {
    let ext = extension.to_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "png" | "webp" | "tiff" | "tif" | "bmp" | "gif" | "avif" | "heic"
        | "heif" | "raw" | "cr2" | "cr3" | "nef" | "arw" | "dng" | "orf" | "rw2" | "psd"
        | "xcf" => "imagen",

        "mp3" | "flac" | "ogg" | "opus" | "m4a" | "aac" | "wav" | "aiff" | "aif" | "wma"
        | "ape" | "wv" | "mka" | "dsf" | "dff" => "audio",

        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v" | "mpg" | "mpeg"
        | "ts" | "mts" | "m2ts" | "vob" | "divx" | "xvid" | "rmvb" | "3gp" => "video",

        "stl" | "obj" | "3mf" => "modelo_3d",

        "zip" | "rar" | "7z" => "comprimido",

        _ => "otro",
    }
}

pub fn guess_archive_type(media_type: &str) -> &'static str {
    match media_type {
        "imagen" => "imagen",
        "audio" => "audio",
        "video" => "video",
        "modelo_3d" => "modelo_3d",
        _ => "otro",
    }
}

pub fn is_image_ext(ext: &str) -> bool {
    let e = ext.to_lowercase();
    matches!(
        e.as_str(),
        "jpg" | "jpeg" | "png" | "webp" | "tiff" | "tif" | "bmp"
            | "gif" | "avif" | "heic" | "heif" | "raw" | "cr2" | "cr3"
            | "nef" | "arw" | "dng" | "orf" | "rw2" | "psd" | "xcf"
    )
}

pub fn is_audio_ext(ext: &str) -> bool {
    let e = ext.to_lowercase();
    matches!(
        e.as_str(),
        "mp3" | "flac" | "ogg" | "opus" | "m4a" | "aac" | "wav" | "aiff"
            | "aif" | "wma" | "ape" | "wv" | "mka" | "dsf" | "dff"
    )
}

pub fn is_video_ext(ext: &str) -> bool {
    let e = ext.to_lowercase();
    matches!(
        e.as_str(),
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "flv" | "webm" | "m4v"
            | "mpg" | "mpeg" | "ts" | "mts" | "m2ts" | "vob" | "divx"
            | "xvid" | "rmvb" | "3gp"
    )
}

pub fn is_3d_ext(ext: &str) -> bool {
    let e = ext.to_lowercase();
    matches!(e.as_str(), "stl" | "obj" | "3mf")
}

pub fn is_archive_ext(ext: &str) -> bool {
    let e = ext.to_lowercase();
    matches!(e.as_str(), "zip" | "rar" | "7z")
}
