use super::AudioMeta;
use lofty::prelude::*;
use lofty::probe::Probe;
use std::path::Path;

pub fn parse_audio(path: &Path) -> Result<AudioMeta, String> {
    let tagged_file = Probe::open(path)
        .map_err(|e| format!("Cannot open audio file: {e}"))?
        .read()
        .map_err(|e| format!("Cannot read audio tags: {e}"))?;

    let tag = tagged_file.primary_tag().or_else(|| tagged_file.first_tag());
    let props = tagged_file.properties();

    let duration_secs = Some(props.duration().as_secs_f64());

    let channels = props.channels().map(|c| c as i32);
    let sample_rate = props.sample_rate().map(|s| s as i32);
    let bitrate_kbps = props.audio_bitrate().map(|b| (b / 1000) as i32);
    let codec: Option<String> = None;

    let (title, artist, album) = if let Some(tag) = tag {
        (
            tag.title().map(|t| t.to_string()),
            tag.artist().map(|a| a.to_string()),
            tag.album().map(|a| a.as_ref().to_string()),
        )
    } else {
        (None, None, None)
    };

    Ok(AudioMeta {
        title,
        artist,
        album,
        duration_secs,
        bitrate_kbps,
        sample_rate,
        channels,
        codec,
    })
}
