use super::ImageMeta;
use image::GenericImageView;
use std::io::BufReader;
use std::path::Path;

pub fn parse_image(path: &Path) -> Result<ImageMeta, String> {
    let img = image::open(path).map_err(|e| format!("Cannot open image: {e}"))?;
    let (width, height) = img.dimensions();

    let phash = compute_dhash(&img);

    let mut exif_make = None;
    let mut exif_model = None;
    let mut exif_iso = None;
    let mut exif_aperture = None;
    let mut exif_shutter = None;
    let mut exif_focal = None;
    let mut color_space = None;

    if let Ok(file) = std::fs::File::open(path) {
        let mut bufreader = BufReader::new(file);
        if let Ok(exifreader) = exif::Reader::new().read_from_container(&mut bufreader) {
            exif_make = exifreader
                .get_field(exif::Tag::Make, exif::In::PRIMARY)
                .map(|f| f.display_value().to_string());
            exif_model = exifreader
                .get_field(exif::Tag::Model, exif::In::PRIMARY)
                .map(|f| f.display_value().to_string());
            exif_iso = exifreader
                .get_field(exif::Tag::ISOSpeed, exif::In::PRIMARY)
                .and_then(|f| extract_rational_as_f64(&f.value, 0).map(|v| v as i32));
            exif_aperture = exifreader
                .get_field(exif::Tag::FNumber, exif::In::PRIMARY)
                .and_then(|f| extract_rational_as_f64(&f.value, 0));
            exif_shutter = exifreader
                .get_field(exif::Tag::ExposureTime, exif::In::PRIMARY)
                .map(|f| f.display_value().to_string());
            exif_focal = exifreader
                .get_field(exif::Tag::FocalLength, exif::In::PRIMARY)
                .and_then(|f| extract_rational_as_f64(&f.value, 0));
            color_space = exifreader
                .get_field(exif::Tag::ColorSpace, exif::In::PRIMARY)
                .map(|f| f.display_value().to_string());
        }
    }

    Ok(ImageMeta {
        width,
        height,
        phash: Some(phash),
        exif_make,
        exif_model,
        exif_iso,
        exif_aperture,
        exif_shutter,
        exif_focal,
        color_space,
    })
}

pub fn parse_image_from_bytes(data: &[u8]) -> Result<ImageMeta, String> {
    let img = image::load_from_memory(data)
        .map_err(|e| format!("Cannot decode image from memory: {e}"))?;
    let (width, height) = img.dimensions();

    let phash = compute_dhash(&img);

    Ok(ImageMeta {
        width,
        height,
        phash: Some(phash),
        exif_make: None,
        exif_model: None,
        exif_iso: None,
        exif_aperture: None,
        exif_shutter: None,
        exif_focal: None,
        color_space: None,
    })
}

fn extract_rational_as_f64(value: &exif::Value, idx: usize) -> Option<f64> {
    match value {
        exif::Value::Rational(ref v) => v.get(idx).map(|r| r.num as f64 / r.denom as f64),
        _ => None,
    }
}

fn compute_dhash(img: &image::DynamicImage) -> String {
    let small = img.resize_exact(9, 8, image::imageops::FilterType::Lanczos3);
    let gray = small.grayscale();

    let pixels: Vec<u8> = gray.to_luma8().pixels().map(|p| p.0[0]).collect();

    let mut hash: u64 = 0;
    for y in 0..8 {
        for x in 0..8 {
            let left = pixels[y * 9 + x];
            let right = pixels[y * 9 + x + 1];
            if left > right {
                hash |= 1 << (y * 8 + x);
            }
        }
    }

    format!("{:016x}", hash)
}
