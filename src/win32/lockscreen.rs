use crate::crop::{self, CropState};
use eframe::egui;
use std::sync::mpsc::Sender;
use windows::core::{Interface, HSTRING};
use windows::Storage::{IStorageFile, StorageFile};
use windows::System::UserProfile::LockScreen;
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};

pub fn sync_lock_screen_async(
    src_path: String,
    mon_w: u32,
    mon_h: u32,
    crop: CropState,
    ctx: egui::Context,
    tx: Sender<Result<String, String>>,
) {
    std::thread::Builder::new()
        .name("lumedesk_lockscreen".into())
        .spawn(move || {
            let res = apply_lock_screen(&src_path, mon_w, mon_h, crop);
            let _ = tx.send(res);
            ctx.request_repaint();
        })
        .ok();
}

fn apply_lock_screen(
    src_path: &str,
    mon_w: u32,
    mon_h: u32,
    crop: CropState,
) -> Result<String, String> {
    if src_path.trim().is_empty() || !std::path::Path::new(src_path).is_file() {
        return Err("Wallpaper file not found".to_string());
    }

    let final_path = if !crop.is_default() {
        let (rendered, _) = crop::render_cropped_wallpaper(src_path, mon_w, mon_h, crop)?;
        rendered
    } else {
        src_path.to_string()
    };

    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }

    let hpath = HSTRING::from(final_path.as_str());
    let file = StorageFile::GetFileFromPathAsync(&hpath)
        .map_err(|e| format!("StorageFile open failed: {e}"))?
        .get()
        .map_err(|e| format!("StorageFile load failed: {e}"))?;

    let ifile: IStorageFile = file
        .cast()
        .map_err(|e| format!("IStorageFile cast failed: {e}"))?;

    LockScreen::SetImageFileAsync(&ifile)
        .map_err(|e| format!("LockScreen API failed: {e}"))?
        .get()
        .map_err(|e| format!("LockScreen set failed: {e}"))?;

    Ok(final_path)
}
