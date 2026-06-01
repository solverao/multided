use super::ThreeDMeta;
use std::io::{BufRead, BufReader, Read};
use std::path::Path;

pub fn parse_3d(path: &Path) -> Result<ThreeDMeta, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    match ext.as_str() {
        "stl" => parse_stl(path),
        "obj" => parse_obj(path),
        _ => Ok(ThreeDMeta {
            triangles: None,
            vertices: None,
            volume_mm3: None,
            surface_area_mm2: None,
            width_mm: None,
            height_mm: None,
            depth_mm: None,
        }),
    }
}

#[repr(C, packed)]
#[derive(Copy, Clone)]
struct StlTriangle {
    _normal: [f32; 3],
    _v1: [f32; 3],
    _v2: [f32; 3],
    _v3: [f32; 3],
    _attr: u16,
}

fn parse_stl(path: &Path) -> Result<ThreeDMeta, String> {
    let mut file =
        std::fs::File::open(path).map_err(|e| format!("Cannot open STL: {e}"))?;

    let header: [u8; 80] = [0; 80];
    let mut buf = vec![0u8; 80];
    file.read_exact(&mut buf)
        .map_err(|_| "Cannot read STL header".to_string())?;

    let header_str = String::from_utf8_lossy(&buf);
    let _ = header; // suppress unused warning

    if header_str.trim_start().starts_with("solid") {
        return parse_stl_ascii(path);
    }

    let mut count_buf = [0u8; 4];
    file.read_exact(&mut count_buf)
        .map_err(|_| "Cannot read STL triangle count".to_string())?;
    let triangle_count = u32::from_le_bytes(count_buf) as usize;

    let expected = triangle_count * std::mem::size_of::<StlTriangle>();
    if expected > 100_000_000 {
        return Err("STL too large".to_string());
    }

    let mut tri_data = vec![0u8; expected];
    file.read_exact(&mut tri_data)
        .map_err(|_| "Cannot read STL triangle data".to_string())?;

    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    let mut min_z = f32::MAX;
    let mut max_z = f32::MIN;

    let ptr = tri_data.as_ptr() as *const StlTriangle;
    let triangles: &[StlTriangle] =
        unsafe { std::slice::from_raw_parts(ptr, triangle_count) };

    for tri in triangles {
        for vert in &[tri._v1, tri._v2, tri._v3] {
            min_x = min_x.min(vert[0]);
            max_x = max_x.max(vert[0]);
            min_y = min_y.min(vert[1]);
            max_y = max_y.max(vert[1]);
            min_z = min_z.min(vert[2]);
            max_z = max_z.max(vert[2]);
        }
    }

    let width_mm = (max_x - min_x) as f64;
    let height_mm = (max_y - min_y) as f64;
    let depth_mm = (max_z - min_z) as f64;

    Ok(ThreeDMeta {
        triangles: Some(triangle_count as i64),
        vertices: Some((triangle_count * 3) as i64),
        volume_mm3: None,
        surface_area_mm2: None,
        width_mm: Some(width_mm),
        height_mm: Some(height_mm),
        depth_mm: Some(depth_mm),
    })
}

fn parse_stl_ascii(path: &Path) -> Result<ThreeDMeta, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("Cannot open STL: {e}"))?;
    let reader = BufReader::new(file);

    let mut triangle_count = 0i64;
    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    let mut min_z = f32::MAX;
    let mut max_z = f32::MIN;

    for line in reader.lines() {
        let line = line.map_err(|e| format!("Read error: {e}"))?;
        let trimmed = line.trim();

        if trimmed.starts_with("vertex") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 4 {
                let x = parts[1].parse::<f32>().unwrap_or(0.0);
                let y = parts[2].parse::<f32>().unwrap_or(0.0);
                let z = parts[3].parse::<f32>().unwrap_or(0.0);
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                min_z = min_z.min(z);
                max_z = max_z.max(z);
            }
        }

        if trimmed.starts_with("facet normal") || trimmed.starts_with("endsolid") {
        } else if trimmed == "endfacet" {
            triangle_count += 1;
        }
    }

    let width_mm = (max_x - min_x) as f64;
    let height_mm = (max_y - min_y) as f64;
    let depth_mm = (max_z - min_z) as f64;

    Ok(ThreeDMeta {
        triangles: Some(triangle_count),
        vertices: Some(triangle_count * 3),
        volume_mm3: None,
        surface_area_mm2: None,
        width_mm: Some(width_mm),
        height_mm: Some(height_mm),
        depth_mm: Some(depth_mm),
    })
}

fn parse_obj(path: &Path) -> Result<ThreeDMeta, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("Cannot open OBJ: {e}"))?;
    let reader = BufReader::new(file);

    let mut vertex_count = 0i64;
    let mut face_count = 0i64;
    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    let mut min_y = f32::MAX;
    let mut max_y = f32::MIN;
    let mut min_z = f32::MAX;
    let mut max_z = f32::MIN;

    for line in reader.lines() {
        let line = line.map_err(|e| format!("Read error: {e}"))?;
        let trimmed = line.trim();

        if trimmed.starts_with("v ") {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 4 {
                let x = parts[1].parse::<f32>().unwrap_or(0.0);
                let y = parts[2].parse::<f32>().unwrap_or(0.0);
                let z = parts[3].parse::<f32>().unwrap_or(0.0);
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
                min_z = min_z.min(z);
                max_z = max_z.max(z);
            }
            vertex_count += 1;
        }

        if trimmed.starts_with("f ") {
            face_count += 1;
        }
    }

    let width_mm = (max_x - min_x) as f64;
    let height_mm = (max_y - min_y) as f64;
    let depth_mm = (max_z - min_z) as f64;

    Ok(ThreeDMeta {
        triangles: Some(face_count),
        vertices: Some(vertex_count),
        volume_mm3: None,
        surface_area_mm2: None,
        width_mm: Some(width_mm),
        height_mm: Some(height_mm),
        depth_mm: Some(depth_mm),
    })
}
