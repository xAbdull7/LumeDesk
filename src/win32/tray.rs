use crate::models::ThemeMode;
use crate::win32::to_wide;
use eframe::egui;
use std::sync::atomic::{AtomicI32, AtomicIsize, AtomicU32, AtomicU64, Ordering};
use std::sync::{mpsc, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    Shell_NotifyIconGetRect, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD,
    NIM_DELETE, NIM_MODIFY, NIN_SELECT, NOTIFYICONDATAW, NOTIFYICONIDENTIFIER,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, BringWindowToTop, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu,
    DestroyWindow, DispatchMessageW, GetCursorPos, GetMessageW, LoadIconW, PostMessageW,
    RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, ShowWindow, TrackPopupMenu,
    TranslateMessage, CW_USEDEFAULT, HICON, MF_SEPARATOR, MF_STRING, MSG, SW_RESTORE, SW_SHOW,
    TPM_BOTTOMALIGN, TPM_LEFTALIGN, TPM_NONOTIFY, TPM_RETURNCMD, WM_COMMAND, WM_CONTEXTMENU,
    WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_MBUTTONDBLCLK, WM_MBUTTONDOWN, WM_MBUTTONUP,
    WM_MOUSEMOVE, WM_NULL, WM_RBUTTONUP, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TRANSPARENT, WS_OVERLAPPED,
};

const WM_USER_TRAYICON: u32 = 0x0400 + 42;
const WM_USER_SET_TOOLTIP: u32 = 0x0400 + 43;
const WM_USER_QUIT_TRAY: u32 = 0x0400 + 44;

const TRAY_UID: u32 = 1;
const IDM_OPEN: usize = 1001;
const IDM_THEME: usize = 1002;
const IDM_SHUFFLE: usize = 1003;
const IDM_NEXT1: usize = 1004;
const IDM_NEXT2: usize = 1005;
const IDM_ICONS: usize = 1006;
const IDM_QUIT: usize = 1007;

#[derive(Debug, Clone, Copy)]
pub enum TrayEvent {
    OpenWindow,
    ThemeToggled(ThemeMode, f32),
    ShuffleBoth,
    NextDisplay1,
    NextDisplay2,
    ToggleDesktopIcons,
    Quit,
}

static TRAY_TX: OnceLock<mpsc::Sender<TrayEvent>> = OnceLock::new();
static EGUI_CTX: OnceLock<egui::Context> = OnceLock::new();
static TRAY_HWND: AtomicIsize = AtomicIsize::new(0);
static MAIN_HWND: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED_MSG: AtomicU32 = AtomicU32::new(0);

static LAST_HOVER_X: AtomicI32 = AtomicI32::new(-10000);
static LAST_HOVER_Y: AtomicI32 = AtomicI32::new(-10000);
static LAST_HOVER_MS: AtomicU64 = AtomicU64::new(0);
static LAST_TOGGLE_MS: AtomicU64 = AtomicU64::new(0);

static TOOLTIP_TEXT: OnceLock<std::sync::Mutex<String>> = OnceLock::new();

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn tooltip_for(mode: ThemeMode) -> String {
    format!("LumeDesk ({}) — Middle-click to toggle theme", mode.label())
}

fn emit(evt: TrayEvent) {
    if let Some(tx) = TRAY_TX.get() {
        let _ = tx.send(evt);
    }
    if let Some(ctx) = EGUI_CTX.get() {
        ctx.request_repaint();
    }
}

pub fn set_main_hwnd(hwnd: isize) {
    MAIN_HWND.store(hwnd, Ordering::Relaxed);
}

/// Immediately shows and focuses the main LumeDesk window via Win32,
/// even if eframe's update() loop is idle while hidden!
pub fn open_main_window_now() {
    let raw = MAIN_HWND.load(Ordering::Relaxed);
    if raw != 0 {
        let hwnd = HWND(raw as *mut core::ffi::c_void);
        unsafe {
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = ShowWindow(hwnd, SW_RESTORE);
            let _ = BringWindowToTop(hwnd);
            let _ = SetForegroundWindow(hwnd);
        }
    }
    emit(TrayEvent::OpenWindow);
}

/// Immediately flips Windows Light/Dark on the calling thread (<1ms) + updates tooltip & titlebar,
/// never stalling on eframe's repaint loop when minimized/hidden to tray!
pub fn emit_toggle_theme() {
    let now = now_ms();
    let prev = LAST_TOGGLE_MS.load(Ordering::Relaxed);
    if now.saturating_sub(prev) < 400 {
        return;
    }
    LAST_TOGGLE_MS.store(now, Ordering::Relaxed);

    let (apps, _) = crate::win32::theme::read_system_theme();
    let next = apps.flipped();
    let ms = crate::win32::theme::apply_windows_theme(next, next, 250).unwrap_or(0.0);

    let main_raw = MAIN_HWND.load(Ordering::Relaxed);
    if main_raw != 0 {
        crate::win32::sync_titlebar_theme(main_raw, next == ThemeMode::Dark);
    }
    if let Some(m) = TOOLTIP_TEXT.get() {
        if let Ok(mut g) = m.lock() {
            *g = tooltip_for(next);
        }
    }
    let tray_raw = TRAY_HWND.load(Ordering::Relaxed);
    if tray_raw != 0 {
        let hwnd = HWND(tray_raw as *mut core::ffi::c_void);
        unsafe {
            let _ = PostMessageW(hwnd, WM_USER_SET_TOOLTIP, WPARAM(0), LPARAM(0));
        }
    }
    emit(TrayEvent::ThemeToggled(next, ms));
}

fn record_hover(x: i32, y: i32) {
    LAST_HOVER_X.store(x, Ordering::Relaxed);
    LAST_HOVER_Y.store(y, Ordering::Relaxed);
    LAST_HOVER_MS.store(now_ms(), Ordering::Relaxed);
}

pub fn is_recent_hover_near(x: i32, y: i32) -> bool {
    let t = LAST_HOVER_MS.load(Ordering::Relaxed);
    if t == 0 {
        return false;
    }
    let hx = LAST_HOVER_X.load(Ordering::Relaxed);
    let hy = LAST_HOVER_Y.load(Ordering::Relaxed);
    (x - hx).abs() <= 20 && (y - hy).abs() <= 20
}

pub fn is_point_in_shell_rect(x: i32, y: i32) -> bool {
    let raw = TRAY_HWND.load(Ordering::Relaxed);
    if raw == 0 {
        return false;
    }
    let hwnd = HWND(raw as *mut core::ffi::c_void);
    let nid = NOTIFYICONIDENTIFIER {
        cbSize: std::mem::size_of::<NOTIFYICONIDENTIFIER>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        ..Default::default()
    };
    if let Ok(r) = unsafe { Shell_NotifyIconGetRect(&nid) } {
        let pad = 4;
        return x >= r.left - pad
            && x <= r.right + pad
            && y >= r.top - pad
            && y <= r.bottom + pad;
    }
    false
}

pub struct TrayHandle {
    rx: mpsc::Receiver<TrayEvent>,
}

impl TrayHandle {
    pub fn start(ctx: egui::Context, mode: ThemeMode, main_hwnd: isize) -> Self {
        let (tx, rx) = mpsc::channel();
        let _ = TRAY_TX.set(tx);
        let _ = EGUI_CTX.set(ctx);
        set_main_hwnd(main_hwnd);
        let initial_tip = tooltip_for(mode);
        let _ = TOOLTIP_TEXT.set(std::sync::Mutex::new(initial_tip));

        std::thread::Builder::new()
            .name("lumedesk_tray_thread".into())
            .spawn(move || unsafe {
                let hinstance = GetModuleHandleW(None).unwrap_or_default();
                let cls_name = to_wide("LumeDeskTrayWnd");
                let taskbar_msg = RegisterWindowMessageW(PCWSTR(to_wide("TaskbarCreated").as_ptr()));
                TASKBAR_CREATED_MSG.store(taskbar_msg, Ordering::Relaxed);

                let wc = WNDCLASSW {
                    lpfnWndProc: Some(tray_wnd_proc),
                    hInstance: hinstance.into(),
                    lpszClassName: PCWSTR(cls_name.as_ptr()),
                    ..Default::default()
                };
                RegisterClassW(&wc);

                let hwnd = match CreateWindowExW(
                    WS_EX_NOACTIVATE | WS_EX_TRANSPARENT | WS_EX_LAYERED | WS_EX_TOOLWINDOW,
                    PCWSTR(cls_name.as_ptr()),
                    PCWSTR(cls_name.as_ptr()),
                    WS_OVERLAPPED,
                    CW_USEDEFAULT,
                    0,
                    CW_USEDEFAULT,
                    0,
                    None,
                    None,
                    hinstance,
                    None,
                ) {
                    Ok(h) => h,
                    Err(_) => return,
                };
                TRAY_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
                let _ = add_icon(hwnd);

                let mut msg = MSG::default();
                while GetMessageW(&mut msg, None, 0, 0).as_bool() {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }

                remove_icon(hwnd);
                let _ = DestroyWindow(hwnd);
                TRAY_HWND.store(0, Ordering::Relaxed);
            })
            .ok();

        Self { rx }
    }

    pub fn try_recv(&self) -> Option<TrayEvent> {
        self.rx.try_recv().ok()
    }

    pub fn set_tooltip_mode(&self, mode: ThemeMode) {
        if let Some(m) = TOOLTIP_TEXT.get() {
            if let Ok(mut g) = m.lock() {
                *g = tooltip_for(mode);
            }
        }
        let raw = TRAY_HWND.load(Ordering::Relaxed);
        if raw != 0 {
            let hwnd = HWND(raw as *mut core::ffi::c_void);
            unsafe {
                let _ = PostMessageW(hwnd, WM_USER_SET_TOOLTIP, WPARAM(0), LPARAM(0));
            }
        }
    }
}

impl Drop for TrayHandle {
    fn drop(&mut self) {
        let raw = TRAY_HWND.load(Ordering::Relaxed);
        if raw != 0 {
            let hwnd = HWND(raw as *mut core::ffi::c_void);
            unsafe {
                let _ = PostMessageW(hwnd, WM_USER_QUIT_TRAY, WPARAM(0), LPARAM(0));
            }
        }
    }
}

unsafe fn load_app_icon() -> HICON {
    let hinstance = GetModuleHandleW(None).unwrap_or_default();
    LoadIconW(hinstance, PCWSTR(1usize as *const u16)).unwrap_or_default()
}

fn fill_tip(buf: &mut [u16; 128]) {
    let text = TOOLTIP_TEXT
        .get()
        .and_then(|m| m.lock().ok().map(|s| s.clone()))
        .unwrap_or_else(|| "LumeDesk".to_string());
    let wide = to_wide(&text);
    let n = wide.len().min(127);
    buf[..n].copy_from_slice(&wide[..n]);
    buf[n] = 0;
}

unsafe fn add_icon(hwnd: HWND) -> bool {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_USER_TRAYICON,
        hIcon: load_app_icon(),
        ..Default::default()
    };
    fill_tip(&mut nid.szTip);
    Shell_NotifyIconW(NIM_ADD, &nid).as_bool()
}

unsafe fn update_tip(hwnd: HWND) {
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        uFlags: NIF_TIP,
        ..Default::default()
    };
    fill_tip(&mut nid.szTip);
    let _ = Shell_NotifyIconW(NIM_MODIFY, &nid);
}

unsafe fn remove_icon(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        ..Default::default()
    };
    let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
}

unsafe fn show_context_menu(hwnd: HWND) {
    let Ok(menu) = CreatePopupMenu() else {
        return;
    };
    let _ = AppendMenuW(menu, MF_STRING, IDM_OPEN, PCWSTR(to_wide("Open LumeDesk").as_ptr()));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
    let _ = AppendMenuW(menu, MF_STRING, IDM_THEME, PCWSTR(to_wide("Toggle Light / Dark").as_ptr()));
    let _ = AppendMenuW(menu, MF_STRING, IDM_SHUFFLE, PCWSTR(to_wide("Shuffle Both Displays").as_ptr()));
    let _ = AppendMenuW(menu, MF_STRING, IDM_NEXT1, PCWSTR(to_wide("Next on Display 1").as_ptr()));
    let _ = AppendMenuW(menu, MF_STRING, IDM_NEXT2, PCWSTR(to_wide("Next on Display 2").as_ptr()));
    let _ = AppendMenuW(menu, MF_STRING, IDM_ICONS, PCWSTR(to_wide("Toggle Desktop Icons").as_ptr()));
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
    let _ = AppendMenuW(menu, MF_STRING, IDM_QUIT, PCWSTR(to_wide("Quit").as_ptr()));

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let cmd = TrackPopupMenu(
        menu,
        TPM_RETURNCMD | TPM_NONOTIFY | TPM_BOTTOMALIGN | TPM_LEFTALIGN,
        pt.x,
        pt.y,
        0,
        hwnd,
        None,
    );
    let _ = PostMessageW(hwnd, WM_NULL, WPARAM(0), LPARAM(0));
    let _ = DestroyMenu(menu);

    match cmd.0 as usize {
        IDM_OPEN => open_main_window_now(),
        IDM_THEME => emit_toggle_theme(),
        IDM_SHUFFLE => emit(TrayEvent::ShuffleBoth),
        IDM_NEXT1 => emit(TrayEvent::NextDisplay1),
        IDM_NEXT2 => emit(TrayEvent::NextDisplay2),
        IDM_ICONS => emit(TrayEvent::ToggleDesktopIcons),
        IDM_QUIT => emit(TrayEvent::Quit),
        _ => {}
    }
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let tb_msg = TASKBAR_CREATED_MSG.load(Ordering::Relaxed);
    if tb_msg != 0 && msg == tb_msg {
        remove_icon(hwnd);
        let _ = add_icon(hwnd);
        return LRESULT(0);
    }

    match msg {
        WM_USER_TRAYICON => {
            let ev = (lparam.0 & 0xFFFF) as u32;
            match ev {
                WM_MOUSEMOVE => {
                    let mut pt = POINT::default();
                    if GetCursorPos(&mut pt).is_ok() {
                        record_hover(pt.x, pt.y);
                    }
                }
                WM_LBUTTONUP | WM_LBUTTONDBLCLK | NIN_SELECT => {
                    open_main_window_now();
                }
                WM_MBUTTONDOWN | WM_MBUTTONUP | WM_MBUTTONDBLCLK => {
                    emit_toggle_theme();
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => {
                    show_context_menu(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_USER_SET_TOOLTIP => {
            update_tip(hwnd);
            LRESULT(0)
        }
        WM_USER_QUIT_TRAY => {
            remove_icon(hwnd);
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_COMMAND => LRESULT(0),
        WM_DESTROY => {
            windows::Win32::UI::WindowsAndMessaging::PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

