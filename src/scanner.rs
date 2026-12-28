use crate::config::thumbs_dir;
use crate::models::{ColorFamily, Orientation, ThemeMode};
use crate::win32::to_wide;
use eframe::egui::{self, ColorImage};
use image::imageops::FilterType;
use image::RgbImage;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use windows::core::PCWSTR;
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{
    DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER,
    BI_RGB, DIB_RGB_COLORS,
};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Shell::{
    IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK, SIIGBF_THUMBNAILONLY,
};

pub struct IndexedEntry {
    pub path: String,
    pub title: String,
    pub file_name: String,
    pub width: u32,
    pub height: u32,
    pub file_size: u64,
    pub orientation: Orientation,
}

pub enum IndexEvent {
    Batch(Vec<IndexedEntry>),
    Done { total: usize, elapsed_ms: f32 },
}

pub struct ThumbRequest {
    pub id: usize,
    pub path: String,
    pub orientation: Orientation,
}

pub struct ThumbResult {
    pub id: usize,
    pub image: ColorImage,
    pub auto_mood: ThemeMode,
    pub color_family: ColorFamily,
    pub dhash: u64,
}

/// Multi-threaded lazy thumbnail worker pool (reads disk cache -> Windows Shell cache -> image fallback).
pub struct ThumbPool {
    tx: mpsc::Sender<ThumbRequest>,
    pub rx: mpsc::Receiver<ThumbResult>,
}

impl ThumbPool {
    pub fn new(ctx: egui::Context) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<ThumbRequest>();
        let (res_tx, res_rx) = mpsc::channel::<ThumbResult>();
        let shared_rx = Arc::new(Mutex::new(req_rx));

        let workers = std::thread::available_parallelism()
            .map(|n| n.get().clamp(2, 6))
            .unwrap_or(4);

        for i in 0..workers {
            let rx = Arc::clone(&shared_rx);
            let tx = res_tx.clone();
            let ctx_c = ctx.clone();
            std::thread::Builder::new()
                .name(format!("lumedesk_thumb_{i}"))
                .spawn(move || {
                    unsafe {
                        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                    }
                    loop {
                        let req = {
                            let guard = match rx.lock() {
                                Ok(g) => g,
                                Err(_) => break,
                            };
                            guard.recv()
                        };
                        let Ok(req) = req else {
                            break;
                        };
                        if let Some((image, auto_mood, color_family, dhash)) =
                            load_or_build_thumb(Path::new(&req.path), req.orientation)
                        {
                            let _ = tx.send(ThumbResult {
                                id: req.id,
                                image,
                                auto_mood,
                                color_family,
                                dhash,
                            });
                            ctx_c.request_repaint();
                        }
                    }
                })
                .ok();
        }

        Self { tx: req_tx, rx: res_rx }
    }

    pub fn request(&self, id: usize, path: String, orientation: Orientation) {
        let _ = self.tx.send(ThumbRequest {
            id,
            path,
            orientation,
        });
    }
}

fn is_image_ext(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "webp" | "bmp"
    )
}

fn collect_images(dir: &Path, recursive: bool, out: &mut Vec<PathBuf>) {
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() && recursive {
            collect_images(&p, true, out);
        } else if p.is_file() && is_image_ext(&p) {
            out.push(p);
        }
    }
}

fn thumb_cache_path(img_path: &Path, mtime_secs: u64) -> PathBuf {
    let mut h = DefaultHasher::new();
    img_path.to_string_lossy().hash(&mut h);
    mtime_secs.hash(&mut h);
    // Tiny fast JPEG thumbnail (~8-18 KB instead of 110 KB PNG)
    thumbs_dir().join(format!("{:016x}.jpg", h.finish()))
}

fn mean_luminance_rgb(rgb: &[u8]) -> f32 {
    let mut sum = 0.0_f64;
    let mut count = 0usize;
    for c in rgb.chunks_exact(3) {
        sum += 0.2126 * (c[0] as f64 / 255.0)
            + 0.7152 * (c[1] as f64 / 255.0)
            + 0.0722 * (c[2] as f64 / 255.0);
        count += 1;
    }
    if count == 0 {
        0.5
    } else {
        (sum / count as f64) as f32
    }
}

fn mood_from_lum(lum: f32) -> ThemeMode {
    if lum >= 0.48 {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    }
}

/// Classifies the dominant palette family using a saturation-weighted HSV histogram.
pub fn dominant_color_family(rgb: &[u8]) -> ColorFamily {
    let mut bins = [0.0_f64; 4]; // Warm, Cool, Emerald, Purple
    let mut sat_sum = 0.0_f64;
    let mut count = 0usize;

    for c in rgb.chunks_exact(3) {
        let r = c[0] as f64 / 255.0;
        let g = c[1] as f64 / 255.0;
        let b = c[2] as f64 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let delta = max - min;
        let sat = if max > 0.0001 { delta / max } else { 0.0 };
        count += 1;
        sat_sum += sat;
        if sat < 0.16 || max < 0.10 {
            continue;
        }
        let mut h = if delta < 0.0001 {
            0.0
        } else if (max - r).abs() < 1e-6 {
            60.0 * (((g - b) / delta).rem_euclid(6.0))
        } else if (max - g).abs() < 1e-6 {
            60.0 * ((b - r) / delta + 2.0)
        } else {
            60.0 * ((r - g) / delta + 4.0)
        };
        if h < 0.0 {
            h += 360.0;
        }
        let weight = sat * max;
        if !(55.0..340.0).contains(&h) || h < 55.0 {
            bins[0] += weight; // Warm (red / orange / gold)
        } else if h < 168.0 {
            bins[2] += weight; // Emerald / Green
        } else if h < 252.0 {
            bins[1] += weight; // Cool (cyan / blue)
        } else {
            bins[3] += weight; // Purple / Magenta / Pink
        }
    }

    if count == 0 || (sat_sum / count as f64) < 0.14 {
        return ColorFamily::Mono;
    }
    let total_color: f64 = bins.iter().sum();
    if total_color < count as f64 * 0.03 {
        return ColorFamily::Mono;
    }
    let mut best_i = 0usize;
    let mut best_v = -1.0_f64;
    for (i, &v) in bins.iter().enumerate() {
        if v > best_v {
            best_v = v;
            best_i = i;
        }
    }
    match best_i {
        0 => ColorFamily::Warm,
        1 => ColorFamily::Cool,
        2 => ColorFamily::Emerald,
        _ => ColorFamily::Purple,
    }
}

/// 64-bit perceptual difference hash (9×8 grayscale) for near-duplicate detection.
pub fn compute_dhash(rgb: &[u8], w: usize, h: usize) -> u64 {
    if w < 2 || h < 2 || rgb.len() < w * h * 3 {
        return 0;
    }
    let mut grid = [0.0_f32; 9 * 8];
    for gy in 0..8 {
        let py = ((gy as f32 + 0.5) * h as f32 / 8.0) as usize;
        let py = py.min(h - 1);
        for gx in 0..9 {
            let px = ((gx as f32 + 0.5) * w as f32 / 9.0) as usize;
            let px = px.min(w - 1);
            let idx = (py * w + px) * 3;
            grid[gy * 9 + gx] =
                0.299 * rgb[idx] as f32 + 0.587 * rgb[idx + 1] as f32 + 0.114 * rgb[idx + 2] as f32;
        }
    }
    let mut hash = 0u64;
    let mut bit = 0u32;
    for gy in 0..8 {
        for gx in 0..8 {
            if grid[gy * 9 + gx] > grid[gy * 9 + gx + 1] {
                hash |= 1u64 << bit;
            }
            bit += 1;
        }
    }
    hash
}

/// Fast path: asks Windows Explorer's pre-built Shell Thumbnail Cache for an instant 320px bitmap.
/// Avoids decoding huge 8K JPEGs completely whenever Windows already cached the file!
fn shell_thumbnail_rgb(path: &Path, max_dim: i32) -> Option<RgbImage> {
    let path_str = path.to_string_lossy();
    let wide = to_wide(&path_str);
    unsafe {
        let factory: IShellItemImageFactory =
            SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).ok()?;
        let hbmp = factory
            .GetImage(
                SIZE {
                    cx: max_dim,
                    cy: max_dim,
                },
                SIIGBF_BIGGERSIZEOK | SIIGBF_THUMBNAILONLY,
            )
            .ok()?;

        let mut bmp = BITMAP::default();
        let got = GetObjectW(
            hbmp,
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bmp as *mut BITMAP as *mut core::ffi::c_void),
        );
        if got == 0 || bmp.bmWidth <= 0 || bmp.bmHeight <= 0 {
            let _ = DeleteObject(hbmp);
            return None;
        }

        let w = bmp.bmWidth as u32;
        let h = bmp.bmHeight as u32;
        let mut bi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: bmp.bmWidth,
                biHeight: -bmp.bmHeight, // top-down rows
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        let mut bgra = vec![0u8; (w * h * 4) as usize];
        let hdc = GetDC(None);
        let lines = GetDIBits(
            hdc,
            hbmp,
            0,
            h,
            Some(bgra.as_mut_ptr() as *mut core::ffi::c_void),
            &mut bi,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, hdc);
        let _ = DeleteObject(hbmp);

        if lines == 0 {
            return None;
        }

        let mut rgb = Vec::with_capacity((w * h * 3) as usize);
        for px in bgra.chunks_exact(4) {
            rgb.push(px[2]); // R
            rgb.push(px[1]); // G
            rgb.push(px[0]); // B
        }
        RgbImage::from_raw(w, h, rgb)
    }
}

pub fn load_or_build_thumb(
    path: &Path,
    orientation: Orientation,
) -> Option<(ColorImage, ThemeMode, ColorFamily, u64)> {
    let mtime = fs::metadata(path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let cache_dir = thumbs_dir();
    let _ = fs::create_dir_all(&cache_dir);
    let cache_file = thumb_cache_path(path, mtime);

    let rgb_img = if cache_file.exists() {
        image::open(&cache_file).ok()?.to_rgb8()
    } else {
        // 1. Try instant Windows Shell Thumbnail Cache first (zero 8K decode!)
        let from_shell = shell_thumbnail_rgb(path, 320);
        let built = match from_shell {
            Some(img) => img,
            None => {
                // 2. Optimized fallback decode (fast with opt-level=3 deps!)
                let decoded = image::open(path).ok()?;
                let (max_w, max_h) = match orientation {
                    Orientation::Landscape => (320, 220),
                    Orientation::Portrait => (220, 320),
                };
                decoded.resize(max_w, max_h, FilterType::Triangle).to_rgb8()
            }
        };
        let _ = built.save(&cache_file);
        built
    };

    let (tw, th) = (rgb_img.width() as usize, rgb_img.height() as usize);
    let raw = rgb_img.into_raw();
    let mood = mood_from_lum(mean_luminance_rgb(&raw));
    let color_family = dominant_color_family(&raw);
    let dhash = compute_dhash(&raw, tw, th);
    let color_img = ColorImage::from_rgb([tw, th], &raw);
    Some((color_img, mood, color_family, dhash))
}

fn prettify_title(path: &Path) -> String {
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Wallpaper");
    let cleaned = stem.replace(['_', '-'], " ");
    let trimmed = cleaned.trim();
    if trimmed.len() > 26 {
        format!("{}…", &trimmed[..25])
    } else {
        trimmed.to_string()
    }
}

/// Fast header-only load for currently active desktop wallpapers on startup.
pub fn load_single_entry(
    path_str: &str,
) -> Option<(IndexedEntry, Option<(ColorImage, ThemeMode, ColorFamily, u64)>)> {
    let p = Path::new(path_str);
    if !p.is_file() {
        return None;
    }
    let dim = imagesize::size(p).ok()?;
    let w = dim.width.max(1) as u32;
    let h = dim.height.max(1) as u32;
    let file_size = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
    let orientation = if w >= h {
        Orientation::Landscape
    } else {
        Orientation::Portrait
    };
    let thumb = load_or_build_thumb(p, orientation);
    Some((
        IndexedEntry {
            path: path_str.to_string(),
            title: prettify_title(p),
            file_name: p.file_name().and_then(|s| s.to_str()).unwrap_or("").to_string(),
            width: w,
            height: h,
            file_size,
            orientation,
        },
        thumb,
    ))
}

/// Ultra-fast header-only multi-folder index (<100ms for hundreds of 8K wallpapers!).
/// Thumbnails are decoded lazily on-demand by `ThumbPool` only when visible.
pub fn spawn_folders_index(
    folders: Vec<String>,
    recursive: bool,
    existing_paths: HashSet<String>,
    ctx: egui::Context,
) -> mpsc::Receiver<IndexEvent> {
    let (tx, rx) = mpsc::channel();

    std::thread::Builder::new()
        .name("lumedesk_indexer".into())
        .spawn(move || {
            let start = std::time::Instant::now();
            let mut seen = HashSet::new();
            let mut paths = Vec::new();
            for folder in &folders {
                let root = Path::new(folder);
                if root.is_dir() {
                    collect_images(root, recursive, &mut paths);
                }
            }
            paths.sort();
            paths.retain(|p| seen.insert(p.clone()));

            let mut batch = Vec::with_capacity(48);
            let mut total = 0usize;

            for path in paths {
                let path_str = path.to_string_lossy().to_string();
                if existing_paths.contains(&path_str) {
                    total += 1;
                    continue;
                }
                let Ok(dim) = imagesize::size(&path) else {
                    continue;
                };
                let w = dim.width.max(1) as u32;
                let h = dim.height.max(1) as u32;
                let file_size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                let orientation = if w >= h {
                    Orientation::Landscape
                } else {
                    Orientation::Portrait
                };
                total += 1;
                batch.push(IndexedEntry {
                    path: path_str,
                    title: prettify_title(&path),
                    file_name: path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("")
                        .to_string(),
                    width: w,
                    height: h,
                    file_size,
                    orientation,
                });

                if batch.len() >= 48 {
                    let _ = tx.send(IndexEvent::Batch(std::mem::take(&mut batch)));
                    ctx.request_repaint();
                }
            }

            if !batch.is_empty() {
                let _ = tx.send(IndexEvent::Batch(batch));
            }
            let _ = tx.send(IndexEvent::Done {
                total,
                elapsed_ms: start.elapsed().as_secs_f32() * 1000.0,
            });
            ctx.request_repaint();
        })
        .ok();

    rx
}
