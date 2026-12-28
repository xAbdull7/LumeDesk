#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NavTab {
    Desk,
    Library,
    Looks,
}

impl NavTab {
    pub const ALL: [NavTab; 3] = [NavTab::Desk, NavTab::Library, NavTab::Looks];

    pub fn index(self) -> usize {
        match self {
            NavTab::Desk => 0,
            NavTab::Library => 1,
            NavTab::Looks => 2,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowMode {
    Studio,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Orientation {
    Landscape,
    Portrait,
}

impl Orientation {
    pub fn short_ratio(self) -> &'static str {
        match self {
            Orientation::Landscape => "16:9",
            Orientation::Portrait => "9:16",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Light => "Light",
            ThemeMode::Dark => "Dark",
        }
    }

    pub fn flipped(self) -> Self {
        match self {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        }
    }

    pub fn target_t(self) -> f32 {
        match self {
            ThemeMode::Light => 0.0,
            ThemeMode::Dark => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FitMode {
    Fill,
    Fit,
    Span,
    Center,
}

impl FitMode {
    pub const ALL: [FitMode; 4] = [FitMode::Fill, FitMode::Fit, FitMode::Span, FitMode::Center];

    pub fn label(self) -> &'static str {
        match self {
            FitMode::Fill => "Fill",
            FitMode::Fit => "Fit",
            FitMode::Span => "Span",
            FitMode::Center => "Center",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColorFamily {
    All,
    Warm,
    Cool,
    Emerald,
    Purple,
    Mono,
}

impl ColorFamily {
    pub const FILTERS: [ColorFamily; 6] = [
        ColorFamily::All,
        ColorFamily::Warm,
        ColorFamily::Cool,
        ColorFamily::Emerald,
        ColorFamily::Purple,
        ColorFamily::Mono,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ColorFamily::All => "All",
            ColorFamily::Warm => "Warm",
            ColorFamily::Cool => "Cool",
            ColorFamily::Emerald => "Green",
            ColorFamily::Purple => "Purple",
            ColorFamily::Mono => "Mono",
        }
    }

    pub fn swatch(self) -> [u8; 3] {
        match self {
            ColorFamily::All => [142, 142, 147],
            ColorFamily::Warm => [249, 115, 22],
            ColorFamily::Cool => [59, 130, 246],
            ColorFamily::Emerald => [34, 197, 94],
            ColorFamily::Purple => [168, 85, 247],
            ColorFamily::Mono => [120, 120, 128],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Library,
    Appearance,
    Shortcuts,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 4] = [
        SettingsTab::General,
        SettingsTab::Library,
        SettingsTab::Appearance,
        SettingsTab::Shortcuts,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&t| t == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryOrientFilter {
    All,
    Landscape,
    Portrait,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryToneFilter {
    All,
    Favorites,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScheduleMode {
    Manual,
    FixedTime,
    SunTimes,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlideshowInterval {
    Off,
    Min15,
    Min30,
    Hour1,
    Daily,
}

impl SlideshowInterval {
    pub const ALL: [SlideshowInterval; 5] = [
        SlideshowInterval::Off,
        SlideshowInterval::Min15,
        SlideshowInterval::Min30,
        SlideshowInterval::Hour1,
        SlideshowInterval::Daily,
    ];

    pub fn secs(self) -> Option<u64> {
        match self {
            SlideshowInterval::Off => None,
            SlideshowInterval::Min15 => Some(15 * 60),
            SlideshowInterval::Min30 => Some(30 * 60),
            SlideshowInterval::Hour1 => Some(60 * 60),
            SlideshowInterval::Daily => Some(24 * 60 * 60),
        }
    }

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|&x| x == self).unwrap_or(0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlideshowPool {
    All,
    Favorites,
    Collection,
}

#[derive(Debug, Clone)]
pub struct MonitorState {
    pub id: usize,
    pub device_id: String,
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub left: i32,
    pub top: i32,
    pub orientation: Orientation,
    pub fit_mode: FitMode,
    pub wallpaper_id: Option<usize>,
}

impl MonitorState {
    pub fn resolution_label(&self) -> String {
        format!("{}×{}", self.width, self.height)
    }
}

#[derive(Debug, Clone)]
pub struct WallpaperItem {
    pub id: usize,
    pub title: String,
    pub file_name: String,
    /// Absolute disk path when backed by a real file; empty for sample preview art.
    pub file_path: String,
    pub width: u32,
    pub height: u32,
    pub orientation: Orientation,
    pub mood: ThemeMode,
    pub mood_detected: bool,
    pub color_family: ColorFamily,
    pub dhash: Option<u64>,
    pub file_size: u64,
    pub favorite: bool,
    pub is_sample: bool,
    pub palette: [u32; 4],
    pub sun_pos: [f32; 2],
    pub style_seed: u32,
}

impl WallpaperItem {
    pub fn resolution_label(&self) -> String {
        format!("{}×{}", self.width, self.height)
    }
}

#[derive(Debug, Clone)]
pub struct LookPreset {
    pub id: usize,
    pub name: String,
    pub caption: String,
    pub mode: ThemeMode,
    pub main_wp_id: usize,
    pub vertical_wp_id: usize,
    pub custom: bool,
}

#[derive(Debug, Clone)]
pub struct ThemeSettings {
    pub link_apps_and_system: bool,
    pub apps_theme: ThemeMode,
    pub system_theme: ThemeMode,
    pub sync_wallpapers_with_theme: bool,
    pub abort_timeout_ms: u32,
    pub schedule_mode: ScheduleMode,
    pub light_start_hour: u8,
    pub dark_start_hour: u8,
    pub sun_city: String,
    pub sun_lat: f64,
    pub sun_lon: f64,
    pub last_switch_ms: Option<f32>,
}

#[derive(Debug, Clone)]
pub struct AppSettings {
    pub wallpaper_folder: String,
    pub folders: Vec<String>,
    pub scan_subfolders: bool,
    pub start_with_windows: bool,
    pub minimize_to_tray: bool,
    pub desktop_double_click_toggle: bool,
    pub avoid_repeating_recent: bool,
    pub show_resolution: bool,
    pub sync_lock_screen: bool,
    pub slideshow_interval: SlideshowInterval,
    pub slideshow_pool: SlideshowPool,
    pub slideshow_collection: Option<String>,
    pub slideshow_paused: bool,
}

#[derive(Debug, Clone)]
pub struct HotkeyBinding {
    pub action: &'static str,
    pub shortcut: &'static str,
}

#[derive(Debug, Clone)]
pub struct ToastMessage {
    pub text: String,
    pub detail: String,
    pub created_at: f64,
}
