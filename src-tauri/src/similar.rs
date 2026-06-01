use crate::db::Database;
use serde::Serialize;
use std::collections::HashMap;

#[derive(Debug, Serialize, Clone)]
pub struct SimilarGroup {
    pub files: Vec<SimilarFileRef>,
}

#[derive(Debug, Serialize, Clone)]
pub struct SimilarFileRef {
    pub archive_id: i64,
    pub archive_name: String,
    pub blob_id: i64,
    pub checksum: String,
    pub phash: Option<String>,
    pub path: String,
    pub size: i64,
    pub width: Option<i64>,
    pub height: Option<i64>,
}

#[derive(Debug, Serialize, Clone)]
pub struct SimilarAudioGroup {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub files: Vec<SimilarAudioRef>,
}

#[derive(Debug, Serialize, Clone)]
pub struct SimilarAudioRef {
    pub archive_id: i64,
    pub archive_name: String,
    pub blob_id: i64,
    pub checksum: String,
    pub duration_secs: Option<f64>,
    pub bitrate_kbps: Option<i32>,
}

fn hamming_distance(a: u64, b: u64) -> u32 {
    (a ^ b).count_ones()
}

fn hex_to_u64(hex: &str) -> Option<u64> {
    u64::from_str_radix(hex, 16).ok()
}

pub fn find_similar_images(db: &Database, threshold: u32) -> Result<Vec<SimilarGroup>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT a.id AS archive_id, a.name AS archive_name,
                    b.id AS blob_id, b.checksum, mi.phash,
                    b.path, b.size, mi.width, mi.height
             FROM meta_image mi
             JOIN archive_blobs b ON mi.blob_id = b.id
             JOIN archives a ON a.archive_blob_id = b.id
             WHERE mi.phash IS NOT NULL
               AND a.deleted_at IS NULL
               AND b.deleted_at IS NULL
             ORDER BY b.checksum",
        )
        .map_err(|e| format!("Query error: {e}"))?;

    let rows: Vec<(i64, String, i64, String, String, String, i64, Option<i64>, Option<i64>)> =
        stmt.query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
                row.get(8)?,
            ))
        })
        .map_err(|e| format!("Query error: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    let n = rows.len();
    let mut parent: Vec<usize> = (0..n).collect();
    let mut rank: Vec<usize> = vec![0; n];
    let hashes: Vec<Option<u64>> = rows.iter().map(|r| hex_to_u64(&r.4)).collect();

    fn find(parent: &mut Vec<usize>, x: usize) -> usize {
        if parent[x] != x {
            parent[x] = find(parent, parent[x]);
        }
        parent[x]
    }

    fn union(parent: &mut Vec<usize>, rank: &mut Vec<usize>, x: usize, y: usize) {
        let rx = find(parent, x);
        let ry = find(parent, y);
        if rx == ry {
            return;
        }
        if rank[rx] < rank[ry] {
            parent[rx] = ry;
        } else if rank[rx] > rank[ry] {
            parent[ry] = rx;
        } else {
            parent[ry] = rx;
            rank[rx] += 1;
        }
    }

    for i in 0..n {
        if let Some(hi) = hashes[i] {
            for j in (i + 1)..n {
                if let Some(hj) = hashes[j] {
                    if hamming_distance(hi, hj) <= threshold {
                        union(&mut parent, &mut rank, i, j);
                    }
                }
            }
        }
    }

    let mut groups: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..n {
        let root = find(&mut parent, i);
        groups.entry(root).or_default().push(i);
    }

    let result: Vec<SimilarGroup> = groups
        .into_values()
        .filter(|v| v.len() > 1)
        .map(|indices| {
            let files = indices
                .iter()
                .map(|&i| {
                    let (aid, name, bid, checksum, _phash, path, size, width, height) = &rows[i];
                    SimilarFileRef {
                        archive_id: *aid,
                        archive_name: name.clone(),
                        blob_id: *bid,
                        checksum: checksum.clone(),
                        phash: Some(_phash.clone()),
                        path: path.clone(),
                        size: *size,
                        width: *width,
                        height: *height,
                    }
                })
                .collect();
            SimilarGroup { files }
        })
        .collect();

    Ok(result)
}

pub fn find_similar_audio(db: &Database) -> Result<Vec<SimilarAudioGroup>, String> {
    let conn = db.0.lock().map_err(|e| format!("Lock: {e}"))?;

    let mut stmt = conn
        .prepare(
            "SELECT a.id AS archive_id, a.name AS archive_name,
                    b.id AS blob_id, b.checksum,
                    ma.title, ma.artist, ma.duration_secs, ma.bitrate_kbps
             FROM meta_audio ma
             JOIN archive_blobs b ON ma.blob_id = b.id
             JOIN archives a ON a.archive_blob_id = b.id
             WHERE (ma.title IS NOT NULL AND ma.title != '')
               AND a.deleted_at IS NULL
               AND b.deleted_at IS NULL
             ORDER BY ma.artist, ma.title",
        )
        .map_err(|e| format!("Query error: {e}"))?;

    let rows: Vec<(
        i64,
        String,
        i64,
        String,
        Option<String>,
        Option<String>,
        Option<f64>,
        Option<i32>,
    )> = stmt
        .query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
            ))
        })
        .map_err(|e| format!("Query error: {e}"))?
        .filter_map(|r| r.ok())
        .collect();

    let mut groups: HashMap<String, Vec<usize>> = HashMap::new();

    for (i, row) in rows.iter().enumerate() {
        let title = row.4.as_deref().unwrap_or("").to_lowercase().trim().to_string();
        let artist = row.5.as_deref().unwrap_or("").to_lowercase().trim().to_string();
        if title.is_empty() {
            continue;
        }
        let key = format!("{}||{}", artist, title);
        groups.entry(key).or_default().push(i);
    }

    let result: Vec<SimilarAudioGroup> = groups
        .into_values()
        .filter(|v| v.len() > 1)
        .map(|indices| {
            let files = indices
                .iter()
                .map(|&i| {
                    let (aid, name, bid, checksum, _title, _artist, dur, bitrate) = &rows[i];
                    SimilarAudioRef {
                        archive_id: *aid,
                        archive_name: name.clone(),
                        blob_id: *bid,
                        checksum: checksum.clone(),
                        duration_secs: *dur,
                        bitrate_kbps: *bitrate,
                    }
                })
                .collect();

            let first = &rows[indices[0]];
            SimilarAudioGroup {
                title: first.4.clone(),
                artist: first.5.clone(),
                files,
            }
        })
        .collect();

    Ok(result)
}
