use crate::config::thumbs_dir;
use eframe::egui::{ColorImage, Pos2, Rect};
use image::codecs::jpeg::JpegEncoder;
use image::imageops::FilterType;
use serde::{Deserialize, Serialize};
use std::collections::hash_map::DefaultHasher;
use std::fs::{self, File};
use std::hash::{Hash, Hasher};
use std::io::BufWriter;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CropState {
    /// Horizontal pan in [-1.0, 1.0]: -1 = left edge, 0 = center, +1 = right edge.
    pub pan_x: f32,
    /// Vertical pan in [-1.0, 1.0]: -1 = top edge, 0 = center, +1 = bottom edge.
    pub pan_y: f32,
    /// Zoom multiplier >= 1.0 (1.0 = exact cover fill with zero black bars).
    pub zoom: f32,
}

impl Default for CropState {
    fn default() -> Self {
        Self {
            pan_x: 0.0,
            pan_y: 0.0,
            zoom: 1.0,
        }
    }
}

impl CropState {
    pub fn clamped(self) -> Self {
        Self {
            pan_x: self.pan_x.clamp(-1.0, 1.0),
            pan_y: self.pan_y.clamp(-1.0, 1.0),
            zoom: self.zoom.clamp(1.0, 3.0),
        }
    }

    pub fn is_default(self) -> bool {
        (self.zoom - 1.0).abs() < 0.005
            && self.pan_x.abs() < 0.005
            && self.pan_y.abs() < 0.005
    }
}

/// Computes exact aspect-preserving normalized UV rectangle for a cover crop.
/// Guaranteed zero distortion and zero empty bars for any image/monitor pair.
pub fn compute_uv(img_w: u32, img_h: u32, mon_w: u32, mon_h: u32, crop: CropState) -> Rect {
    let crop = crop.clamped();
    let img_ar = (img_w.max(1) as f32) / (img_h.max(1) as f32);
    let mon_ar = (mon_w.max(1) as f32) / (mon_h.max(1) as f32);

    let (base_w, base_h) = if img_ar > mon_ar {
        ((mon_ar / img_ar).clamp(0.05, 1.0), 1.0_f32)
    } else {
        (1.0_f32, (img_ar / mon_ar).clamp(0.05, 1.0))
    };

    let uv_w = (base_w / crop.zoom).clamp(0.04, 1.0);
    let uv_h = (base_h / crop.zoom).clamp(0.04, 1.0);
    let slack_x = (1.0 - uv_w) * 0.5;
    let slack_y = (1.0 - uv_h) * 0.5;

    let cx = 0.5 + crop.pan_x * slack_x;
    let cy = 0.5 + crop.pan_y * slack_y;

    Rect::from_min_max(
        Pos2::new((cx - uv_w * 0.5).clamp(0.0, 1.0), (cy - uv_h * 0.5).clamp(0.0, 1.0)),
        Pos2::new((cx + uv_w * 0.5).clamp(0.0, 1.0), (cy + uv_h * 0.5).clamp(0.0, 1.0)),
    )
}

pub fn rendered_dir() -> PathBuf {
    let parent = thumbs_dir()
        .parent()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    parent.join("rendered")
}

fn rendered_cache_path(
    src_path: &str,
    mon_w: u32,
    mon_h: u32,
    crop: CropState,
) -> PathBuf {
    let mtime = fs::metadata(src_path)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let mut h = DefaultHasher::new();
    src_path.hash(&mut h);
    mtime.hash(&mut h);
    mon_w.hash(&mut h);
    mon_h.hash(&mut h);
    ((crop.pan_x * 1000.0).round() as i32).hash(&mut h);
    ((crop.pan_y * 1000.0).round() as i32).hash(&mut h);
    ((crop.zoom * 1000.0).round() as i32).hash(&mut h);
    rendered_dir().join(format!("{:016x}.jpg", h.finish()))
}

/// Renders the exact framed crop directly from the full-res original image to monitor resolution.
/// Never modifies the original source image on disk.
pub fn render_cropped_wallpaper(
    src_path: &str,
    mon_w: u32,
    mon_h: u32,
    crop: CropState,
) -> Result<(String, f32), String> {
    let start = std::time::Instant::now();
    let crop = crop.clamped();
    let dir = rendered_dir();
    let _ = fs::create_dir_all(&dir);
    let out_path = rendered_cache_path(src_path, mon_w, mon_h, crop);
    if out_path.exists() {
        return Ok((
            out_path.to_string_lossy().to_string(),
            start.elapsed().as_secs_f32() * 1000.0,
        ));
    }

    let img = image::open(Path::new(src_path))
        .map_err(|e| format!("Failed to open image: {e}"))?;
    let iw = img.width().max(1);
    let ih = img.height().max(1);
    let uv = compute_uv(iw, ih, mon_w, mon_h, crop);

    let x0 = (uv.left() * iw as f32).round().clamp(0.0, (iw - 1) as f32) as u32;
    let y0 = (uv.top() * ih as f32).round().clamp(0.0, (ih - 1) as f32) as u32;
    let cw = (uv.width() * iw as f32)
        .round()
        .clamp(1.0, (iw - x0) as f32) as u32;
    let ch = (uv.height() * ih as f32)
        .round()
        .clamp(1.0, (ih - y0) as f32) as u32;

    let cropped = img.crop_imm(x0, y0, cw, ch);
    let target_w = mon_w.clamp(320, 7680);
    let target_h = mon_h.clamp(320, 7680);
    let resized = if cropped.width() != target_w || cropped.height() != target_h {
        cropped.resize_exact(target_w, target_h, FilterType::CatmullRom)
    } else {
        cropped
    };
    let rgb = resized.to_rgb8();

    let file = File::create(&out_path).map_err(|e| format!("Cache write failed: {e}"))?;
    let writer = BufWriter::new(file);
    let mut enc = JpegEncoder::new_with_quality(writer, 93);
    enc.encode_image(&rgb)
        .map_err(|e| format!("JPEG encode failed: {e}"))?;

    Ok((
        out_path.to_string_lossy().to_string(),
        start.elapsed().as_secs_f32() * 1000.0,
    ))
}

/// Renders a wide image across ALL connected monitors using their real physical positions
/// (virtual desktop bounding box including vertical offsets & aspect differences).
/// Returns `(device_id, rendered_jpeg_path, mon_width, mon_height)` per monitor.
pub fn render_dual_span(
    src_path: &str,
    monitors: &[(usize, String, i32, i32, u32, u32)],
    crop: CropState,
) -> Result<(Vec<(usize, String, String, u32, u32)>, f32), String> {
    if monitors.is_empty() {
        return Err("No monitors found".to_string());
    }
    let start = std::time::Instant::now();
    let dir = rendered_dir();
    let _ = fs::create_dir_all(&dir);

    let min_x = monitors.iter().map(|m| m.2).min().unwrap_or(0);
    let min_y = monitors.iter().map(|m| m.3).min().unwrap_or(0);
    let max_x = monitors
        .iter()
        .map(|m| m.2 + m.4 as i32)
        .max()
        .unwrap_or(1920);
    let max_y = monitors
        .iter()
        .map(|m| m.3 + m.5 as i32)
        .max()
        .unwrap_or(1080);

    let span_w = (max_x - min_x).max(1) as u32;
    let span_h = (max_y - min_y).max(1) as u32;

    let img = image::open(Path::new(src_path))
        .map_err(|e| format!("Failed to open image: {e}"))?;
    let iw = img.width().max(1);
    let ih = img.height().max(1);
    let uv = compute_uv(iw, ih, span_w, span_h, crop);

    let sx0 = uv.left() * iw as f32;
    let sy0 = uv.top() * ih as f32;
    let sw = uv.width() * iw as f32;
    let sh = uv.height() * ih as f32;

    let mut h_base = DefaultHasher::new();
    src_path.hash(&mut h_base);
    span_w.hash(&mut h_base);
    span_h.hash(&mut h_base);
    let hash_id = h_base.finish();

    let mut out = Vec::with_capacity(monitors.len());
    for (mon_id, dev_id, left, top, mw, mh) in monitors {
        let rx = (*left - min_x) as f32 / span_w as f32;
        let ry = (*top - min_y) as f32 / span_h as f32;
        let rw = *mw as f32 / span_w as f32;
        let rh = *mh as f32 / span_h as f32;

        let x0 = (sx0 + rx * sw).round().clamp(0.0, (iw - 1) as f32) as u32;
        let y0 = (sy0 + ry * sh).round().clamp(0.0, (ih - 1) as f32) as u32;
        let cw = (rw * sw).round().clamp(1.0, (iw - x0) as f32) as u32;
        let ch = (rh * sh).round().clamp(1.0, (ih - y0) as f32) as u32;

        let cropped = img.crop_imm(x0, y0, cw, ch);
        let tw = (*mw).clamp(320, 7680);
        let th = (*mh).clamp(320, 7680);
        let resized = if cropped.width() != tw || cropped.height() != th {
            cropped.resize_exact(tw, th, FilterType::CatmullRom)
        } else {
            cropped
        };
        let rgb = resized.to_rgb8();
        let out_path = dir.join(format!("span_{hash_id:016x}_m{mon_id}.jpg"));
        let file = File::create(&out_path).map_err(|e| format!("Span cache write failed: {e}"))?;
        let mut enc = JpegEncoder::new_with_quality(BufWriter::new(file), 93);
        enc.encode_image(&rgb)
            .map_err(|e| format!("Span JPEG encode failed: {e}"))?;
        out.push((
            *mon_id,
            dev_id.clone(),
            out_path.to_string_lossy().to_string(),
            *mw,
            *mh,
        ));
    }

    Ok((out, start.elapsed().as_secs_f32() * 1000.0))
}

/// Loads a crisp up-to-1280px preview image for the interactive Frame Editor modal.
pub fn load_editor_preview(src_path: &str) -> Option<ColorImage> {
    let img = image::open(Path::new(src_path)).ok()?;
    let preview = if img.width() > 1280 || img.height() > 1280 {
        img.resize(1280, 1280, FilterType::Triangle).to_rgb8()
    } else {
        img.to_rgb8()
    };
    let (w, h) = (preview.width() as usize, preview.height() as usize);
    Some(ColorImage::from_rgb([w, h], preview.as_raw()))
}
