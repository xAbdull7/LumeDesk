<div align="center">

<img src="assets/docs/hero-banner.png" alt="LumeDesk — Dual-monitor wallpaper framing and instant Light/Dark switcher for Windows in pure Rust" width="100%" />

<br />

**A fast, native Windows utility for dual-monitor setups — built in pure Rust.**  
Assign separate wallpapers to each display, frame every crop interactively, toggle Light ↔ Dark in under a millisecond, and keep your wallpaper folder synced live.

<br />

[![Release](https://img.shields.io/badge/release-v0.6.0-F97316?style=flat-square)](https://github.com/xAbdull7/LumeDesk/releases/latest)
[![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20x64-1C1C1E?style=flat-square)]()
[![Built with Rust](https://img.shields.io/badge/built%20with-Rust%20%2B%20egui-111318?style=flat-square)]()
[![License: MIT](https://img.shields.io/badge/license-MIT-34C759?style=flat-square)](LICENSE)

[**Download v0.6.0 (Windows x64)**](https://github.com/xAbdull7/LumeDesk/releases/latest) &nbsp;·&nbsp; [Features](#-features) &nbsp;·&nbsp; [Shortcuts](#-shortcuts--quick-actions) &nbsp;·&nbsp; [Build from Source](#-build-from-source)

</div>

---

## ✨ Features

<img src="assets/docs/features-strip.png" alt="LumeDesk key features: Per-Monitor Control, Frame Editor, Instant Theme Switch, and Live Folder Watch" width="100%" />

- **Per-Monitor Wallpapers (`IDesktopWallpaper` COM)** — Set independent wallpapers on landscape (`16:9`) and portrait (`9:16`) monitors without Windows stretching or duplicating them.
- **Interactive Frame Editor (Pan & Zoom)** — Hover any display in **Desk** and click **Frame** (or right-click a card in **Library** → *Frame for Display 1 / 2…*). Drag to reposition, scroll or slide to zoom (`1.0×`–`3.0×`), and snap with *Left / Center / Right* or *Top / Center / Bottom*. Previews match your real desktop 100% (WYSIWYG), and **original images are never modified**.
- **Instant Light ↔ Dark Switching (`< 1 ms`)** — Writes `AppsUseLightTheme` and `SystemUsesLightTheme` directly and broadcasts `WM_SETTINGCHANGE("ImmersiveColorSet")` asynchronously with `SMTO_ABORTIFHUNG` so slow or hung apps never freeze the switch.
- **Empty-Desktop Double-Click Icon Toggle** — Double-click any empty spot on your desktop to hide icons cleanly (`WM_COMMAND 0x7402`), and double-click again anywhere on the desktop to bring them back.
- **Fast Library & Live Folder Watcher** — Header-only dimension indexing (`~4 ms` for dozens of 8K wallpapers), viewport-culled lazy thumbnails (`IShellItemImageFactory` + disk cache), unified `1:1` square grid with quick `[1]` / `[2]` hover pills, and a native Win32 `ReadDirectoryChangesW` watcher that picks up newly downloaded or deleted wallpapers automatically.
- **Paired Looks & Quick Picks** — Save your favorite `(Display 1 + Display 2 + Light/Dark)` setups as one-click **Looks**, or click **Suggest Pair** to auto-generate one.
- **Native System Tray** — Lightweight Win32 tray icon with left-click to open, **middle-click (scroll wheel) to flip Light ↔ Dark** (with Windows 11 + custom taskbar compatibility), and right-click quick actions. Close (`×`) minimizes cleanly to the tray.
- **Offline Light ↔ Dark Scheduler** — Switch automatically on a fixed schedule (`Light` / `Dark` hours) or by real local **Sunrise / Sunset** calculated 100% offline via the NOAA solar equation (23 built-in cities + manual Lat/Lon, zero GPS or network).
- **Synchronized Slideshow** — Auto-rotate both displays (`15m / 30m / 1h / Day`) from All wallpapers or Favorites, matching your current Light/Dark mood with Pause/Resume and Next Now.
- **WinRT Lock Screen Sync** — Optionally sync your Windows Lock Screen with `Display 1` (including your exact saved **Frame** crop) via `LockScreen::SetImageFileAsync` with zero admin rights.
- **Multi-Folder Library & Live Watch** — Add and remove multiple wallpaper folders simultaneously; `ReadDirectoryChangesW` watches all of them in real time.
- **Collections & Color Palette Filter** — Organize wallpapers into custom sets (*Work*, *Gaming*, *Minimal*), filter instantly by dominant color family (*Warm*, *Cool*, *Green*, *Purple*, *Mono*), and drive your **Slideshow** from any collection.
- **Two-Pass Duplicate Finder** — Fast exact-hash + perceptual `dHash` detector (`<= 6` Hamming distance) that keeps the highest-resolution copy and moves extras safely to the Windows **Recycle Bin**.
- **Dual-Span Crop & 3+ Display Layout** — Span any wide wallpaper seamlessly across 2, 3, or more displays using their real physical positions and height offsets (`Span Both`).
- **Tabbed Settings** — Clean 4-tab Apple-style settings sheet (**General | Library | Appearance | Shortcuts**) with zero cramped scrolling.

---

## 🚀 Getting Started

<img src="assets/docs/workflow.png" alt="Three-step workflow: Pick your folder, Frame each screen, Switch instantly" width="100%" />

### Option 1 — Download Portable `.exe` (Recommended)

1. Go to [**Releases**](https://github.com/xAbdull7/LumeDesk/releases/latest) and download **`LumeDesk-windows-x64.exe`**.
2. Double-click to run — **no installer, no runtime, no admin rights required**.
3. Open **Library → Choose Folder** and point LumeDesk at your wallpapers folder.

> **Note:** On first launch Windows SmartScreen may show a warning because the binary is not code-signed yet. Click **More info → Run anyway** (or build it yourself from source below).

---

## ⌨️ Shortcuts & Quick Actions

| Action | Shortcut / Gesture |
| --- | --- |
| Toggle **Light ↔ Dark** | `Ctrl + Alt + D` or **middle-click** tray icon |
| Shuffle both displays | `Ctrl + Alt + W` |
| Next wallpaper on Display 1 / 2 | `Ctrl + Alt + 1` / `Ctrl + Alt + 2` |
| Switch **Studio ↔ Compact** mode | `Ctrl + Alt + M` |
| Hide / Show desktop icons | **Double-click** empty desktop space |
| Frame / crop a display | Hover monitor → **Frame** (or right-click in **Library**) |
| Quick-assign from Library | Hover card → click **`1`** or **`2`** |
| Open / Menu from tray | **Left-click** / **Right-click** tray icon |

---

## 🔒 Privacy & Local Storage

LumeDesk runs **100% offline** — no telemetry, no accounts, no network requests.

| Data | Location |
| --- | --- |
| Settings, favorites, looks & saved crops | `%APPDATA%\LumeDesk\config.json` |
| Cached thumbnails | `%LOCALAPPDATA%\LumeDesk\thumbs\` |
| Rendered cropped wallpapers (JPEG q93) | `%LOCALAPPDATA%\LumeDesk\rendered\` |

Original files in your wallpaper folder are **never altered or deleted**.

---

## 🛠️ Build from Source

Requires **Windows 10 / 11 (x64)** and [Rust stable](https://rustup.rs/) (`msvc` or `gnu` toolchain).

```powershell
git clone https://github.com/xAbdull7/LumeDesk.git
cd LumeDesk
cargo build --release
.\target\release\lumedesk.exe
```

> `build.rs` automatically embeds `assets/icon/lumedesk.ico` using `rc.exe` (MSVC) or `windres` (MinGW/GNU).

### Architecture Overview

```text
src/
├── main.rs               # Entry point & native window config
├── app.rs                # State, actions, hotkeys, watcher & scan orchestration
├── crop.rs               # Bijective cover-crop UV math, Dual-Span & JPEG renderer
├── dedup.rs              # Exact-hash + perceptual dHash duplicate finder & Recycle Bin
├── scanner.rs            # Header-only indexer & multi-threaded lazy thumbnail pool
├── schedule.rs           # Offline NOAA sunrise/sunset & fixed-hour scheduler
├── config.rs             # JSON config persistence (%APPDATA%\LumeDesk)
├── theme.rs              # Neutral Dark / Light palette & egui visuals
├── models.rs / fonts.rs  # Domain models & static Segoe UI loader
├── mock_data.rs          # Procedural fallback artwork & default looks
├── win32/
│   ├── wallpaper.rs      # IDesktopWallpaper COM enumeration & setter
│   ├── theme.rs          # Registry + async ImmersiveColorSet broadcast
│   ├── desktop_icons.rs  # WH_MOUSE_LL double-click & tray middle-click hook
│   ├── tray.rs           # Native Win32 system tray icon & context menu
│   ├── lockscreen.rs     # WinRT LockScreen::SetImageFileAsync sync
│   └── watcher.rs        # Overlapped ReadDirectoryChangesW live folder watcher
└── ui/
    ├── desk.rs           # Dual-monitor WYSIWYG stage + Quick Picks
    ├── library.rs        # Responsive 1:1 grid with [1]/[2] hover pills
    ├── looks.rs          # Paired Light/Dark presets + Suggest Pair
    ├── crop_modal.rs     # Interactive Pan & Zoom frame editor
    ├── dupes_modal.rs    # Duplicate review modal (safe Recycle Bin)
    └── settings_sheet.rs # Tabbed General/Library/Appearance/Shortcuts sheet
```

---

## 📄 License

Released under the [MIT License](LICENSE).
