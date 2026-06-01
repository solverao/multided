use super::VideoMeta;
use std::path::Path;
use std::process::Command;

pub fn parse_video(path: &Path) -> Result<VideoMeta, String> {
    let output = Command::new("ffprobe")
        .args([
            "-v",
            "quiet",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .output()
        .map_err(|e| format!("Cannot run ffprobe: {e}"))?;

    if !output.status.success() {
        return Ok(VideoMeta {
            duration_secs: None,
            width: None,
            height: None,
            codec_video: None,
            codec_audio: None,
            fps: None,
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let parsed: serde_json::Value =
        serde_json::from_str(&stdout).map_err(|e| format!("Cannot parse ffprobe output: {e}"))?;

    let format = parsed.get("format");
    let duration_secs = format
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|s| s.parse::<f64>().ok());

    let streams = parsed.get("streams").and_then(|s| s.as_array());

    let mut width = None;
    let mut height = None;
    let mut codec_video = None;
    let mut codec_audio = None;
    let mut fps = None;

    if let Some(streams) = streams {
        for stream in streams {
            let codec_type = stream
                .get("codec_type")
                .and_then(|c| c.as_str())
                .unwrap_or("");

            match codec_type {
                "video" => {
                    width = stream.get("width").and_then(|w| w.as_i64()).map(|v| v as i32);
                    height = stream
                        .get("height")
                        .and_then(|h| h.as_i64())
                        .map(|v| v as i32);
                    codec_video = stream
                        .get("codec_name")
                        .and_then(|c| c.as_str())
                        .map(|s| s.to_string());

                    let (num, den) = stream
                        .get("r_frame_rate")
                        .and_then(|r| r.as_str())
                        .and_then(|s| {
                            let parts: Vec<&str> = s.split('/').collect();
                            if parts.len() == 2 {
                                Some((
                                    parts[0].parse::<f64>().unwrap_or(0.0),
                                    parts[1].parse::<f64>().unwrap_or(1.0),
                                ))
                            } else {
                                None
                            }
                        })
                        .unwrap_or((0.0, 1.0));
                    if den > 0.0 {
                        fps = Some(num / den);
                    }
                }
                "audio" => {
                    if codec_audio.is_none() {
                        codec_audio = stream
                            .get("codec_name")
                            .and_then(|c| c.as_str())
                            .map(|s| s.to_string());
                    }
                }
                _ => {}
            }
        }
    }

    Ok(VideoMeta {
        duration_secs,
        width,
        height,
        codec_video,
        codec_audio,
        fps,
    })
}
