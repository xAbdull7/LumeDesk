use crate::models::{ColorFamily, HotkeyBinding, LookPreset, Orientation, ThemeMode, WallpaperItem};
use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions};
use std::collections::HashMap;

pub fn sample_wallpapers() -> Vec<WallpaperItem> {
    vec![
        WallpaperItem {
            id: 1,
            title: "Midnight Aurora".to_string(),
            file_name: "sample".to_string(),
            file_path: String::new(),
            width: 3840,
            height: 2160,
            orientation: Orientation::Landscape,
            mood: ThemeMode::Dark,
            mood_detected: true,
            favorite: false,
            is_sample: true,
            palette: [0x090d1f, 0x1e2958, 0x3b82f6, 0x34d399],
            sun_pos: [0.72, 0.28],
            style_seed: 1,
            color_family: ColorFamily::Cool,
            dhash: None,
            file_size: 0,
        },
        WallpaperItem {
            id: 2,
            title: "Obsidian Ember".to_string(),
            file_name: "sample".to_string(),
            file_path: String::new(),
            width: 2560,
            height: 1440,
            orientation: Orientation::Landscape,
            mood: ThemeMode::Dark,
            mood_detected: true,
            favorite: false,
            is_sample: true,
            palette: [0x0c0a09, 0x2c1b15, 0x9a3412, 0xf97316],
            sun_pos: [0.24, 0.34],
            style_seed: 2,
            color_family: ColorFamily::Warm,
            dhash: None,
            file_size: 0,
        },
        WallpaperItem {
            id: 3,
            title: "Solar Paper".to_string(),
            file_name: "sample".to_string(),
            file_path: String::new(),
            width: 3840,
            height: 2160,
            orientation: Orientation::Landscape,
            mood: ThemeMode::Light,
            mood_detected: true,
            favorite: false,
            is_sample: true,
            palette: [0xfff7ed, 0xfed7aa, 0xfb923c, 0xc2410c],
            sun_pos: [0.68, 0.30],
            style_seed: 4,
            color_family: ColorFamily::Warm,
            dhash: None,
            file_size: 0,
        },
        WallpaperItem {
            id: 4,
            title: "Nordic Frost".to_string(),
            file_name: "sample".to_string(),
            file_path: String::new(),
            width: 2560,
            height: 1440,
            orientation: Orientation::Landscape,
            mood: ThemeMode::Light,
            mood_detected: true,
            favorite: false,
            is_sample: true,
            palette: [0xf0f7ff, 0xbfdbfe, 0x60a5fa, 0x1e40af],
            sun_pos: [0.32, 0.26],
            style_seed: 5,
            color_family: ColorFamily::Cool,
            dhash: None,
            file_size: 0,
        },
        WallpaperItem {
            id: 5,
            title: "Violet Spire".to_string(),
            file_name: "sample".to_string(),
            file_path: String::new(),
            width: 1440,
            height: 2560,
            orientation: Orientation::Portrait,
            mood: ThemeMode::Dark,
            mood_detected: true,
            favorite: false,
            is_sample: true,
            palette: [0x09051a, 0x3b0764, 0x8b5cf6, 0xec4899],
            sun_pos: [0.50, 0.24],
            style_seed: 7,
            color_family: ColorFamily::Purple,
            dhash: None,
            file_size: 0,
        },
        WallpaperItem {
            id: 6,
            title: "Night Amber".to_string(),
            file_name: "sample".to_string(),
            file_path: String::new(),
            width: 1440,
            height: 2560,
            orientation: Orientation::Portrait,
            mood: ThemeMode::Dark,
            mood_detected: true,
            favorite: false,
            is_sample: true,
            palette: [0x09090d, 0x1e2433, 0xea580c, 0xfbbf24],
            sun_pos: [0.38, 0.28],
            style_seed: 9,
            color_family: ColorFamily::Warm,
            dhash: None,
            file_size: 0,
        },
        WallpaperItem {
            id: 7,
            title: "Ivory Arch".to_string(),
            file_name: "sample".to_string(),
            file_path: String::new(),
            width: 1440,
            height: 2560,
            orientation: Orientation::Portrait,
            mood: ThemeMode::Light,
            mood_detected: true,
            favorite: false,
            is_sample: true,
            palette: [0xfafaf9, 0xe7e5e4, 0xfdba74, 0x9a3412],
            sun_pos: [0.52, 0.26],
            style_seed: 10,
            color_family: ColorFamily::Mono,
            dhash: None,
            file_size: 0,
        },
        WallpaperItem {
            id: 8,
            title: "Glacier Column".to_string(),
            file_name: "sample".to_string(),
            file_path: String::new(),
            width: 1080,
            height: 1920,
            orientation: Orientation::Portrait,
            mood: ThemeMode::Light,
            mood_detected: true,
            favorite: false,
            is_sample: true,
            palette: [0xf0f9ff, 0xbae6fd, 0x0ea5e9, 0x0c4a6e],
            sun_pos: [0.40, 0.22],
            style_seed: 11,
            color_family: ColorFamily::Cool,
            dhash: None,
            file_size: 0,
        },
    ]
}

pub fn sample_looks() -> Vec<LookPreset> {
    vec![
        LookPreset {
            id: 1,
            name: "Split Pebble Night".to_string(),
            caption: "Preview · pick folder for real files".to_string(),
            mode: ThemeMode::Dark,
            main_wp_id: 2,
            vertical_wp_id: 6,
            custom: false,
        },
        LookPreset {
            id: 2,
            name: "Solar Paper".to_string(),
            caption: "Preview · pick folder for real files".to_string(),
            mode: ThemeMode::Light,
            main_wp_id: 3,
            vertical_wp_id: 7,
            custom: false,
        },
        LookPreset {
            id: 3,
            name: "Cobalt Dusk".to_string(),
            caption: "Preview · pick folder for real files".to_string(),
            mode: ThemeMode::Dark,
            main_wp_id: 1,
            vertical_wp_id: 5,
            custom: false,
        },
        LookPreset {
            id: 4,
            name: "Nordic Morning".to_string(),
            caption: "Preview · pick folder for real files".to_string(),
            mode: ThemeMode::Light,
            main_wp_id: 4,
            vertical_wp_id: 8,
            custom: false,
        },
    ]
}

pub fn default_hotkeys() -> Vec<HotkeyBinding> {
    vec![
        HotkeyBinding {
            action: "Toggle Light / Dark",
            shortcut: "Ctrl + Alt + D",
        },
        HotkeyBinding {
            action: "Shuffle Both Displays",
            shortcut: "Ctrl + Alt + W",
        },
        HotkeyBinding {
            action: "Next on Display 1",
            shortcut: "Ctrl + Alt + 1",
        },
        HotkeyBinding {
            action: "Next on Display 2",
            shortcut: "Ctrl + Alt + 2",
        },
        HotkeyBinding {
            action: "Compact / Studio Mode",
            shortcut: "Ctrl + Alt + M",
        },
    ]
}

pub fn generate_sample_textures(
    ctx: &egui::Context,
    wallpapers: &[WallpaperItem],
) -> HashMap<usize, TextureHandle> {
    let mut map = HashMap::with_capacity(wallpapers.len());
    for item in wallpapers.iter().filter(|w| w.is_sample) {
        let (w, h) = match item.orientation {
            Orientation::Landscape => (320usize, 180usize),
            Orientation::Portrait => (180usize, 320usize),
        };
        let image = render_procedural_art(w, h, item);
        let handle = ctx.load_texture(
            format!("lumedesk_sample_{}", item.id),
            image,
            TextureOptions::LINEAR,
        );
        map.insert(item.id, handle);
    }
    map
}

fn hex_to_rgb(hex: u32) -> [f32; 3] {
    [
        ((hex >> 16) & 0xff) as f32,
        ((hex >> 8) & 0xff) as f32,
        (hex & 0xff) as f32,
    ]
}

fn lerp3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let t = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn render_procedural_art(w: usize, h: usize, item: &WallpaperItem) -> ColorImage {
    let c0 = hex_to_rgb(item.palette[0]);
    let c1 = hex_to_rgb(item.palette[1]);
    let c2 = hex_to_rgb(item.palette[2]);
    let c3 = hex_to_rgb(item.palette[3]);
    let seed = item.style_seed as f32;
    let sun_x = item.sun_pos[0];
    let sun_y = item.sun_pos[1];
    let aspect = w as f32 / h as f32;
    let mut pixels = Vec::with_capacity(w * h);

    for y in 0..h {
        let v = y as f32 / (h.saturating_sub(1).max(1)) as f32;
        for x in 0..w {
            let u = x as f32 / (w.saturating_sub(1).max(1)) as f32;
            let diag = (v * 0.84 + u * 0.16).clamp(0.0, 1.0);
            let mut rgb = if diag < 0.52 {
                lerp3(c0, c1, diag / 0.52)
            } else {
                lerp3(c1, c2, (diag - 0.52) / 0.48)
            };

            let ribbon_center =
                0.39 + 0.11 * (u * (4.0 + (seed % 3.0)) + seed * 1.1).sin() + 0.04 * (u * 8.5).cos();
            let ribbon_dist = ((v - ribbon_center).abs() / 0.20).clamp(0.0, 1.0);
            rgb = lerp3(rgb, c3, (1.0 - ribbon_dist).powf(2.4) * 0.44);

            let dx = (u - sun_x) * aspect.min(1.8);
            let dy = v - sun_y;
            let dist = (dx * dx + dy * dy).sqrt();
            let halo = (1.0 - (dist / 0.56).clamp(0.0, 1.0)).powf(2.5) * 0.62;
            let orb = 1.0 - smoothstep(0.072, 0.092, dist);
            let orb_color = match item.mood {
                ThemeMode::Dark => lerp3(c3, [255.0, 250.0, 240.0], 0.56),
                ThemeMode::Light => [255.0, 252.0, 244.0],
            };
            rgb = lerp3(rgb, lerp3(c2, orb_color, 0.65), halo);
            rgb = lerp3(rgb, orb_color, orb * 0.90);

            let ridge_far = 0.62
                + 0.08 * (u * 5.0 + seed * 0.9).sin()
                + 0.04 * (u * 11.2 + seed * 2.3).cos()
                + 0.02 * (u * 21.0 + seed).sin();
            if v > ridge_far {
                let depth = ((v - ridge_far) / 0.36).clamp(0.0, 1.0);
                rgb = lerp3(rgb, lerp3(c2, c1, 0.55 + depth * 0.35), 0.78);
            }

            let ridge_mid = 0.74
                + 0.07 * (u * 4.0 + seed * 2.1 + 1.4).sin()
                + 0.03 * (u * 9.5 + seed * 0.7).cos();
            if v > ridge_mid {
                let depth = ((v - ridge_mid) / 0.28).clamp(0.0, 1.0);
                rgb = lerp3(rgb, lerp3(c1, c0, 0.42 + depth * 0.44), 0.90);
            }

            let ridge_near = 0.86
                + 0.04 * (u * 3.3 + seed * 3.2).sin()
                + 0.02 * (u * 13.0 + seed * 1.6).cos();
            if v > ridge_near {
                rgb = lerp3(rgb, lerp3(c0, c3, 0.08), 0.96);
            }

            let hash = ((x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263)) & 255) as f32;
            let dither = (hash / 255.0 - 0.5) * 1.8;
            pixels.push(Color32::from_rgb(
                (rgb[0] + dither).clamp(0.0, 255.0) as u8,
                (rgb[1] + dither).clamp(0.0, 255.0) as u8,
                (rgb[2] + dither).clamp(0.0, 255.0) as u8,
            ));
        }
    }

    ColorImage {
        size: [w, h],
        pixels,
    }
}
