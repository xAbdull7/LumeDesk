use crate::models::ThemeMode;
use crate::win32::to_wide;
use std::time::Instant;
use windows::core::PCWSTR;
use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::System::Registry::{
    RegCloseKey, RegCreateKeyExW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY,
    HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_DWORD, REG_OPTION_NON_VOLATILE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    SendMessageTimeoutW, HWND_BROADCAST, SMTO_ABORTIFHUNG, WM_SETTINGCHANGE,
};

const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

pub fn read_system_theme() -> (ThemeMode, ThemeMode) {
    let apps = read_dword("AppsUseLightTheme").unwrap_or(0);
    let system = read_dword("SystemUsesLightTheme").unwrap_or(0);
    let to_mode = |v: u32| {
        if v == 0 {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        }
    };
    (to_mode(apps), to_mode(system))
}

fn read_dword(value_name: &str) -> Option<u32> {
    let subkey = to_wide(PERSONALIZE_KEY);
    let name = to_wide(value_name);
    let mut hkey = HKEY::default();
    unsafe {
        if RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(subkey.as_ptr()), 0, KEY_READ, &mut hkey).is_err()
        {
            return None;
        }
        let mut data = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let ok = RegQueryValueExW(
            hkey,
            PCWSTR(name.as_ptr()),
            None,
            None,
            Some(&mut data as *mut u32 as *mut u8),
            Some(&mut size),
        )
        .is_ok();
        let _ = RegCloseKey(hkey);
        if ok { Some(data) } else { None }
    }
}

/// Writes AppsUseLightTheme & SystemUsesLightTheme immediately (<1ms) and broadcasts
/// WM_SETTINGCHANGE("ImmersiveColorSet") asynchronously with SMTO_ABORTIFHUNG so
/// hung apps never stall the switcher or LumeDesk UI.
pub fn apply_windows_theme(
    apps_theme: ThemeMode,
    system_theme: ThemeMode,
    timeout_ms: u32,
) -> Result<f32, String> {
    let start = Instant::now();
    let subkey = to_wide(PERSONALIZE_KEY);
    let apps_name = to_wide("AppsUseLightTheme");
    let sys_name = to_wide("SystemUsesLightTheme");

    let apps_val: u32 = if apps_theme == ThemeMode::Light { 1 } else { 0 };
    let sys_val: u32 = if system_theme == ThemeMode::Light { 1 } else { 0 };

    unsafe {
        let mut hkey = HKEY::default();
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            0,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
        .ok()
        .map_err(|e| format!("Personalize registry open failed: {e}"))?;

        let write_apps = RegSetValueExW(
            hkey,
            PCWSTR(apps_name.as_ptr()),
            0,
            REG_DWORD,
            Some(&apps_val.to_le_bytes()),
        );
        let write_sys = RegSetValueExW(
            hkey,
            PCWSTR(sys_name.as_ptr()),
            0,
            REG_DWORD,
            Some(&sys_val.to_le_bytes()),
        );
        let _ = RegCloseKey(hkey);

        write_apps
            .ok()
            .map_err(|e| format!("AppsUseLightTheme write failed: {e}"))?;
        write_sys
            .ok()
            .map_err(|e| format!("SystemUsesLightTheme write failed: {e}"))?;
    }

    let elapsed_ms = start.elapsed().as_secs_f32() * 1000.0;

    // Non-blocking broadcast on a detached worker thread so UI stays instant.
    let timeout = timeout_ms.clamp(50, 1000);
    std::thread::spawn(move || {
        let param = to_wide("ImmersiveColorSet");
        let mut result = 0usize;
        unsafe {
            let _ = SendMessageTimeoutW(
                HWND_BROADCAST,
                WM_SETTINGCHANGE,
                WPARAM(0),
                LPARAM(param.as_ptr() as isize),
                SMTO_ABORTIFHUNG,
                timeout,
                Some(&mut result),
            );
        }
    });

    Ok(elapsed_ms)
}
