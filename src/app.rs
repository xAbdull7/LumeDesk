use crate::config::{load_config, save_config, CollectionDef, PersistedConfig, SavedLook};
use crate::crop::{self, CropState};
use crate::dedup::{self, DuplicateGroup};
use crate::fonts::install_system_fonts;
use crate::mock_data::{default_hotkeys, generate_sample_textures, sample_looks, sample_wallpapers};
use crate::models::{
    AppSettings, ColorFamily, FitMode, HotkeyBinding, LibraryOrientFilter, LibraryToneFilter,
    LookPreset, MonitorState, NavTab, Orientation, ScheduleMode, SettingsTab, SlideshowInterval,
    SlideshowPool, ThemeMode, ThemeSettings, ToastMessage, WallpaperItem, WindowMode,
};
use crate::scanner::{load_single_entry, spawn_folders_index, IndexEvent, IndexedEntry, ThumbPool};
use crate::theme::{apply_egui_visuals, Palette};
use crate::win32;
use crate::{COMPACT_MIN_SIZE, COMPACT_SIZE, STUDIO_MIN_SIZE, STUDIO_SIZE};
use eframe::egui::{self, Color32, ColorImage, TextureHandle, TextureOptions, ViewportCommand};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use std::collections::{HashMap, HashSet};
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use crate::win32::tray::{TrayEvent, TrayHandle};
use crate::win32::watcher::FolderWatcher;

pub struct CropEditorState {
    pub mon_id: usize,
    pub wp_id: usize,
    pub crop: CropState,
    pub preview_tex: Option<TextureHandle>,
    pub preview_loading: bool,
    preview_rx: Option<Receiver<Option<ColorImage>>>,
}

enum CropJobDone {
    Ok { mon_name: String, elapsed_ms: f32 },
    Err(String),
}

struct HotkeyBundle {
    _manager: GlobalHotKeyManager,
    toggle_theme: u32,
    shuffle_both: u32,
    next_main: u32,
    next_vert: u32,
    toggle_mode: u32,
}

pub struct LumeDeskApp {
    pub active_tab: NavTab,
    pub window_mode: WindowMode,
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub dupes_open: bool,
    pub dupes_scanning: bool,
    pub duplicate_groups: Vec<DuplicateGroup>,
    pub monitors: Vec<MonitorState>,
    pub wallpapers: Vec<WallpaperItem>,
    pub looks: Vec<LookPreset>,
    pub collections: Vec<CollectionDef>,
    pub textures: HashMap<usize, TextureHandle>,
    pub brand_icon: TextureHandle,
    pub shadow_tex: TextureHandle,
    pub theme_settings: ThemeSettings,
    pub settings: AppSettings,
    pub hotkeys: Vec<HotkeyBinding>,
    pub library_search: String,
    pub library_orient: LibraryOrientFilter,
    pub library_tone: LibraryToneFilter,
    pub library_color: ColorFamily,
    pub library_collection: Option<String>,
    pub new_collection_name: String,
    pub new_look_name: String,
    pub toast: Option<ToastMessage>,
    pub dragging_wp_id: Option<usize>,
    pub crop_editor: Option<CropEditorState>,
    pub indexing: bool,
    pub theme_t: f32,
    pub tab_t: f32,
    pub shuffle_counter: usize,
    pub desktop_icons_visible: bool,
    hwnd_raw: isize,
    last_titlebar_dark: Option<bool>,
    favorites_set: HashSet<String>,
    tone_overrides: HashMap<String, ThemeMode>,
    pub crops: HashMap<String, CropState>,
    pending_saved_looks: Vec<SavedLook>,
    recent_history: HashMap<usize, Vec<usize>>,
    index_rx: Option<Receiver<IndexEvent>>,
    quiet_scan: bool,
    pending_watch_rescan_at: Option<f64>,
    last_prune_removed: usize,
    pre_scan_count: usize,
    watchers: Vec<FolderWatcher>,
    watcher_key: (Vec<String>, bool),
    dupes_rx: Option<Receiver<Vec<DuplicateGroup>>>,
    crop_done_rx: Option<Receiver<CropJobDone>>,
    lockscreen_rx: Option<Receiver<Result<String, String>>>,
    last_schedule_check: Option<Instant>,
    last_auto_theme_target: Option<ThemeMode>,
    pub next_slideshow_at: Option<Instant>,
    pub schedule_summary: Option<String>,
    pub schedule_next_label: Option<String>,
    thumb_pool: ThumbPool,
    requested_thumbs: HashSet<usize>,
    tray: Option<TrayHandle>,
    global_hk: Option<HotkeyBundle>,
    next_wp_id: usize,
    next_look_id: usize,
    window_visible: bool,
    quitting: bool,
}

fn generate_soft_shadow_texture(ctx: &egui::Context) -> TextureHandle {
    let size = 192usize;
    let half = size as f32 * 0.5;
    let box_half = 42.0_f32;
    let corner_r = 14.0_f32;
    let blur_sigma = 17.5_f32;
    let mut pixels = Vec::with_capacity(size * size);

    for y in 0..size {
        for x in 0..size {
            let px = (x as f32 + 0.5 - half).abs() - (box_half - corner_r);
            let py = (y as f32 + 0.5 - half).abs() - (box_half - corner_r);
            let qx = px.max(0.0);
            let qy = py.max(0.0);
            let sdf = (qx * qx + qy * qy).sqrt() + px.max(py).min(0.0) - corner_r;
            let dist = sdf.max(0.0);
            let raw = (-dist * dist / (2.0 * blur_sigma * blur_sigma)).exp();
            let hash = ((x.wrapping_mul(374761393) ^ y.wrapping_mul(668265263)) & 255) as f32;
            let dither = (hash / 255.0 - 0.5) * (1.2 / 255.0);
            let alpha = ((raw + dither).clamp(0.0, 1.0) * 255.0).round() as u8;
            pixels.push(Color32::from_rgba_unmultiplied(0, 0, 0, alpha));
        }
    }

    ctx.load_texture(
        "lumedesk_soft_shadow",
        ColorImage {
            size: [size, size],
            pixels,
        },
        TextureOptions::LINEAR,
    )
}

fn build_global_hotkeys() -> Option<HotkeyBundle> {
    let manager = GlobalHotKeyManager::new().ok()?;
    let mods = Modifiers::CONTROL | Modifiers::ALT;
    let hk_theme = HotKey::new(Some(mods), Code::KeyD);
    let hk_shuffle = HotKey::new(Some(mods), Code::KeyW);
    let hk_next1 = HotKey::new(Some(mods), Code::Digit1);
    let hk_next2 = HotKey::new(Some(mods), Code::Digit2);
    let hk_mode = HotKey::new(Some(mods), Code::KeyM);

    let _ = manager.register(hk_theme);
    let _ = manager.register(hk_shuffle);
    let _ = manager.register(hk_next1);
    let _ = manager.register(hk_next2);
    let _ = manager.register(hk_mode);

    Some(HotkeyBundle {
        _manager: manager,
        toggle_theme: hk_theme.id(),
        shuffle_both: hk_shuffle.id(),
        next_main: hk_next1.id(),
        next_vert: hk_next2.id(),
        toggle_mode: hk_mode.id(),
    })
}

fn extract_hwnd(cc: &eframe::CreationContext<'_>) -> isize {
    if let Ok(handle) = cc.window_handle() {
        if let RawWindowHandle::Win32(h) = handle.as_raw() {
            return h.hwnd.get();
        }
    }
    0
}

impl LumeDeskApp {
    pub fn new(cc: &eframe::CreationContext<'_>, start_hidden: bool) -> Self {
        install_system_fonts(&cc.egui_ctx);

        let cfg = load_config();
        let (real_apps_theme, real_sys_theme) = win32::theme::read_system_theme();
        let hwnd_raw = extract_hwnd(cc);
        win32::sync_titlebar_theme(hwnd_raw, real_apps_theme == ThemeMode::Dark);

        let fit_mode: FitMode = cfg.fit_mode.into();
        let mut wallpapers: Vec<WallpaperItem> = Vec::new();
        let mut textures = HashMap::new();
        let mut requested_thumbs = HashSet::new();
        let mut next_wp_id = 1usize;

        let favorites_set: HashSet<String> = cfg.favorites.iter().cloned().collect();
        let tone_overrides: HashMap<String, ThemeMode> = cfg
            .tone_overrides
            .iter()
            .map(|(k, v)| (k.clone(), (*v).into()))
            .collect();

        let mut folders: Vec<String> = cfg
            .folders
            .iter()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if folders.is_empty() && !cfg.wallpaper_folder.trim().is_empty() {
            folders.push(cfg.wallpaper_folder.trim().to_string());
        }
        let primary_folder = folders.first().cloned().unwrap_or_default();

        let detected = win32::wallpaper::enumerate_monitors().unwrap_or_default();
        let mut monitors = if detected.is_empty() {
            vec![
                MonitorState {
                    id: 0,
                    device_id: String::new(),
                    name: "Display 1".to_string(),
                    width: 2560,
                    height: 1440,
                    left: 0,
                    top: 0,
                    orientation: Orientation::Landscape,
                    fit_mode,
                    wallpaper_id: None,
                },
                MonitorState {
                    id: 1,
                    device_id: String::new(),
                    name: "Display 2".to_string(),
                    width: 1080,
                    height: 1920,
                    left: 2560,
                    top: -290,
                    orientation: Orientation::Portrait,
                    fit_mode,
                    wallpaper_id: None,
                },
            ]
        } else {
            detected
                .into_iter()
                .enumerate()
                .map(|(idx, dm)| {
                    let mut wp_id = None;
                    if let Some(cur_path) = dm.current_wallpaper {
                        if let Some(existing) = wallpapers.iter().find(|w| w.file_path == cur_path)
                        {
                            wp_id = Some(existing.id);
                        } else if let Some((entry, thumb_opt)) = load_single_entry(&cur_path) {
                            let id = next_wp_id;
                            next_wp_id += 1;
                            let mut mood_detected = false;
                            let mut auto_mood = ThemeMode::Dark;
                            let mut color_family = ColorFamily::Mono;
                            let mut dhash = None;
                            if let Some((thumb, m, cf, dh)) = thumb_opt {
                                let tex = cc.egui_ctx.load_texture(
                                    format!("lumedesk_real_{id}"),
                                    thumb,
                                    TextureOptions::LINEAR,
                                );
                                textures.insert(id, tex);
                                requested_thumbs.insert(id);
                                auto_mood = m;
                                color_family = cf;
                                dhash = Some(dh);
                                mood_detected = true;
                            }
                            let mood = tone_overrides
                                .get(&entry.path)
                                .copied()
                                .unwrap_or(auto_mood);
                            let fav = favorites_set.contains(&entry.path);
                            wallpapers.push(WallpaperItem {
                                id,
                                title: entry.title,
                                file_name: entry.file_name,
                                file_path: entry.path,
                                width: entry.width,
                                height: entry.height,
                                orientation: entry.orientation,
                                mood,
                                mood_detected,
                                color_family,
                                dhash,
                                file_size: entry.file_size,
                                favorite: fav,
                                is_sample: false,
                                palette: [0, 0, 0, 0],
                                sun_pos: [0.5, 0.3],
                                style_seed: 0,
                            });
                            wp_id = Some(id);
                        }
                    }
                    MonitorState {
                        id: idx,
                        device_id: dm.device_id,
                        name: format!("Display {}", idx + 1),
                        width: dm.width,
                        height: dm.height,
                        left: dm.left,
                        top: dm.top,
                        orientation: dm.orientation,
                        fit_mode,
                        wallpaper_id: wp_id,
                    }
                })
                .collect()
        };

        let looks = if folders.is_empty() && wallpapers.is_empty() {
            wallpapers = sample_wallpapers();
            textures = generate_sample_textures(&cc.egui_ctx, &wallpapers);
            next_wp_id = wallpapers.iter().map(|w| w.id).max().unwrap_or(0) + 1;
            if let Some(m0) = monitors.get_mut(0) {
                m0.wallpaper_id = Some(2);
            }
            if let Some(m1) = monitors.get_mut(1) {
                m1.wallpaper_id = Some(6);
            }
            sample_looks()
        } else if folders.is_empty() {
            let samples = sample_wallpapers();
            let base_id = next_wp_id;
            let sample_tex = generate_sample_textures(&cc.egui_ctx, &samples);
            for mut s in samples {
                let old_id = s.id;
                let new_id = base_id + old_id;
                s.id = new_id;
                if let Some(t) = sample_tex.get(&old_id) {
                    textures.insert(new_id, t.clone());
                }
                wallpapers.push(s);
            }
            next_wp_id = wallpapers.iter().map(|w| w.id).max().unwrap_or(0) + 1;
            let mut lks = sample_looks();
            for l in &mut lks {
                l.main_wp_id += base_id;
                l.vertical_wp_id += base_id;
            }
            lks
        } else {
            Vec::new()
        };

        const BRAND_RGBA: &[u8] = include_bytes!("../assets/icon/lumedesk-128.rgba");
        let brand_icon = cc.egui_ctx.load_texture(
            "lumedesk_brand_v03",
            ColorImage::from_rgba_unmultiplied([128, 128], BRAND_RGBA),
            TextureOptions::LINEAR,
        );
        let shadow_tex = generate_soft_shadow_texture(&cc.egui_ctx);

        let theme_t = real_apps_theme.target_t();
        apply_egui_visuals(&cc.egui_ctx, Palette::lerp_from(theme_t));

        win32::desktop_icons::start_double_click_listener(cfg.desktop_double_click_toggle);
        let desktop_icons_visible = win32::desktop_icons::are_desktop_icons_visible().unwrap_or(true);
        let start_with_windows = win32::is_run_at_startup_enabled();
        let next_look_id = looks.iter().map(|l| l.id).max().unwrap_or(0) + 1;

        let mut app = Self {
            active_tab: NavTab::Desk,
            window_mode: WindowMode::Studio,
            settings_open: false,
            settings_tab: SettingsTab::General,
            dupes_open: false,
            dupes_scanning: false,
            duplicate_groups: Vec::new(),
            monitors,
            wallpapers,
            looks,
            collections: cfg.collections,
            textures,
            brand_icon,
            shadow_tex,
            theme_settings: ThemeSettings {
                link_apps_and_system: cfg.link_apps_and_system,
                apps_theme: real_apps_theme,
                system_theme: real_sys_theme,
                sync_wallpapers_with_theme: cfg.sync_wallpapers_with_theme,
                abort_timeout_ms: cfg.abort_timeout_ms,
                schedule_mode: cfg.schedule_mode.into(),
                light_start_hour: cfg.light_start_hour,
                dark_start_hour: cfg.dark_start_hour,
                sun_city: cfg.sun_city,
                sun_lat: cfg.sun_lat,
                sun_lon: cfg.sun_lon,
                last_switch_ms: None,
            },
            settings: AppSettings {
                wallpaper_folder: primary_folder,
                folders: folders.clone(),
                scan_subfolders: cfg.scan_subfolders,
                start_with_windows,
                minimize_to_tray: cfg.minimize_to_tray,
                desktop_double_click_toggle: cfg.desktop_double_click_toggle,
                avoid_repeating_recent: cfg.avoid_repeating_recent,
                show_resolution: cfg.show_resolution,
                sync_lock_screen: cfg.sync_lock_screen,
                slideshow_interval: cfg.slideshow_interval.into(),
                slideshow_pool: cfg.slideshow_pool.into(),
                slideshow_collection: cfg.slideshow_collection,
                slideshow_paused: cfg.slideshow_paused,
            },
            hotkeys: default_hotkeys(),
            library_search: String::new(),
            library_orient: LibraryOrientFilter::All,
            library_tone: LibraryToneFilter::All,
            library_color: ColorFamily::All,
            library_collection: None,
            new_collection_name: String::new(),
            new_look_name: String::new(),
            toast: None,
            dragging_wp_id: None,
            crop_editor: None,
            indexing: false,
            theme_t,
            tab_t: NavTab::Desk.index() as f32,
            shuffle_counter: 0,
            desktop_icons_visible,
            hwnd_raw,
            last_titlebar_dark: Some(real_apps_theme == ThemeMode::Dark),
            favorites_set,
            tone_overrides,
            crops: cfg.crops,
            pending_saved_looks: cfg.custom_looks,
            recent_history: HashMap::new(),
            index_rx: None,
            quiet_scan: false,
            pending_watch_rescan_at: None,
            last_prune_removed: 0,
            pre_scan_count: 0,
            watchers: Vec::new(),
            watcher_key: (Vec::new(), false),
            dupes_rx: None,
            crop_done_rx: None,
            lockscreen_rx: None,
            last_schedule_check: None,
            last_auto_theme_target: None,
            next_slideshow_at: None,
            schedule_summary: None,
            schedule_next_label: None,
            thumb_pool: ThumbPool::new(cc.egui_ctx.clone()),
            requested_thumbs,
            tray: Some(TrayHandle::start(cc.egui_ctx.clone(), real_apps_theme, hwnd_raw)),
            global_hk: build_global_hotkeys(),
            next_wp_id,
            next_look_id,
            window_visible: !start_hidden,
            quitting: false,
        };

        // Heartbeat ensures schedule & slideshow evaluate even when hidden in the tray
        let hb_ctx = cc.egui_ctx.clone();
        std::thread::Builder::new()
            .name("lumedesk_heartbeat".into())
            .spawn(move || loop {
                std::thread::sleep(Duration::from_secs(10));
                hb_ctx.request_repaint();
            })
            .ok();

        app.reset_slideshow_timer();
        app.evaluate_schedule_now(&cc.egui_ctx, false);

        if !folders.is_empty() {
            app.start_folder_scan(&cc.egui_ctx);
        }

        app
    }

    pub fn palette(&self) -> Palette {
        Palette::lerp_from(self.theme_t)
    }

    pub fn has_real_folder(&self) -> bool {
        !self.settings.folders.is_empty()
    }

    pub fn wallpaper_by_id(&self, id: usize) -> Option<&WallpaperItem> {
        self.wallpapers.iter().find(|w| w.id == id)
    }

    /// Lazily enqueues a thumbnail decode ONLY when a card is visible on screen.
    pub fn ensure_thumbnail(&mut self, wp_id: usize) {
        if self.textures.contains_key(&wp_id) || self.requested_thumbs.contains(&wp_id) {
            return;
        }
        let Some(wp) = self.wallpapers.iter().find(|w| w.id == wp_id) else {
            return;
        };
        if wp.is_sample || wp.file_path.is_empty() {
            return;
        }
        self.requested_thumbs.insert(wp_id);
        self.thumb_pool
            .request(wp_id, wp.file_path.clone(), wp.orientation);
    }

    fn poll_thumbs(&mut self, ctx: &egui::Context) {
        // Upload at most 10 textures per frame to keep UI silky 60fps
        let mut uploaded = 0usize;
        while uploaded < 10 {
            let Ok(res) = self.thumb_pool.rx.try_recv() else {
                break;
            };
            let tex = ctx.load_texture(
                format!("lumedesk_real_{}", res.id),
                res.image,
                TextureOptions::LINEAR,
            );
            self.textures.insert(res.id, tex);
            if let Some(wp) = self.wallpapers.iter_mut().find(|w| w.id == res.id) {
                if !self.tone_overrides.contains_key(&wp.file_path) {
                    wp.mood = res.auto_mood;
                }
                wp.color_family = res.color_family;
                wp.dhash = Some(res.dhash);
                wp.mood_detected = true;
            }
            uploaded += 1;
        }
    }

    pub fn save_persisted(&self) {
        let custom_looks: Vec<SavedLook> = self
            .looks
            .iter()
            .filter(|l| l.custom)
            .filter_map(|l| {
                let m = self.wallpaper_by_id(l.main_wp_id)?;
                let v = self.wallpaper_by_id(l.vertical_wp_id)?;
                if m.file_path.is_empty() || v.file_path.is_empty() {
                    return None;
                }
                Some(SavedLook {
                    name: l.name.clone(),
                    mode: l.mode.into(),
                    main_path: m.file_path.clone(),
                    vertical_path: v.file_path.clone(),
                    collection: None,
                })
            })
            .collect();

        let fit_mode = self
            .monitors
            .first()
            .map(|m| m.fit_mode)
            .unwrap_or(FitMode::Fill);

        let cfg = PersistedConfig {
            wallpaper_folder: self.settings.folders.first().cloned().unwrap_or_default(),
            folders: self.settings.folders.clone(),
            scan_subfolders: self.settings.scan_subfolders,
            minimize_to_tray: self.settings.minimize_to_tray,
            avoid_repeating_recent: self.settings.avoid_repeating_recent,
            show_resolution: self.settings.show_resolution,
            desktop_double_click_toggle: self.settings.desktop_double_click_toggle,
            sync_lock_screen: self.settings.sync_lock_screen,
            slideshow_interval: self.settings.slideshow_interval.into(),
            slideshow_pool: self.settings.slideshow_pool.into(),
            slideshow_collection: self.settings.slideshow_collection.clone(),
            slideshow_paused: self.settings.slideshow_paused,
            link_apps_and_system: self.theme_settings.link_apps_and_system,
            sync_wallpapers_with_theme: self.theme_settings.sync_wallpapers_with_theme,
            abort_timeout_ms: self.theme_settings.abort_timeout_ms,
            schedule_mode: self.theme_settings.schedule_mode.into(),
            light_start_hour: self.theme_settings.light_start_hour,
            dark_start_hour: self.theme_settings.dark_start_hour,
            sun_city: self.theme_settings.sun_city.clone(),
            sun_lat: self.theme_settings.sun_lat,
            sun_lon: self.theme_settings.sun_lon,
            fit_mode: fit_mode.into(),
            favorites: self.favorites_set.iter().cloned().collect(),
            collections: self.collections.clone(),
            tone_overrides: self
                .tone_overrides
                .iter()
                .map(|(k, v)| (k.clone(), (*v).into()))
                .collect(),
            crops: self.crops.clone(),
            custom_looks,
        };
        save_config(&cfg);
    }

    pub fn pick_wallpaper_folder(&mut self, ctx: &egui::Context) {
        self.add_wallpaper_folder(ctx);
    }

    pub fn add_wallpaper_folder(&mut self, ctx: &egui::Context) {
        let mut dialog = rfd::FileDialog::new().set_title("Add Wallpaper Folder");
        if let Some(first) = self.settings.folders.first() {
            dialog = dialog.set_directory(first);
        }
        if let Some(folder) = dialog.pick_folder() {
            let path = folder.to_string_lossy().to_string();
            if !self.settings.folders.iter().any(|f| f.eq_ignore_ascii_case(&path)) {
                self.settings.folders.push(path.clone());
                self.settings.wallpaper_folder = self.settings.folders.first().cloned().unwrap_or_default();
                self.wallpapers.retain(|w| !w.is_sample);
                self.looks.retain(|l| !l.caption.starts_with("Preview"));
                self.save_persisted();
                self.start_folder_scan(ctx);
            } else {
                self.push_toast(ctx, "Folder already added", path);
            }
        }
    }

    pub fn remove_wallpaper_folder(&mut self, ctx: &egui::Context, index: usize) {
        if index >= self.settings.folders.len() {
            return;
        }
        let removed = self.settings.folders.remove(index);
        self.settings.wallpaper_folder = self.settings.folders.first().cloned().unwrap_or_default();
        let active_ids: HashSet<usize> = self.monitors.iter().filter_map(|m| m.wallpaper_id).collect();
        let prefix = removed.to_ascii_lowercase();
        let mut drop_ids = Vec::new();
        self.wallpapers.retain(|w| {
            let in_removed = w.file_path.to_ascii_lowercase().starts_with(&prefix);
            if in_removed && !active_ids.contains(&w.id) {
                drop_ids.push(w.id);
                false
            } else {
                true
            }
        });
        for id in drop_ids {
            self.textures.remove(&id);
            self.requested_thumbs.remove(&id);
        }
        self.save_persisted();
        self.push_toast(ctx, "Folder removed", removed);
    }

    pub fn start_folder_scan(&mut self, ctx: &egui::Context) {
        if self.settings.folders.is_empty() {
            self.add_wallpaper_folder(ctx);
            return;
        }
        self.start_folder_scan_inner(ctx, false);
    }

    fn start_folder_scan_inner(&mut self, ctx: &egui::Context, quiet: bool) {
        let valid_folders: Vec<String> = self
            .settings
            .folders
            .iter()
            .filter(|f| std::path::Path::new(f.as_str()).is_dir())
            .cloned()
            .collect();
        if valid_folders.is_empty() {
            if !quiet && !self.settings.folders.is_empty() {
                self.push_toast(ctx, "Folders not found", "Check Settings → Library");
            }
            return;
        }

        let removed = self.prune_missing_wallpapers();
        let existing: HashSet<String> = self
            .wallpapers
            .iter()
            .filter(|w| !w.is_sample && !w.file_path.is_empty())
            .map(|w| w.file_path.clone())
            .collect();

        self.quiet_scan = quiet;
        self.last_prune_removed = removed;
        self.pre_scan_count = self.wallpapers.len();
        self.indexing = true;
        self.index_rx = Some(spawn_folders_index(
            valid_folders,
            self.settings.scan_subfolders,
            existing,
            ctx.clone(),
        ));
    }

    fn prune_missing_wallpapers(&mut self) -> usize {
        let active_ids: HashSet<usize> = self
            .monitors
            .iter()
            .filter_map(|m| m.wallpaper_id)
            .collect();
        let mut removed_ids = Vec::new();
        self.wallpapers.retain(|w| {
            if w.is_sample || w.file_path.is_empty() || std::path::Path::new(&w.file_path).exists() {
                true
            } else if !active_ids.contains(&w.id) {
                removed_ids.push(w.id);
                false
            } else {
                true
            }
        });
        let removed_count = removed_ids.len();
        for id in removed_ids {
            self.textures.remove(&id);
            self.requested_thumbs.remove(&id);
            self.looks.retain(|l| l.main_wp_id != id && l.vertical_wp_id != id);
        }
        removed_count
    }

    fn poll_watcher(&mut self, ctx: &egui::Context) {
        let recursive = self.settings.scan_subfolders;
        let key = (self.settings.folders.clone(), recursive);
        if self.watcher_key != key {
            self.watchers.clear();
            for folder in &key.0 {
                if std::path::Path::new(folder.as_str()).is_dir() {
                    if let Some(w) = FolderWatcher::start(folder.clone(), recursive, ctx.clone()) {
                        self.watchers.push(w);
                    }
                }
            }
            self.watcher_key = key;
            self.pending_watch_rescan_at = None;
        }

        let mut any_changed = false;
        for w in &self.watchers {
            if w.poll_changed() {
                any_changed = true;
            }
        }
        if any_changed {
            let now = ctx.input(|i| i.time);
            self.pending_watch_rescan_at = Some(now + 0.65);
        }

        if let Some(due) = self.pending_watch_rescan_at {
            let now = ctx.input(|i| i.time);
            if now >= due && !self.indexing {
                self.pending_watch_rescan_at = None;
                self.start_folder_scan_inner(ctx, true);
            } else {
                ctx.request_repaint_after(Duration::from_millis(120));
            }
        }
    }

    pub fn create_collection(&mut self, ctx: &egui::Context, raw_name: String) {
        let name = raw_name.trim().to_string();
        if name.is_empty() {
            return;
        }
        if self.collections.iter().any(|c| c.name.eq_ignore_ascii_case(&name)) {
            self.push_toast(ctx, "Collection exists", name);
            return;
        }
        self.collections.push(CollectionDef {
            name: name.clone(),
            paths: Vec::new(),
        });
        self.library_collection = Some(name.clone());
        self.new_collection_name.clear();
        self.save_persisted();
        self.push_toast(ctx, format!("Created \"{name}\""), "Right-click any card to add");
    }

    pub fn delete_collection(&mut self, ctx: &egui::Context, name: &str) {
        self.collections.retain(|c| c.name != name);
        if self.library_collection.as_deref() == Some(name) {
            self.library_collection = None;
        }
        if self.settings.slideshow_collection.as_deref() == Some(name) {
            self.settings.slideshow_collection = None;
        }
        self.save_persisted();
        self.push_toast(ctx, format!("Removed \"{name}\""), "Wallpapers kept");
    }

    pub fn is_in_collection(&self, col_name: &str, file_path: &str) -> bool {
        self.collections
            .iter()
            .find(|c| c.name == col_name)
            .is_some_and(|c| c.paths.iter().any(|p| p == file_path))
    }

    pub fn toggle_in_collection(&mut self, ctx: &egui::Context, col_name: &str, file_path: &str) {
        let Some(col) = self.collections.iter_mut().find(|c| c.name == col_name) else {
            return;
        };
        if let Some(pos) = col.paths.iter().position(|p| p == file_path) {
            col.paths.remove(pos);
            self.push_toast(ctx, format!("Removed from {col_name}"), "");
        } else {
            col.paths.push(file_path.to_string());
            self.push_toast(ctx, format!("Added to {col_name}"), "");
        }
        self.save_persisted();
    }

    pub fn start_duplicate_scan(&mut self, ctx: &egui::Context) {
        self.dupes_open = true;
        self.dupes_scanning = true;
        self.duplicate_groups.clear();
        let items: Vec<(usize, String, u64, Option<u64>)> = self
            .wallpapers
            .iter()
            .filter(|w| !w.is_sample && !w.file_path.is_empty())
            .map(|w| (w.id, w.file_path.clone(), w.file_size, w.dhash))
            .collect();
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx_c = ctx.clone();
        std::thread::Builder::new()
            .name("lumedesk_dedup".into())
            .spawn(move || {
                let groups = dedup::find_duplicates(items);
                let _ = tx.send(groups);
                ctx_c.request_repaint();
            })
            .ok();
        self.dupes_rx = Some(rx);
    }

    fn poll_dupes(&mut self) {
        let mut done = None;
        if let Some(rx) = &self.dupes_rx {
            if let Ok(groups) = rx.try_recv() {
                done = Some(groups);
            }
        }
        if let Some(mut groups) = done {
            self.dupes_rx = None;
            self.dupes_scanning = false;
            for g in &mut groups {
                dedup::sort_keep_best(g, &self.wallpapers);
            }
            self.duplicate_groups = groups;
        }
    }

    pub fn recycle_duplicate(&mut self, ctx: &egui::Context, wp_id: usize) {
        let Some(wp) = self.wallpaper_by_id(wp_id).cloned() else {
            return;
        };
        match dedup::move_to_recycle_bin(&wp.file_path) {
            Ok(()) => {
                self.wallpapers.retain(|w| w.id != wp_id);
                self.textures.remove(&wp_id);
                self.requested_thumbs.remove(&wp_id);
                for g in &mut self.duplicate_groups {
                    g.wp_ids.retain(|&id| id != wp_id);
                }
                self.duplicate_groups.retain(|g| g.wp_ids.len() >= 2);
                self.looks.retain(|l| l.main_wp_id != wp_id && l.vertical_wp_id != wp_id);
                self.push_toast(ctx, "Moved to Recycle Bin", wp.title);
            }
            Err(err) => self.push_toast(ctx, "Delete failed", err),
        }
    }

    pub fn span_wallpaper_across_displays(&mut self, ctx: &egui::Context, wp_id: usize) {
        let Some(wp) = self.wallpaper_by_id(wp_id).cloned() else {
            return;
        };
        if wp.is_sample || wp.file_path.is_empty() || self.monitors.len() < 2 {
            self.push_toast(ctx, "Need 2+ displays & real image", "");
            return;
        }
        let mons: Vec<(usize, String, i32, i32, u32, u32)> = self
            .monitors
            .iter()
            .map(|m| (m.id, m.device_id.clone(), m.left, m.top, m.width, m.height))
            .collect();
        let src = wp.file_path.clone();
        let fit = self.monitors.first().map(|m| m.fit_mode).unwrap_or(FitMode::Fill);
        for m in &mut self.monitors {
            m.wallpaper_id = Some(wp.id);
        }
        self.push_toast(ctx, "Spanning across displays…", wp.title);

        let (tx, rx) = std::sync::mpsc::channel();
        let ctx_c = ctx.clone();
        std::thread::Builder::new()
            .name("lumedesk_dual_span".into())
            .spawn(move || {
                let res = match crop::render_dual_span(&src, &mons, CropState::default()) {
                    Ok((slices, ms)) => {
                        let mut err = None;
                        for (_mid, dev_id, path, _w, _h) in slices {
                            if let Err(e) = win32::wallpaper::set_monitor_wallpaper(&dev_id, &path, fit) {
                                err = Some(e);
                                break;
                            }
                        }
                        match err {
                            Some(e) => CropJobDone::Err(e),
                            None => CropJobDone::Ok {
                                mon_name: "all displays (span)".to_string(),
                                elapsed_ms: ms,
                            },
                        }
                    }
                    Err(e) => CropJobDone::Err(e),
                };
                let _ = tx.send(res);
                ctx_c.request_repaint();
            })
            .ok();
        self.crop_done_rx = Some(rx);
    }

    fn ingest_indexed_entry(&mut self, entry: IndexedEntry) {
        if self.wallpapers.iter().any(|w| w.file_path == entry.path) {
            return;
        }
        let id = self.next_wp_id;
        self.next_wp_id += 1;
        let override_mood = self.tone_overrides.get(&entry.path).copied();
        let mood = override_mood.unwrap_or(ThemeMode::Dark);
        let favorite = self.favorites_set.contains(&entry.path);
        self.wallpapers.push(WallpaperItem {
            id,
            title: entry.title,
            file_name: entry.file_name,
            file_path: entry.path,
            width: entry.width,
            height: entry.height,
            orientation: entry.orientation,
            mood,
            mood_detected: override_mood.is_some(),
            color_family: ColorFamily::Mono,
            dhash: None,
            file_size: entry.file_size,
            favorite,
            is_sample: false,
            palette: [0, 0, 0, 0],
            sun_pos: [0.5, 0.3],
            style_seed: 0,
        });
    }

    fn resolve_pending_looks(&mut self) {
        if self.pending_saved_looks.is_empty() {
            return;
        }
        let mut remaining = Vec::new();
        for saved in std::mem::take(&mut self.pending_saved_looks) {
            let main_id = self
                .wallpapers
                .iter()
                .find(|w| w.file_path == saved.main_path)
                .map(|w| w.id);
            let vert_id = self
                .wallpapers
                .iter()
                .find(|w| w.file_path == saved.vertical_path)
                .map(|w| w.id);
            if let (Some(mid), Some(vid)) = (main_id, vert_id) {
                let mt = self.wallpaper_by_id(mid).map(|w| w.title.clone()).unwrap_or_default();
                let vt = self.wallpaper_by_id(vid).map(|w| w.title.clone()).unwrap_or_default();
                let id = self.next_look_id;
                self.next_look_id += 1;
                self.looks.push(LookPreset {
                    id,
                    name: saved.name,
                    caption: format!("{mt} + {vt}"),
                    mode: saved.mode.into(),
                    main_wp_id: mid,
                    vertical_wp_id: vid,
                    custom: true,
                });
            } else {
                remaining.push(saved);
            }
        }
        self.pending_saved_looks = remaining;
    }

    fn poll_index(&mut self, ctx: &egui::Context) {
        let mut finished = None;
        let mut batches = Vec::new();
        if let Some(rx) = &self.index_rx {
            while let Ok(evt) = rx.try_recv() {
                match evt {
                    IndexEvent::Batch(items) => batches.push(items),
                    IndexEvent::Done { total, elapsed_ms } => {
                        finished = Some((total, elapsed_ms));
                        break;
                    }
                }
            }
        }
        for batch in batches {
            for entry in batch {
                self.ingest_indexed_entry(entry);
            }
        }
        if let Some((total, elapsed_ms)) = finished {
            self.index_rx = None;
            self.indexing = false;
            self.resolve_pending_looks();
            let added = self.wallpapers.len().saturating_sub(self.pre_scan_count);
            let removed = self.last_prune_removed;
            self.last_prune_removed = 0;
            if self.quiet_scan {
                if added > 0 || removed > 0 {
                    let detail = match (added, removed) {
                        (a, 0) => format!("+{a} new · {elapsed_ms:.0} ms"),
                        (0, r) => format!("-{r} removed · {elapsed_ms:.0} ms"),
                        (a, r) => format!("+{a} · -{r} · {elapsed_ms:.0} ms"),
                    };
                    self.push_toast(ctx, "Library updated", detail);
                }
            } else {
                self.push_toast(
                    ctx,
                    format!("Indexed {total} wallpapers"),
                    format!("{elapsed_ms:.0} ms · live watch active"),
                );
            }
        }
    }

    pub fn push_toast(
        &mut self,
        ctx: &egui::Context,
        text: impl Into<String>,
        detail: impl Into<String>,
    ) {
        self.toast = Some(ToastMessage {
            text: text.into(),
            detail: detail.into(),
            created_at: ctx.input(|i| i.time),
        });
        ctx.request_repaint();
    }

    pub fn crop_key(mon_id: usize, file_path: &str) -> String {
        format!("{mon_id}|{file_path}")
    }

    pub fn crop_for(&self, mon_id: usize, wp_id: usize) -> CropState {
        let Some(wp) = self.wallpaper_by_id(wp_id) else {
            return CropState::default();
        };
        if wp.file_path.is_empty() {
            return CropState::default();
        }
        self.crops
            .get(&Self::crop_key(mon_id, &wp.file_path))
            .copied()
            .unwrap_or_default()
    }

    pub fn open_crop_editor(&mut self, ctx: &egui::Context, mon_id: usize, wp_id: usize) {
        let Some(wp) = self.wallpaper_by_id(wp_id).cloned() else {
            return;
        };
        if wp.is_sample || wp.file_path.is_empty() {
            self.push_toast(ctx, "Pick a real folder first", "Crop works on local images");
            return;
        }
        let crop = self.crop_for(mon_id, wp_id);
        let (tx, rx) = std::sync::mpsc::channel();
        let src = wp.file_path.clone();
        let ctx_c = ctx.clone();
        std::thread::Builder::new()
            .name("lumedesk_crop_preview".into())
            .spawn(move || {
                let img = crop::load_editor_preview(&src);
                let _ = tx.send(img);
                ctx_c.request_repaint();
            })
            .ok();

        self.crop_editor = Some(CropEditorState {
            mon_id,
            wp_id,
            crop,
            preview_tex: None,
            preview_loading: true,
            preview_rx: Some(rx),
        });
    }

    pub fn commit_crop(&mut self, ctx: &egui::Context, mon_id: usize, wp_id: usize, crop: CropState) {
        let Some(wp) = self.wallpaper_by_id(wp_id).cloned() else {
            return;
        };
        let (dev_id, mon_name, mw, mh, fit) = {
            let Some(mon) = self.monitors.iter_mut().find(|m| m.id == mon_id) else {
                return;
            };
            mon.wallpaper_id = Some(wp.id);
            (
                mon.device_id.clone(),
                mon.name.clone(),
                mon.width,
                mon.height,
                mon.fit_mode,
            )
        };
        let key = Self::crop_key(mon_id, &wp.file_path);
        if crop.is_default() {
            self.crops.remove(&key);
        } else {
            self.crops.insert(key, crop);
        }
        self.save_persisted();

        if wp.file_path.is_empty() || dev_id.is_empty() {
            return;
        }

        let src = wp.file_path.clone();
        self.push_toast(ctx, format!("Framing for {mon_name}…"), wp.title);

        let (tx, rx) = std::sync::mpsc::channel();
        let ctx_c = ctx.clone();
        std::thread::Builder::new()
            .name("lumedesk_crop_render".into())
            .spawn(move || {
                let out = if crop.is_default() {
                    win32::wallpaper::set_monitor_wallpaper(&dev_id, &src, fit)
                        .map(|ms| CropJobDone::Ok { mon_name, elapsed_ms: ms })
                        .unwrap_or_else(CropJobDone::Err)
                } else {
                    match crop::render_cropped_wallpaper(&src, mw, mh, crop) {
                        Ok((rendered_path, r_ms)) => {
                            match win32::wallpaper::set_monitor_wallpaper(&dev_id, &rendered_path, fit) {
                                Ok(s_ms) => CropJobDone::Ok {
                                    mon_name,
                                    elapsed_ms: r_ms + s_ms,
                                },
                                Err(e) => CropJobDone::Err(e),
                            }
                        }
                        Err(e) => CropJobDone::Err(e),
                    }
                };
                let _ = tx.send(out);
                ctx_c.request_repaint();
            })
            .ok();
        self.crop_done_rx = Some(rx);
        if mon_id == 0 && self.settings.sync_lock_screen {
            self.trigger_lockscreen_sync(ctx, wp.file_path, mw, mh, crop, false);
        }
    }

    pub fn sync_lock_screen_now(&mut self, ctx: &egui::Context) {
        let Some(mon0) = self.monitors.get(0).cloned() else {
            self.push_toast(ctx, "No primary display", "Connect a display");
            return;
        };
        let Some(wp_id) = mon0.wallpaper_id else {
            self.push_toast(ctx, "Assign Display 1 first", "Need a wallpaper");
            return;
        };
        let Some(wp) = self.wallpaper_by_id(wp_id).cloned() else {
            return;
        };
        if wp.is_sample || wp.file_path.is_empty() {
            self.push_toast(ctx, "Pick a real folder first", "Lock Screen needs local image");
            return;
        }
        let crop = self.crop_for(0, wp_id);
        self.trigger_lockscreen_sync(ctx, wp.file_path, mon0.width, mon0.height, crop, true);
    }

    fn trigger_lockscreen_sync(
        &mut self,
        ctx: &egui::Context,
        src_path: String,
        mw: u32,
        mh: u32,
        crop: CropState,
        notify_on_ok: bool,
    ) {
        let (tx, rx) = std::sync::mpsc::channel();
        win32::lockscreen::sync_lock_screen_async(src_path, mw, mh, crop, ctx.clone(), tx);
        self.lockscreen_rx = Some(rx);
        if notify_on_ok {
            self.push_toast(ctx, "Syncing Lock Screen…", "Using Display 1 framing");
        }
    }

    fn poll_lockscreen_jobs(&mut self, ctx: &egui::Context) {
        let mut done = None;
        if let Some(rx) = &self.lockscreen_rx {
            if let Ok(res) = rx.try_recv() {
                done = Some(res);
            }
        }
        if let Some(res) = done {
            self.lockscreen_rx = None;
            match res {
                Ok(_) => self.push_toast(ctx, "Lock Screen updated", "Synced with Display 1"),
                Err(err) => self.push_toast(ctx, "Lock Screen sync failed", err),
            }
        }
    }

    pub fn reset_slideshow_timer(&mut self) {
        self.next_slideshow_at = if self.settings.slideshow_paused {
            None
        } else {
            self.settings
                .slideshow_interval
                .secs()
                .map(|s| Instant::now() + Duration::from_secs(s))
        };
    }

    pub fn set_slideshow_interval(&mut self, interval: SlideshowInterval) {
        self.settings.slideshow_interval = interval;
        self.reset_slideshow_timer();
        self.save_persisted();
    }

    pub fn set_slideshow_paused(&mut self, paused: bool) {
        self.settings.slideshow_paused = paused;
        self.reset_slideshow_timer();
        self.save_persisted();
    }

    pub fn slideshow_status_label(&self) -> String {
        if self.settings.slideshow_interval == SlideshowInterval::Off {
            return "Off".to_string();
        }
        if self.settings.slideshow_paused {
            return "Paused".to_string();
        }
        match self.next_slideshow_at {
            Some(due) => {
                let rem = due.saturating_duration_since(Instant::now()).as_secs();
                if rem >= 3600 {
                    format!("Next swap in {}h {}m", rem / 3600, (rem % 3600) / 60)
                } else if rem >= 60 {
                    format!("Next swap in {}m", (rem + 59) / 60)
                } else {
                    format!("Next swap in {rem}s")
                }
            }
            None => "Scheduled".to_string(),
        }
    }

    pub fn advance_slideshow(&mut self, ctx: &egui::Context) {
        let mode = self.theme_settings.apps_theme;
        let pool_col = self.settings.slideshow_collection.clone();
        let pool: Vec<WallpaperItem> = self
            .wallpapers
            .iter()
            .filter(|w| !w.is_sample && !w.file_path.is_empty())
            .filter(|w| match self.settings.slideshow_pool {
                SlideshowPool::All => true,
                SlideshowPool::Favorites => w.favorite,
                SlideshowPool::Collection => match &pool_col {
                    Some(name) => self.is_in_collection(name, &w.file_path),
                    None => true,
                },
            })
            .cloned()
            .collect();
        if pool.is_empty() {
            return;
        }

        let targets: Vec<(usize, Orientation, Option<usize>)> = self
            .monitors
            .iter()
            .map(|m| (m.id, m.orientation, m.wallpaper_id))
            .collect();

        for (mon_id, orient, current) in targets {
            self.shuffle_counter = self.shuffle_counter.wrapping_add(1);
            let recent = self.recent_history.get(&mon_id).cloned().unwrap_or_default();

            let mut cands: Vec<usize> = pool
                .iter()
                .filter(|w| w.orientation == orient && (!w.mood_detected || w.mood == mode))
                .filter(|w| Some(w.id) != current)
                .filter(|w| !self.settings.avoid_repeating_recent || !recent.contains(&w.id))
                .map(|w| w.id)
                .collect();
            if cands.is_empty() {
                cands = pool
                    .iter()
                    .filter(|w| w.orientation == orient && Some(w.id) != current)
                    .map(|w| w.id)
                    .collect();
            }
            if cands.is_empty() {
                cands = pool
                    .iter()
                    .filter(|w| Some(w.id) != current)
                    .map(|w| w.id)
                    .collect();
            }
            if !cands.is_empty() {
                let pick = cands[self.shuffle_counter % cands.len()];
                self.assign_wallpaper(ctx, mon_id, pick);
            }
        }
        self.reset_slideshow_timer();
    }

    pub fn evaluate_schedule_now(&mut self, ctx: &egui::Context, force_apply: bool) {
        self.last_schedule_check = Some(Instant::now());
        if self.theme_settings.schedule_mode == ScheduleMode::Manual {
            self.schedule_summary = None;
            self.schedule_next_label = None;
            self.last_auto_theme_target = None;
            return;
        }

        let now = crate::schedule::local_now();
        let Some(eval) = crate::schedule::evaluate_schedule(
            self.theme_settings.schedule_mode,
            self.theme_settings.light_start_hour,
            self.theme_settings.dark_start_hour,
            self.theme_settings.sun_lat,
            self.theme_settings.sun_lon,
            now,
        ) else {
            return;
        };

        self.schedule_summary = Some(eval.summary);
        self.schedule_next_label = Some(eval.next_label);

        let transition_due = force_apply || self.last_auto_theme_target != Some(eval.target);
        if transition_due {
            self.last_auto_theme_target = Some(eval.target);
            if self.theme_settings.apps_theme != eval.target {
                self.set_apps_theme(ctx, eval.target);
            }
        }
    }

    fn poll_scheduler_and_slideshow(&mut self, ctx: &egui::Context) {
        let should_check = self
            .last_schedule_check
            .map(|t| t.elapsed() >= Duration::from_secs(10))
            .unwrap_or(true);
        if should_check {
            self.evaluate_schedule_now(ctx, false);
        }

        if !self.settings.slideshow_paused && self.settings.slideshow_interval != SlideshowInterval::Off {
            if let Some(due) = self.next_slideshow_at {
                if Instant::now() >= due {
                    self.advance_slideshow(ctx);
                }
            } else {
                self.reset_slideshow_timer();
            }
        }
    }

    fn poll_crop_jobs(&mut self, ctx: &egui::Context) {
        if let Some(editor) = &mut self.crop_editor {
            if let Some(rx) = &editor.preview_rx {
                if let Ok(img_opt) = rx.try_recv() {
                    if let Some(img) = img_opt {
                        editor.preview_tex = Some(ctx.load_texture(
                            "lumedesk_crop_hd",
                            img,
                            TextureOptions::LINEAR,
                        ));
                    }
                    editor.preview_loading = false;
                    editor.preview_rx = None;
                }
            }
        }

        let mut done = None;
        if let Some(rx) = &self.crop_done_rx {
            if let Ok(res) = rx.try_recv() {
                done = Some(res);
            }
        }
        if let Some(res) = done {
            self.crop_done_rx = None;
            match res {
                CropJobDone::Ok { mon_name, elapsed_ms } => {
                    self.push_toast(ctx, format!("Framed for {mon_name}"), format!("{elapsed_ms:.0} ms · saved"));
                }
                CropJobDone::Err(err) => self.push_toast(ctx, "Frame failed", err),
            }
        }
    }

    pub fn suggest_pair_look(&mut self, ctx: &egui::Context) {
        let mode = self.theme_settings.apps_theme;
        let pick_orient = |orient: Orientation, skip: usize| -> Option<usize> {
            self.wallpapers
                .iter()
                .filter(|w| w.orientation == orient && (!w.mood_detected || w.mood == mode))
                .nth(skip)
                .map(|w| w.id)
                .or_else(|| self.wallpapers.iter().find(|w| w.orientation == orient).map(|w| w.id))
                .or_else(|| self.wallpapers.first().map(|w| w.id))
        };
        let skip = self.shuffle_counter % 5;
        self.shuffle_counter = self.shuffle_counter.wrapping_add(1);
        let Some(mid) = pick_orient(Orientation::Landscape, skip) else {
            self.push_toast(ctx, "Add wallpapers first", "Pick a folder");
            return;
        };
        let Some(vid) = pick_orient(Orientation::Portrait, skip) else {
            return;
        };
        let mt = self.wallpaper_by_id(mid).map(|w| w.title.clone()).unwrap_or_default();
        let vt = self.wallpaper_by_id(vid).map(|w| w.title.clone()).unwrap_or_default();
        let id = self.next_look_id;
        self.next_look_id += 1;
        let name = format!("{} Pair {id}", mode.label());
        self.looks.push(LookPreset {
            id,
            name: name.clone(),
            caption: format!("{mt} + {vt}"),
            mode,
            main_wp_id: mid,
            vertical_wp_id: vid,
            custom: true,
        });
        self.save_persisted();
        self.apply_look(ctx, id);
    }

    pub fn assign_wallpaper(&mut self, ctx: &egui::Context, monitor_id: usize, wallpaper_id: usize) {
        let Some(wp) = self.wallpaper_by_id(wallpaper_id).cloned() else {
            return;
        };
        let Some(monitor) = self.monitors.iter_mut().find(|m| m.id == monitor_id) else {
            return;
        };
        monitor.wallpaper_id = Some(wp.id);
        let mon_name = monitor.name.clone();
        let dev_id = monitor.device_id.clone();
        let mw = monitor.width;
        let mh = monitor.height;
        let fit = monitor.fit_mode;

        let hist = self.recent_history.entry(monitor_id).or_default();
        hist.retain(|&id| id != wp.id);
        hist.push(wp.id);
        if hist.len() > 24 {
            hist.remove(0);
        }

        if wp.is_sample || dev_id.is_empty() || wp.file_path.is_empty() {
            self.push_toast(
                ctx,
                format!("{} → {}", wp.title, mon_name),
                "Pick folder to apply real files",
            );
            return;
        }

        // Reuse any saved framing crop automatically for this (monitor, wallpaper)!
        let saved_crop = self
            .crops
            .get(&Self::crop_key(monitor_id, &wp.file_path))
            .copied();
        if let Some(crop) = saved_crop.filter(|c| !c.is_default()) {
            let src = wp.file_path.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            let ctx_c = ctx.clone();
            std::thread::Builder::new()
                .name("lumedesk_apply_crop".into())
                .spawn(move || {
                    let out = match crop::render_cropped_wallpaper(&src, mw, mh, crop) {
                        Ok((p, r_ms)) => match win32::wallpaper::set_monitor_wallpaper(&dev_id, &p, fit) {
                            Ok(s_ms) => CropJobDone::Ok { mon_name, elapsed_ms: r_ms + s_ms },
                            Err(e) => CropJobDone::Err(e),
                        },
                        Err(e) => CropJobDone::Err(e),
                    };
                    let _ = tx.send(out);
                    ctx_c.request_repaint();
                })
                .ok();
            self.crop_done_rx = Some(rx);
            if monitor_id == 0 && self.settings.sync_lock_screen {
                self.trigger_lockscreen_sync(ctx, wp.file_path, mw, mh, crop, false);
            }
            return;
        }

        match win32::wallpaper::set_monitor_wallpaper(&dev_id, &wp.file_path, fit) {
            Ok(ms) => {
                self.push_toast(ctx, format!("{} → {}", wp.title, mon_name), format!("{ms:.1} ms"));
                if monitor_id == 0 && self.settings.sync_lock_screen {
                    self.trigger_lockscreen_sync(
                        ctx,
                        wp.file_path,
                        mw,
                        mh,
                        CropState::default(),
                        false,
                    );
                }
            }
            Err(err) => self.push_toast(ctx, "Wallpaper failed", err),
        }
    }

    pub fn step_monitor_wallpaper(&mut self, ctx: &egui::Context, monitor_id: usize, forward: bool) {
        let Some(monitor) = self.monitors.iter().find(|m| m.id == monitor_id).cloned() else {
            return;
        };
        let matching: Vec<usize> = self
            .wallpapers
            .iter()
            .filter(|w| w.orientation == monitor.orientation)
            .map(|w| w.id)
            .collect();
        if matching.is_empty() {
            return;
        }
        let current_idx = monitor
            .wallpaper_id
            .and_then(|cid| matching.iter().position(|&id| id == cid))
            .unwrap_or(0);
        let next_idx = if forward {
            (current_idx + 1) % matching.len()
        } else if current_idx == 0 {
            matching.len() - 1
        } else {
            current_idx - 1
        };
        self.assign_wallpaper(ctx, monitor_id, matching[next_idx]);
    }

    pub fn shuffle_both(&mut self, ctx: &egui::Context) {
        let targets: Vec<(usize, Orientation, Option<usize>)> = self
            .monitors
            .iter()
            .map(|m| (m.id, m.orientation, m.wallpaper_id))
            .collect();
        for (id, orient, current) in targets {
            self.shuffle_counter = self.shuffle_counter.wrapping_add(1);
            let recent = self.recent_history.get(&id).cloned().unwrap_or_default();
            let mut candidates: Vec<usize> = self
                .wallpapers
                .iter()
                .filter(|w| w.orientation == orient && Some(w.id) != current)
                .filter(|w| !self.settings.avoid_repeating_recent || !recent.contains(&w.id))
                .map(|w| w.id)
                .collect();
            if candidates.is_empty() {
                candidates = self
                    .wallpapers
                    .iter()
                    .filter(|w| w.orientation == orient && Some(w.id) != current)
                    .map(|w| w.id)
                    .collect();
            }
            if !candidates.is_empty() {
                let pick = candidates[self.shuffle_counter % candidates.len()];
                self.assign_wallpaper(ctx, id, pick);
            }
        }
        self.push_toast(ctx, "Shuffled both displays", "Matched aspect ratios");
    }

    pub fn set_fit_mode_all(&mut self, ctx: &egui::Context, fit: FitMode) {
        for m in &mut self.monitors {
            m.fit_mode = fit;
        }
        let _ = win32::wallpaper::set_position(fit);
        self.save_persisted();
        self.push_toast(ctx, format!("Fit mode: {}", fit.label()), "Saved");
    }

    pub fn toggle_favorite(&mut self, wallpaper_id: usize) {
        if let Some(wp) = self.wallpapers.iter_mut().find(|w| w.id == wallpaper_id) {
            wp.favorite = !wp.favorite;
            if !wp.file_path.is_empty() {
                if wp.favorite {
                    self.favorites_set.insert(wp.file_path.clone());
                } else {
                    self.favorites_set.remove(&wp.file_path);
                }
                self.save_persisted();
            }
        }
    }

    pub fn flip_wallpaper_tone(&mut self, ctx: &egui::Context, wallpaper_id: usize) {
        let mut msg = None;
        if let Some(wp) = self.wallpapers.iter_mut().find(|w| w.id == wallpaper_id) {
            wp.mood = wp.mood.flipped();
            wp.mood_detected = true;
            if !wp.file_path.is_empty() {
                self.tone_overrides.insert(wp.file_path.clone(), wp.mood);
            }
            msg = Some(format!("{} tagged {}", wp.title, wp.mood.label()));
        }
        if let Some(text) = msg {
            self.save_persisted();
            self.push_toast(ctx, text, "Manual override saved");
        }
    }

    pub fn set_apps_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        self.theme_settings.apps_theme = mode;
        if self.theme_settings.link_apps_and_system {
            self.theme_settings.system_theme = mode;
        }
        self.commit_theme_change(ctx, mode);
    }

    pub fn set_system_theme(&mut self, ctx: &egui::Context, mode: ThemeMode) {
        self.theme_settings.system_theme = mode;
        if self.theme_settings.link_apps_and_system {
            self.theme_settings.apps_theme = mode;
        }
        self.commit_theme_change(ctx, self.theme_settings.apps_theme);
    }

    fn commit_theme_change(&mut self, ctx: &egui::Context, mood: ThemeMode) {
        let dark = self.theme_settings.apps_theme == ThemeMode::Dark;
        win32::sync_titlebar_theme(self.hwnd_raw, dark);
        self.last_titlebar_dark = Some(dark);

        if let Some(tb) = &self.tray {
            tb.set_tooltip_mode(mood);
        }

        let res = win32::theme::apply_windows_theme(
            self.theme_settings.apps_theme,
            self.theme_settings.system_theme,
            self.theme_settings.abort_timeout_ms,
        );

        let ms = match res {
            Ok(elapsed) => {
                self.theme_settings.last_switch_ms = Some(elapsed);
                Some(elapsed)
            }
            Err(err) => {
                self.push_toast(ctx, "Theme write failed", err);
                return;
            }
        };

        let mut paired = false;
        if self.theme_settings.sync_wallpapers_with_theme {
            if let Some(look) = self.looks.iter().find(|l| l.mode == mood).cloned() {
                if let Some(m0) = self.monitors.get(0).cloned() {
                    if !self
                        .wallpaper_by_id(look.main_wp_id)
                        .map(|w| w.is_sample)
                        .unwrap_or(true)
                    {
                        self.assign_wallpaper(ctx, m0.id, look.main_wp_id);
                        paired = true;
                    }
                }
                if let Some(m1) = self.monitors.get(1).cloned() {
                    if !self
                        .wallpaper_by_id(look.vertical_wp_id)
                        .map(|w| w.is_sample)
                        .unwrap_or(true)
                    {
                        self.assign_wallpaper(ctx, m1.id, look.vertical_wp_id);
                        paired = true;
                    }
                }
            }
        }

        let label = if self.theme_settings.link_apps_and_system {
            format!("{} Appearance", mood.label())
        } else {
            format!(
                "Apps {} · System {}",
                self.theme_settings.apps_theme.label(),
                self.theme_settings.system_theme.label()
            )
        };
        let detail = match (ms, paired) {
            (Some(t), true) => format!("{t:.1} ms · paired Look applied"),
            (Some(t), false) => format!("{t:.1} ms · broadcast sent"),
            _ => "Applied".to_string(),
        };
        self.push_toast(ctx, label, detail);
    }

    pub fn apply_look(&mut self, ctx: &egui::Context, look_id: usize) {
        let Some(look) = self.looks.iter().find(|l| l.id == look_id).cloned() else {
            return;
        };
        if let Some(m0) = self.monitors.get(0).map(|m| m.id) {
            self.assign_wallpaper(ctx, m0, look.main_wp_id);
        }
        if let Some(m1) = self.monitors.get(1).map(|m| m.id) {
            self.assign_wallpaper(ctx, m1, look.vertical_wp_id);
        }
        let prev_sync = self.theme_settings.sync_wallpapers_with_theme;
        self.theme_settings.sync_wallpapers_with_theme = false;
        self.set_apps_theme(ctx, look.mode);
        self.theme_settings.sync_wallpapers_with_theme = prev_sync;
        self.push_toast(ctx, look.name, look.mode.label());
    }

    pub fn is_look_active(&self, look: &LookPreset) -> bool {
        let m0 = self.monitors.get(0).and_then(|m| m.wallpaper_id);
        let m1 = self.monitors.get(1).and_then(|m| m.wallpaper_id);
        self.theme_settings.apps_theme == look.mode
            && m0 == Some(look.main_wp_id)
            && m1 == Some(look.vertical_wp_id)
    }

    pub fn save_current_look(&mut self, ctx: &egui::Context) {
        let (Some(m0_id), Some(m1_id)) = (
            self.monitors.get(0).and_then(|m| m.wallpaper_id),
            self.monitors.get(1).and_then(|m| m.wallpaper_id),
        ) else {
            self.push_toast(ctx, "Assign both displays first", "Need Display 1 & 2");
            return;
        };
        let raw_name = self.new_look_name.trim().to_string();
        let name = if raw_name.is_empty() {
            format!("{} Pair {}", self.theme_settings.apps_theme.label(), self.next_look_id)
        } else {
            raw_name
        };
        let mt = self.wallpaper_by_id(m0_id).map(|w| w.title.clone()).unwrap_or_default();
        let vt = self.wallpaper_by_id(m1_id).map(|w| w.title.clone()).unwrap_or_default();
        let id = self.next_look_id;
        self.next_look_id += 1;
        self.looks.push(LookPreset {
            id,
            name: name.clone(),
            caption: format!("{mt} + {vt}"),
            mode: self.theme_settings.apps_theme,
            main_wp_id: m0_id,
            vertical_wp_id: m1_id,
            custom: true,
        });
        self.new_look_name.clear();
        self.save_persisted();
        self.push_toast(ctx, format!("Saved \"{name}\""), "Persisted to config");
    }

    pub fn delete_look(&mut self, ctx: &egui::Context, look_id: usize) {
        self.looks.retain(|l| l.id != look_id);
        self.save_persisted();
        self.push_toast(ctx, "Removed Look", "Wallpapers kept");
    }

    pub fn toggle_desktop_icons(&mut self, ctx: &egui::Context) {
        match win32::desktop_icons::toggle_desktop_icons_now() {
            Ok(now_visible) => {
                self.desktop_icons_visible = now_visible;
                let msg = if now_visible {
                    "Desktop icons shown"
                } else {
                    "Desktop icons hidden"
                };
                self.push_toast(ctx, msg, "Double-click empty desktop anytime");
            }
            Err(err) => self.push_toast(ctx, "Desktop toggle failed", err),
        }
    }

    pub fn set_double_click_enabled(&mut self, enabled: bool) {
        self.settings.desktop_double_click_toggle = enabled;
        win32::desktop_icons::set_enabled(enabled);
        self.save_persisted();
    }

    pub fn set_start_with_windows(&mut self, ctx: &egui::Context, enabled: bool) {
        match win32::set_run_at_startup(enabled) {
            Ok(()) => {
                self.settings.start_with_windows = enabled;
                self.push_toast(
                    ctx,
                    if enabled {
                        "Will launch on sign-in"
                    } else {
                        "Startup launch disabled"
                    },
                    "HKCU\\...\\Run",
                );
            }
            Err(err) => self.push_toast(ctx, "Startup toggle failed", err),
        }
    }

    pub fn toggle_window_mode(&mut self, ctx: &egui::Context) {
        self.window_mode = match self.window_mode {
            WindowMode::Studio => {
                ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(egui::vec2(
                    COMPACT_MIN_SIZE[0],
                    COMPACT_MIN_SIZE[1],
                )));
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(
                    COMPACT_SIZE[0],
                    COMPACT_SIZE[1],
                )));
                if self.active_tab == NavTab::Library {
                    self.active_tab = NavTab::Desk;
                }
                WindowMode::Compact
            }
            WindowMode::Compact => {
                ctx.send_viewport_cmd(ViewportCommand::MinInnerSize(egui::vec2(
                    STUDIO_MIN_SIZE[0],
                    STUDIO_MIN_SIZE[1],
                )));
                ctx.send_viewport_cmd(ViewportCommand::InnerSize(egui::vec2(
                    STUDIO_SIZE[0],
                    STUDIO_SIZE[1],
                )));
                WindowMode::Studio
            }
        };
        ctx.request_repaint();
    }

    fn show_window(&mut self, ctx: &egui::Context) {
        self.window_visible = true;
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        let dark = self.theme_settings.apps_theme == ThemeMode::Dark;
        win32::sync_titlebar_theme(self.hwnd_raw, dark);
        ctx.request_repaint();
    }

    fn poll_tray_and_hotkeys(&mut self, ctx: &egui::Context) {
        let mut tray_evts = Vec::new();
        if let Some(tray) = &self.tray {
            while let Some(evt) = tray.try_recv() {
                tray_evts.push(evt);
            }
        }
        for evt in tray_evts {
            match evt {
                TrayEvent::OpenWindow => self.show_window(ctx),
                TrayEvent::ThemeToggled(next, ms) => {
                    self.theme_settings.apps_theme = next;
                    if self.theme_settings.link_apps_and_system {
                        self.theme_settings.system_theme = next;
                    }
                    self.theme_settings.last_switch_ms = Some(ms);
                    self.last_titlebar_dark = Some(next == ThemeMode::Dark);
                    if self.theme_settings.sync_wallpapers_with_theme {
                        if let Some(look) = self.looks.iter().find(|l| l.mode == next).cloned() {
                            if let Some(m0) = self.monitors.get(0).cloned() {
                                if !self
                                    .wallpaper_by_id(look.main_wp_id)
                                    .map(|w| w.is_sample)
                                    .unwrap_or(true)
                                {
                                    self.assign_wallpaper(ctx, m0.id, look.main_wp_id);
                                }
                            }
                            if let Some(m1) = self.monitors.get(1).cloned() {
                                if !self
                                    .wallpaper_by_id(look.vertical_wp_id)
                                    .map(|w| w.is_sample)
                                    .unwrap_or(true)
                                {
                                    self.assign_wallpaper(ctx, m1.id, look.vertical_wp_id);
                                }
                            }
                        }
                    }
                    self.push_toast(
                        ctx,
                        format!("{} Appearance", next.label()),
                        format!("{ms:.1} ms · tray middle-click"),
                    );
                }
                TrayEvent::ShuffleBoth => self.shuffle_both(ctx),
                TrayEvent::NextDisplay1 => self.step_monitor_wallpaper(ctx, 0, true),
                TrayEvent::NextDisplay2 => self.step_monitor_wallpaper(ctx, 1, true),
                TrayEvent::ToggleDesktopIcons => self.toggle_desktop_icons(ctx),
                TrayEvent::Quit => {
                    self.quitting = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
        }

        let mut hk_ids = Vec::new();
        while let Ok(evt) = GlobalHotKeyEvent::receiver().try_recv() {
            if evt.state == HotKeyState::Pressed {
                hk_ids.push(evt.id);
            }
        }
        if let Some(hk) = &self.global_hk {
            let (t_id, s_id, n1_id, n2_id, m_id) =
                (hk.toggle_theme, hk.shuffle_both, hk.next_main, hk.next_vert, hk.toggle_mode);
            for id in hk_ids {
                if id == t_id {
                    win32::tray::emit_toggle_theme();
                } else if id == s_id {
                    self.shuffle_both(ctx);
                } else if id == n1_id {
                    self.step_monitor_wallpaper(ctx, 0, true);
                } else if id == n2_id {
                    self.step_monitor_wallpaper(ctx, 1, true);
                } else if id == m_id {
                    win32::tray::open_main_window_now();
                    self.toggle_window_mode(ctx);
                }
            }
        }
    }

    fn handle_local_keys(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.crop_editor.is_some() {
                self.crop_editor = None;
            } else if self.dupes_open {
                self.dupes_open = false;
            } else if self.settings_open {
                self.settings_open = false;
            }
        }
    }

    fn step_animations(&mut self, ctx: &egui::Context) {
        let dt = ctx.input(|i| i.unstable_dt).min(0.05);
        let factor = 1.0 - (-12.5_f32 * dt).exp();

        let target_theme = self.theme_settings.apps_theme.target_t();
        if (self.theme_t - target_theme).abs() > 0.002 {
            self.theme_t += (target_theme - self.theme_t) * factor;
            ctx.request_repaint();
        } else {
            self.theme_t = target_theme;
        }

        let target_tab = self.active_tab.index() as f32;
        if (self.tab_t - target_tab).abs() > 0.002 {
            self.tab_t += (target_tab - self.tab_t) * factor;
            ctx.request_repaint();
        } else {
            self.tab_t = target_tab;
        }
    }
}

impl eframe::App for LumeDeskApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested())
            && self.settings.minimize_to_tray
            && !self.quitting
            && self.tray.is_some()
        {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            self.window_visible = false;
            self.save_persisted();
        }

        self.poll_tray_and_hotkeys(ctx);
        self.poll_watcher(ctx);
        self.poll_index(ctx);
        self.poll_thumbs(ctx);
        self.poll_dupes();
        self.poll_crop_jobs(ctx);
        self.poll_lockscreen_jobs(ctx);
        self.poll_scheduler_and_slideshow(ctx);
        self.handle_local_keys(ctx);
        self.step_animations(ctx);

        // Keep desktop icons visibility badge roughly synced when visible
        if self.window_visible && self.settings_open {
            if let Some(vis) = win32::desktop_icons::are_desktop_icons_visible() {
                self.desktop_icons_visible = vis;
            }
        }

        // Keep tray menu and global hotkeys responsive when hidden
        if !self.window_visible {
            ctx.request_repaint_after(Duration::from_millis(80));
            return;
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }

        let p = self.palette();
        apply_egui_visuals(ctx, p);

        if let Some(toast) = &self.toast {
            let now = ctx.input(|i| i.time);
            if now - toast.created_at > 2.6 {
                self.toast = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(80));
            }
        }

        crate::ui::render_shell(self, ctx, p);

        if self.dragging_wp_id.is_some() && !ctx.input(|i| i.pointer.primary_down()) {
            self.dragging_wp_id = None;
        }
    }
}
