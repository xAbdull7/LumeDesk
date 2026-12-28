use crate::models::WallpaperItem;
use crate::scanner::compute_dhash;
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use windows::core::PCWSTR;
use windows::Win32::UI::Shell::{
    SHFileOperationW, FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FO_DELETE,
    SHFILEOPSTRUCTW,
};

#[derive(Debug, Clone)]
pub struct DuplicateGroup {
    pub reason: &'static str,
    pub wp_ids: Vec<usize>,
}

fn fnv1a_partial(path: &str) -> Option<u64> {
    let mut f = File::open(path).ok()?;
    let len = f.metadata().ok()?.len();
    let mut buf = [0u8; 65_536];
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;

    let n = f.read(&mut buf).ok()?;
    for &b in &buf[..n] {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100_0000_01b3);
    }
    if len > 65_536 {
        let _ = f.seek(SeekFrom::End(-(65_536.min(len as i64))));
        let n2 = f.read(&mut buf).ok()?;
        for &b in &buf[..n2] {
            hash ^= b as u64;
            hash = hash.wrapping_mul(0x100_0000_01b3);
        }
    }
    hash ^= len;
    Some(hash)
}

fn quick_dhash(path: &str) -> Option<u64> {
    let img = image::open(Path::new(path)).ok()?;
    let small = img
        .resize_exact(18, 16, image::imageops::FilterType::Triangle)
        .to_rgb8();
    Some(compute_dhash(small.as_raw(), 18, 16))
}

/// Fast 2-pass duplicate finder:
/// 1. Exact duplicates (same byte size + 64KB head/tail FNV-1a hash)
/// 2. Visually similar duplicates (64-bit dHash Hamming distance <= 6)
pub fn find_duplicates(items: Vec<(usize, String, u64, Option<u64>)>) -> Vec<DuplicateGroup> {
    let mut groups = Vec::new();
    let mut claimed: HashSet<usize> = HashSet::new();

    // Pass 1: exact size + partial hash
    let mut by_size: HashMap<u64, Vec<(usize, String)>> = HashMap::new();
    for (id, path, size, _) in &items {
        let real_size = if *size > 0 {
            *size
        } else {
            fs::metadata(path).map(|m| m.len()).unwrap_or(0)
        };
        if real_size > 0 {
            by_size.entry(real_size).or_default().push((*id, path.clone()));
        }
    }

    for (_sz, list) in by_size {
        if list.len() < 2 {
            continue;
        }
        let mut by_hash: HashMap<u64, Vec<usize>> = HashMap::new();
        for (id, path) in list {
            if let Some(h) = fnv1a_partial(&path) {
                by_hash.entry(h).or_default().push(id);
            }
        }
        for (_h, mut ids) in by_hash {
            if ids.len() >= 2 {
                for &id in &ids {
                    claimed.insert(id);
                }
                ids.sort_unstable();
                groups.push(DuplicateGroup {
                    reason: "Exact copy",
                    wp_ids: ids,
                });
            }
        }
    }

    // Pass 2: perceptual dHash similarity (uses existing thumbnail hash, decodes only missing!)
    let mut hashes: Vec<(usize, u64)> = Vec::new();
    for (id, path, _, cached_hash) in items {
        if claimed.contains(&id) {
            continue;
        }
        if let Some(h) = cached_hash.or_else(|| quick_dhash(&path)) {
            hashes.push((id, h));
        }
    }

    let mut visited = vec![false; hashes.len()];
    for i in 0..hashes.len() {
        if visited[i] {
            continue;
        }
        let mut cluster = vec![hashes[i].0];
        visited[i] = true;
        for j in (i + 1)..hashes.len() {
            if visited[j] {
                continue;
            }
            if (hashes[i].1 ^ hashes[j].1).count_ones() <= 6 {
                visited[j] = true;
                cluster.push(hashes[j].0);
            }
        }
        if cluster.len() >= 2 {
            groups.push(DuplicateGroup {
                reason: "Similar image",
                wp_ids: cluster,
            });
        }
    }

    groups
}

/// Sorts group IDs so index 0 is the highest-resolution copy ("KEEP").
pub fn sort_keep_best(group: &mut DuplicateGroup, wallpapers: &[WallpaperItem]) {
    group.wp_ids.sort_by_key(|id| {
        let pixels = wallpapers
            .iter()
            .find(|w| w.id == *id)
            .map(|w| (w.width as u64) * (w.height as u64))
            .unwrap_or(0);
        std::cmp::Reverse(pixels)
    });
}

/// Moves a file to the Windows Recycle Bin safely (undoable, never permanently destroys data!).
pub fn move_to_recycle_bin(path: &str) -> Result<(), String> {
    if !Path::new(path).exists() {
        return Ok(());
    }
    // SHFileOperationW requires double-null-terminated UTF-16 string
    let mut wide: Vec<u16> = path.encode_utf16().collect();
    wide.push(0);
    wide.push(0);

    let mut op = SHFILEOPSTRUCTW {
        wFunc: FO_DELETE,
        pFrom: PCWSTR(wide.as_ptr()),
        fFlags: (FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_NOERRORUI | FOF_SILENT).0 as u16,
        ..Default::default()
    };
    let rc = unsafe { SHFileOperationW(&mut op) };
    if rc == 0 {
        Ok(())
    } else {
        Err(format!("Recycle Bin error code {rc}"))
    }
}
