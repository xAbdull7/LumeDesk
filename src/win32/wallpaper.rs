use crate::models::{FitMode, Orientation};
use crate::win32::to_wide;
use std::time::Instant;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{
    DesktopWallpaper, IDesktopWallpaper, DESKTOP_WALLPAPER_POSITION, DWPOS_CENTER, DWPOS_FILL,
    DWPOS_FIT, DWPOS_SPAN,
};

#[derive(Debug, Clone)]
pub struct DetectedMonitor {
    pub device_id: String,
    pub width: u32,
    pub height: u32,
    pub left: i32,
    pub top: i32,
    pub is_primary: bool,
    pub orientation: Orientation,
    pub current_wallpaper: Option<String>,
}

fn ensure_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
}

unsafe fn pwstr_to_string(ptr: PWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    let s = ptr.to_string().unwrap_or_default();
    CoTaskMemFree(Some(ptr.0 as *const core::ffi::c_void));
    s
}

pub fn enumerate_monitors() -> Result<Vec<DetectedMonitor>, String> {
    ensure_com();
    unsafe {
        let dw: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)
            .map_err(|e| format!("IDesktopWallpaper unavailable: {e}"))?;
        let count = dw
            .GetMonitorDevicePathCount()
            .map_err(|e| format!("Monitor count failed: {e}"))?;

        let mut monitors = Vec::with_capacity(count as usize);
        for i in 0..count {
            let Ok(id_pw) = dw.GetMonitorDevicePathAt(i) else {
                continue;
            };
            let device_id = pwstr_to_string(id_pw);
            let id_wide = to_wide(&device_id);

            let Ok(rect) = dw.GetMonitorRECT(PCWSTR(id_wide.as_ptr())) else {
                continue;
            };
            let w = (rect.right - rect.left).unsigned_abs().max(1);
            let h = (rect.bottom - rect.top).unsigned_abs().max(1);
            let orientation = if w >= h {
                Orientation::Landscape
            } else {
                Orientation::Portrait
            };
            let is_primary = rect.left == 0 && rect.top == 0;

            let current_wallpaper = dw
                .GetWallpaper(PCWSTR(id_wide.as_ptr()))
                .ok()
                .map(|p| pwstr_to_string(p))
                .filter(|s| !s.is_empty());

            monitors.push(DetectedMonitor {
                device_id,
                width: w,
                height: h,
                left: rect.left,
                top: rect.top,
                is_primary,
                orientation,
                current_wallpaper,
            });
        }

        // Sort primary first, then left-to-right
        monitors.sort_by_key(|m| (!m.is_primary, m.left, m.top));
        Ok(monitors)
    }
}

pub fn set_monitor_wallpaper(device_id: &str, file_path: &str, fit: FitMode) -> Result<f32, String> {
    let start = Instant::now();
    ensure_com();
    unsafe {
        let dw: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)
            .map_err(|e| format!("IDesktopWallpaper unavailable: {e}"))?;
        let id_wide = to_wide(device_id);
        let path_wide = to_wide(file_path);

        let _ = dw.SetPosition(fit_to_pos(fit));
        dw.SetWallpaper(PCWSTR(id_wide.as_ptr()), PCWSTR(path_wide.as_ptr()))
            .map_err(|e| format!("SetWallpaper failed: {e}"))?;
    }
    Ok(start.elapsed().as_secs_f32() * 1000.0)
}

pub fn set_position(fit: FitMode) -> Result<(), String> {
    ensure_com();
    unsafe {
        let dw: IDesktopWallpaper = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL)
            .map_err(|e| format!("IDesktopWallpaper unavailable: {e}"))?;
        dw.SetPosition(fit_to_pos(fit))
            .map_err(|e| format!("SetPosition failed: {e}"))?;
    }
    Ok(())
}

fn fit_to_pos(fit: FitMode) -> DESKTOP_WALLPAPER_POSITION {
    match fit {
        FitMode::Fill => DWPOS_FILL,
        FitMode::Fit => DWPOS_FIT,
        FitMode::Span => DWPOS_SPAN,
        FitMode::Center => DWPOS_CENTER,
    }
}
