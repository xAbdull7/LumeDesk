use crate::win32::to_wide;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU64, Ordering};
use std::sync::{mpsc, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::core::{PCWSTR, VARIANT};
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Accessibility::{AccessibleObjectFromPoint, IAccessible, ROLE_SYSTEM_LIST};
use windows::Win32::UI::Input::KeyboardAndMouse::GetDoubleClickTime;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, EnumWindows, FindWindowExW, FindWindowW, GetAncestor,
    GetClassNameW, GetMessageW, GetParent, GetSystemMetrics, GetWindowThreadProcessId,
    IsWindowVisible, PostMessageW, SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx,
    WindowFromPoint, GA_ROOT, HHOOK, MSG, MSLLHOOKSTRUCT, SM_CXDOUBLECLK, SM_CYDOUBLECLK,
    WH_MOUSE_LL, WM_COMMAND, WM_LBUTTONDOWN, WM_MBUTTONDOWN,
};

/// Official Windows Explorer command ID for View -> Show desktop icons.
const CMD_TOGGLE_DESKTOP_ICONS: usize = 0x7402;

enum HookMsg {
    DoubleClickDesktop(i32, i32),
    MiddleClick(i32, i32),
}

static HOOK_ENABLED: AtomicBool = AtomicBool::new(true);
static LAST_CLICK_MS: AtomicU64 = AtomicU64::new(0);
static LAST_CLICK_X: AtomicI32 = AtomicI32::new(-10000);
static LAST_CLICK_Y: AtomicI32 = AtomicI32::new(-10000);
static CLICK_TX: OnceLock<mpsc::SyncSender<HookMsg>> = OnceLock::new();
static HOOK_STARTED: AtomicBool = AtomicBool::new(false);

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn set_enabled(enabled: bool) {
    HOOK_ENABLED.store(enabled, Ordering::Relaxed);
}

pub fn start_double_click_listener(enabled: bool) {
    set_enabled(enabled);
    if HOOK_STARTED.swap(true, Ordering::SeqCst) {
        return;
    }

    let (tx, rx) = mpsc::sync_channel::<HookMsg>(16);
    let _ = CLICK_TX.set(tx);

    // Worker thread verifies empty desktop AND tray middle-clicks (handles Win11 XAML + custom docks!).
    std::thread::Builder::new()
        .name("lumedesk_desktop_icon_worker".into())
        .spawn(move || {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            }
            while let Ok(evt) = rx.recv() {
                match evt {
                    HookMsg::DoubleClickDesktop(x, y) => {
                        if HOOK_ENABLED.load(Ordering::Relaxed) && is_empty_desktop_point(x, y) {
                            let _ = toggle_desktop_icons_now();
                        }
                    }
                    HookMsg::MiddleClick(x, y) => {
                        if is_lumedesk_tray_click(x, y) {
                            crate::win32::tray::emit_toggle_theme();
                        }
                    }
                }
            }
        })
        .ok();

    std::thread::Builder::new()
        .name("lumedesk_mouse_hook".into())
        .spawn(move || unsafe {
            let hook: HHOOK = match SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_proc), None, 0) {
                Ok(h) => h,
                Err(_) => return,
            };
            let mut msg = MSG::default();
            while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            let _ = UnhookWindowsHookEx(hook);
        })
        .ok();
}

unsafe extern "system" fn mouse_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        let msg = wparam.0 as u32;
        if msg == WM_MBUTTONDOWN {
            let info = *(lparam.0 as *const MSLLHOOKSTRUCT);
            if let Some(tx) = CLICK_TX.get() {
                let _ = tx.try_send(HookMsg::MiddleClick(info.pt.x, info.pt.y));
            }
        } else if msg == WM_LBUTTONDOWN && HOOK_ENABLED.load(Ordering::Relaxed) {
            let info = *(lparam.0 as *const MSLLHOOKSTRUCT);
            let x = info.pt.x;
            let y = info.pt.y;
            let t = now_ms();

            let prev_t = LAST_CLICK_MS.swap(t, Ordering::Relaxed);
            let prev_x = LAST_CLICK_X.swap(x, Ordering::Relaxed);
            let prev_y = LAST_CLICK_Y.swap(y, Ordering::Relaxed);

            let dbl_ms = GetDoubleClickTime() as u64;
            let dx_max = (GetSystemMetrics(SM_CXDOUBLECLK) / 2).max(6);
            let dy_max = (GetSystemMetrics(SM_CYDOUBLECLK) / 2).max(6);

            if t.saturating_sub(prev_t) <= dbl_ms
                && (x - prev_x).abs() <= dx_max
                && (y - prev_y).abs() <= dy_max
            {
                LAST_CLICK_MS.store(0, Ordering::Relaxed);
                if let Some(tx) = CLICK_TX.get() {
                    let _ = tx.try_send(HookMsg::DoubleClickDesktop(x, y));
                }
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

fn is_lumedesk_tray_click(x: i32, y: i32) -> bool {
    if crate::win32::tray::is_point_in_shell_rect(x, y) {
        return true;
    }
    unsafe {
        let pt = POINT { x, y };
        let hwnd = WindowFromPoint(pt);
        let pid = if hwnd.0.is_null() { 0 } else { window_pid(hwnd) };
        let cls = if hwnd.0.is_null() { String::new() } else { window_class_name(hwnd) };
        let root = if hwnd.0.is_null() { HWND::default() } else { GetAncestor(hwnd, GA_ROOT) };
        let root_cls = if root.0.is_null() { String::new() } else { window_class_name(root) };
        let is_shell_bar = ["Tray", "Overflow", "Island", "Task", "Smooth", "Dock"]
            .iter()
            .any(|k| cls.contains(k) || root_cls.contains(k));
        if !is_shell_bar || hwnd.0.is_null() || pid == std::process::id() || cls == "SysListView32" {
            return false;
        }

        // Persistent session anchor (Smooth only sends WM_MOUSEMOVE on click, not hover)
        if crate::win32::tray::is_recent_hover_near(x, y) {
            return true;
        }

        // Official MSAA fallback (Win11 native XAML tray & accessible shells)
        let mut acc: Option<IAccessible> = None;
        let mut child_var = VARIANT::default();
        if AccessibleObjectFromPoint(pt, &mut acc, &mut child_var).is_ok() {
            if let Some(acc) = acc {
                if let Ok(bstr) = acc.get_accName(&child_var) {
                    if bstr.to_string().to_ascii_lowercase().contains("lumedesk") {
                        return true;
                    }
                }
            }
        }
        false
    }
}

fn window_class_name(hwnd: HWND) -> String {
    let mut buf = [0u16; 128];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) };
    if len <= 0 {
        String::new()
    } else {
        String::from_utf16_lossy(&buf[..len as usize])
    }
}

fn window_pid(hwnd: HWND) -> u32 {
    let mut pid = 0u32;
    unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
    }
    pid
}

fn is_desktop_surface_window(hwnd: HWND, defview: HWND) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    let cls = window_class_name(hwnd);
    if matches!(cls.as_str(), "SysListView32" | "SHELLDLL_DefView" | "Progman") {
        // Confirm it belongs to Explorer's desktop shell process
        return window_pid(hwnd) == window_pid(defview);
    }
    if cls == "WorkerW" {
        return window_pid(hwnd) == window_pid(defview);
    }
    // Sometimes WindowFromPoint hits a transparent child under SHELLDLL_DefView
    let mut cur = hwnd;
    for _ in 0..3 {
        let p = unsafe { GetParent(cur) }.unwrap_or_default();
        if p.0.is_null() {
            break;
        }
        if p == defview {
            return true;
        }
        cur = p;
    }
    false
}

fn is_empty_desktop_point(x: i32, y: i32) -> bool {
    let Some(defview) = find_shelldll_defview() else {
        return false;
    };
    let icons_visible = are_desktop_icons_visible().unwrap_or(true);

    unsafe {
        let pt = POINT { x, y };
        let hwnd = WindowFromPoint(pt);
        if !is_desktop_surface_window(hwnd, defview) {
            return false;
        }

        // KEY FIX: When desktop icons are HIDDEN, SysListView32 is invisible so
        // WindowFromPoint hits SHELLDLL_DefView / WorkerW / Progman directly and
        // AccessibleObjectFromPoint won't return ROLE_SYSTEM_LIST!
        // Since no icons are visible to accidentally open, any desktop double-click restores them.
        if !icons_visible {
            return true;
        }

        // When icons ARE visible, verify we hit empty space (not a desktop icon).
        let cls = window_class_name(hwnd);
        if cls != "SysListView32" {
            return false;
        }

        let mut acc: Option<IAccessible> = None;
        let mut child_var = VARIANT::default();
        if AccessibleObjectFromPoint(pt, &mut acc, &mut child_var).is_err() {
            return false;
        }
        let Some(acc) = acc else {
            return false;
        };

        let child_i4 = i32::try_from(&child_var).unwrap_or(0);
        if child_i4 != 0 {
            return false;
        }

        if let Ok(role_var) = acc.get_accRole(&VARIANT::from(0i32)) {
            let role = i32::try_from(&role_var).unwrap_or(0);
            return role == ROLE_SYSTEM_LIST as i32;
        }
        false
    }
}

unsafe extern "system" fn find_workerw_defview(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let def_cls = to_wide("SHELLDLL_DefView");
    let found = FindWindowExW(hwnd, None, PCWSTR(def_cls.as_ptr()), None).unwrap_or_default();
    if !found.0.is_null() {
        let out = lparam.0 as *mut isize;
        *out = found.0 as isize;
        return BOOL(0);
    }
    BOOL(1)
}

pub fn find_shelldll_defview() -> Option<HWND> {
    unsafe {
        let progman_cls = to_wide("Progman");
        let def_cls = to_wide("SHELLDLL_DefView");

        if let Ok(progman) = FindWindowW(PCWSTR(progman_cls.as_ptr()), None) {
            if !progman.0.is_null() {
                if let Ok(def) = FindWindowExW(progman, None, PCWSTR(def_cls.as_ptr()), None) {
                    if !def.0.is_null() {
                        return Some(def);
                    }
                }
            }
        }

        let mut found_raw: isize = 0;
        let _ = EnumWindows(
            Some(find_workerw_defview),
            LPARAM(&mut found_raw as *mut isize as isize),
        );
        if found_raw != 0 {
            Some(HWND(found_raw as *mut core::ffi::c_void))
        } else {
            None
        }
    }
}

pub fn are_desktop_icons_visible() -> Option<bool> {
    let def = find_shelldll_defview()?;
    let lv_cls = to_wide("SysListView32");
    let lv = unsafe { FindWindowExW(def, None, PCWSTR(lv_cls.as_ptr()), None) }.ok()?;
    if lv.0.is_null() {
        return None;
    }
    Some(unsafe { IsWindowVisible(lv) }.as_bool())
}

pub fn toggle_desktop_icons_now() -> Result<bool, String> {
    let def = find_shelldll_defview()
        .ok_or_else(|| "Could not find Windows desktop shell view".to_string())?;
    let was_visible = are_desktop_icons_visible().unwrap_or(true);
    unsafe {
        PostMessageW(def, WM_COMMAND, WPARAM(CMD_TOGGLE_DESKTOP_ICONS), LPARAM(0))
            .map_err(|e| format!("Toggle desktop icons failed: {e}"))?;
    }
    Ok(!was_visible)
}
