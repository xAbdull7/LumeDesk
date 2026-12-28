use crate::crop::CropState;
use crate::models::{FitMode, ScheduleMode, SlideshowInterval, SlideshowPool, ThemeMode};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CollectionDef {
    pub name: String,
    pub paths: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedLook {
    pub name: String,
    pub mode: ThemeModeSer,
    pub main_path: String,
    pub vertical_path: String,
    #[serde(default)]
    pub collection: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeModeSer {
    Light,
    Dark,
}

impl From<ThemeMode> for ThemeModeSer {
    fn from(m: ThemeMode) -> Self {
        match m {
            ThemeMode::Light => Self::Light,
            ThemeMode::Dark => Self::Dark,
        }
    }
}

impl From<ThemeModeSer> for ThemeMode {
    fn from(m: ThemeModeSer) -> Self {
        match m {
            ThemeModeSer::Light => Self::Light,
            ThemeModeSer::Dark => Self::Dark,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FitModeSer {
    Fill,
    Fit,
    Span,
    Center,
}

impl From<FitMode> for FitModeSer {
    fn from(f: FitMode) -> Self {
        match f {
            FitMode::Fill => Self::Fill,
            FitMode::Fit => Self::Fit,
            FitMode::Span => Self::Span,
            FitMode::Center => Self::Center,
        }
    }
}

impl From<FitModeSer> for FitMode {
    fn from(f: FitModeSer) -> Self {
        match f {
            FitModeSer::Fill => Self::Fill,
            FitModeSer::Fit => Self::Fit,
            FitModeSer::Span => Self::Span,
            FitModeSer::Center => Self::Center,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ScheduleModeSer {
    Manual,
    FixedTime,
    SunTimes,
}

impl From<ScheduleMode> for ScheduleModeSer {
    fn from(s: ScheduleMode) -> Self {
        match s {
            ScheduleMode::Manual => Self::Manual,
            ScheduleMode::FixedTime => Self::FixedTime,
            ScheduleMode::SunTimes => Self::SunTimes,
        }
    }
}

impl From<ScheduleModeSer> for ScheduleMode {
    fn from(s: ScheduleModeSer) -> Self {
        match s {
            ScheduleModeSer::Manual => Self::Manual,
            ScheduleModeSer::FixedTime => Self::FixedTime,
            ScheduleModeSer::SunTimes => Self::SunTimes,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlideshowIntervalSer {
    Off,
    Min15,
    Min30,
    Hour1,
    Daily,
}

impl From<SlideshowInterval> for SlideshowIntervalSer {
    fn from(s: SlideshowInterval) -> Self {
        match s {
            SlideshowInterval::Off => Self::Off,
            SlideshowInterval::Min15 => Self::Min15,
            SlideshowInterval::Min30 => Self::Min30,
            SlideshowInterval::Hour1 => Self::Hour1,
            SlideshowInterval::Daily => Self::Daily,
        }
    }
}

impl From<SlideshowIntervalSer> for SlideshowInterval {
    fn from(s: SlideshowIntervalSer) -> Self {
        match s {
            SlideshowIntervalSer::Off => Self::Off,
            SlideshowIntervalSer::Min15 => Self::Min15,
            SlideshowIntervalSer::Min30 => Self::Min30,
            SlideshowIntervalSer::Hour1 => Self::Hour1,
            SlideshowIntervalSer::Daily => Self::Daily,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlideshowPoolSer {
    All,
    Favorites,
    Collection,
}

impl From<SlideshowPool> for SlideshowPoolSer {
    fn from(p: SlideshowPool) -> Self {
        match p {
            SlideshowPool::All => Self::All,
            SlideshowPool::Favorites => Self::Favorites,
            SlideshowPool::Collection => Self::Collection,
        }
    }
}

impl From<SlideshowPoolSer> for SlideshowPool {
    fn from(p: SlideshowPoolSer) -> Self {
        match p {
            SlideshowPoolSer::All => Self::All,
            SlideshowPoolSer::Favorites => Self::Favorites,
            SlideshowPoolSer::Collection => Self::Collection,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedConfig {
    pub wallpaper_folder: String,
    pub folders: Vec<String>,
    pub scan_subfolders: bool,
    pub minimize_to_tray: bool,
    pub avoid_repeating_recent: bool,
    pub show_resolution: bool,
    pub desktop_double_click_toggle: bool,
    pub sync_lock_screen: bool,
    pub slideshow_interval: SlideshowIntervalSer,
    pub slideshow_pool: SlideshowPoolSer,
    pub slideshow_collection: Option<String>,
    pub slideshow_paused: bool,
    pub link_apps_and_system: bool,
    pub sync_wallpapers_with_theme: bool,
    pub abort_timeout_ms: u32,
    pub schedule_mode: ScheduleModeSer,
    pub light_start_hour: u8,
    pub dark_start_hour: u8,
    pub sun_city: String,
    pub sun_lat: f64,
    pub sun_lon: f64,
    pub fit_mode: FitModeSer,
    pub favorites: Vec<String>,
    pub collections: Vec<CollectionDef>,
    pub tone_overrides: HashMap<String, ThemeModeSer>,
    pub crops: HashMap<String, CropState>,
    pub custom_looks: Vec<SavedLook>,
}

impl Default for PersistedConfig {
    fn default() -> Self {
        Self {
            wallpaper_folder: String::new(),
            folders: Vec::new(),
            scan_subfolders: true,
            minimize_to_tray: true,
            avoid_repeating_recent: true,
            show_resolution: true,
            desktop_double_click_toggle: true,
            sync_lock_screen: false,
            slideshow_interval: SlideshowIntervalSer::Off,
            slideshow_pool: SlideshowPoolSer::All,
            slideshow_collection: None,
            slideshow_paused: false,
            link_apps_and_system: true,
            sync_wallpapers_with_theme: true,
            abort_timeout_ms: 150,
            schedule_mode: ScheduleModeSer::Manual,
            light_start_hour: 7,
            dark_start_hour: 19,
            sun_city: "Cairo".to_string(),
            sun_lat: 30.0444,
            sun_lon: 31.2357,
            fit_mode: FitModeSer::Fill,
            favorites: Vec::new(),
            collections: Vec::new(),
            tone_overrides: HashMap::new(),
            crops: HashMap::new(),
            custom_looks: Vec::new(),
        }
    }
}

pub fn config_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("LumeDesk").join("config.json")
}

pub fn thumbs_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join("LumeDesk").join("thumbs")
}

pub fn load_config() -> PersistedConfig {
    let path = config_path();
    let Ok(raw) = fs::read_to_string(path) else {
        return PersistedConfig::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

pub fn save_config(cfg: &PersistedConfig) {
    let path = config_path();
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(cfg) {
        let _ = fs::write(path, json);
    }
}
