use crate::win32::to_wide;
use eframe::egui;
use std::sync::mpsc;
use std::thread::JoinHandle;
use windows::core::{HRESULT, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, ERROR_IO_PENDING, HANDLE, WAIT_OBJECT_0};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, ReadDirectoryChangesW, FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_OVERLAPPED,
    FILE_LIST_DIRECTORY, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE,
    FILE_NOTIFY_CHANGE_SIZE, FILE_NOTIFY_INFORMATION, FILE_SHARE_DELETE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Threading::{
    CreateEventW, ResetEvent, SetEvent, WaitForMultipleObjects, INFINITE,
};

fn is_watched_image(name: &str) -> bool {
    let Some(ext) = name.rsplit('.').next() else {
        return false;
    };
    if name.len() == ext.len() {
        return false;
    }
    matches!(
        ext.to_ascii_lowercase().as_str(),
        "jpg" | "jpeg" | "png" | "webp" | "bmp"
    )
}

pub struct FolderWatcher {
    pub folder: String,
    pub recursive: bool,
    stop_event_raw: isize,
    thread: Option<JoinHandle<()>>,
    rx: mpsc::Receiver<()>,
}

impl FolderWatcher {
    pub fn start(folder: String, recursive: bool, ctx: egui::Context) -> Option<Self> {
        if folder.trim().is_empty() || !std::path::Path::new(&folder).is_dir() {
            return None;
        }
        let stop_event = unsafe { CreateEventW(None, true, false, None) }.ok()?;
        let stop_raw = stop_event.0 as isize;
        let (tx, rx) = mpsc::channel();
        let watch_dir = folder.clone();

        let thread = std::thread::Builder::new()
            .name("lumedesk_dir_watcher".into())
            .spawn(move || unsafe {
                let stop_ev = HANDLE(stop_raw as *mut core::ffi::c_void);
                let wide_dir = to_wide(&watch_dir);
                let dir_handle = match CreateFileW(
                    PCWSTR(wide_dir.as_ptr()),
                    FILE_LIST_DIRECTORY.0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                    None,
                    OPEN_EXISTING,
                    FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OVERLAPPED,
                    None,
                ) {
                    Ok(h) => h,
                    Err(_) => return,
                };

                let Ok(read_ev) = CreateEventW(None, true, false, None) else {
                    let _ = CloseHandle(dir_handle);
                    return;
                };

                let mut buf = vec![0u8; 64 * 1024];
                let notify_filter = FILE_NOTIFY_CHANGE_FILE_NAME
                    | FILE_NOTIFY_CHANGE_SIZE
                    | FILE_NOTIFY_CHANGE_LAST_WRITE;

                loop {
                    let _ = ResetEvent(read_ev);
                    let mut overlapped = OVERLAPPED::default();
                    overlapped.hEvent = read_ev;
                    let issued = ReadDirectoryChangesW(
                        dir_handle,
                        buf.as_mut_ptr() as *mut core::ffi::c_void,
                        buf.len() as u32,
                        recursive,
                        notify_filter,
                        None,
                        Some(&mut overlapped),
                        None,
                    );
                    if let Err(e) = issued {
                        if e.code() != HRESULT::from_win32(ERROR_IO_PENDING.0) {
                            break;
                        }
                    }

                    let handles = [read_ev, stop_ev];
                    let wait = WaitForMultipleObjects(&handles, false, INFINITE);
                    if wait == WAIT_OBJECT_0 {
                        let mut transferred = 0u32;
                        if GetOverlappedResult(dir_handle, &overlapped, &mut transferred, false)
                            .is_err()
                        {
                            continue;
                        }
                        if buffer_has_image_change(&buf, transferred as usize) {
                            let _ = tx.send(());
                            ctx.request_repaint();
                        }
                    } else {
                        // Stop event signaled (or fatal wait error) -> cancel pending I/O cleanly
                        let _ = CancelIoEx(dir_handle, Some(&overlapped));
                        let mut ignored = 0u32;
                        let _ = GetOverlappedResult(dir_handle, &overlapped, &mut ignored, true);
                        break;
                    }
                }

                let _ = CloseHandle(read_ev);
                let _ = CloseHandle(dir_handle);
            })
            .ok()?;

        Some(Self {
            folder,
            recursive,
            stop_event_raw: stop_raw,
            thread: Some(thread),
            rx,
        })
    }

    pub fn poll_changed(&self) -> bool {
        let mut any = false;
        while self.rx.try_recv().is_ok() {
            any = true;
        }
        any
    }
}

fn buffer_has_image_change(buf: &[u8], bytes_returned: usize) -> bool {
    // 0 bytes returned indicates notification buffer overflow -> trigger safe refresh
    if bytes_returned == 0 {
        return true;
    }
    let limit = bytes_returned.min(buf.len());
    let mut offset = 0usize;
    let header_size = std::mem::size_of::<FILE_NOTIFY_INFORMATION>();
    while offset + header_size <= limit {
        let info = unsafe { &*(buf.as_ptr().add(offset) as *const FILE_NOTIFY_INFORMATION) };
        let name_bytes = info.FileNameLength as usize;
        let name_u16_len = name_bytes / 2;
        let name_ptr = std::ptr::addr_of!(info.FileName) as *const u16;
        let name_offset = (name_ptr as usize).saturating_sub(buf.as_ptr() as usize);
        if name_offset + name_bytes <= limit {
            let slice = unsafe { std::slice::from_raw_parts(name_ptr, name_u16_len) };
            let name = String::from_utf16_lossy(slice);
            if is_watched_image(&name) {
                return true;
            }
        }
        if info.NextEntryOffset == 0 {
            break;
        }
        offset = offset.saturating_add(info.NextEntryOffset as usize);
    }
    false
}

impl Drop for FolderWatcher {
    fn drop(&mut self) {
        let stop_ev = HANDLE(self.stop_event_raw as *mut core::ffi::c_void);
        unsafe {
            let _ = SetEvent(stop_ev);
        }
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        unsafe {
            let _ = CloseHandle(stop_ev);
        }
    }
}
