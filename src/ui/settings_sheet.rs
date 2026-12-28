use crate::app::LumeDeskApp;
use crate::fonts;
use crate::models::{FitMode, ScheduleMode, SettingsTab, SlideshowInterval, SlideshowPool, ThemeMode};
use crate::theme::Palette;
use crate::ui::widgets::{self, Icon};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2,
};

pub fn render(app: &mut LumeDeskApp, ctx: &egui::Context, screen: Rect, p: Palette) {
    // Backdrop scrim
    egui::Area::new(egui::Id::new("settings_scrim_real"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.left_top())
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let scrim = Color32::from_rgba_unmultiplied(0, 0, 0, if p.dark_t > 0.5 { 155 } else { 85 });
            ui.painter().rect_filled(rect, CornerRadius::same(0), scrim);
            if resp.clicked() {
                app.settings_open = false;
            }
        });

    let sheet_w = (screen.width() - 48.0).clamp(480.0, 580.0);

    egui::Area::new(egui::Id::new("settings_sheet_real"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(p.surface)
                .corner_radius(CornerRadius::same(18))
                .stroke(Stroke::new(1.0_f32, p.separator_strong))
                .inner_margin(Margin::same(22))
                .show(ui, |ui| {
                    let inner_w = sheet_w - 44.0;
                    ui.set_width(inner_w);

                    // Header row
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Settings").font(fonts::bold(18.0)).color(p.label));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::icon_button(ui, p, Icon::Close, "Close (Esc)", false).clicked() {
                                app.settings_open = false;
                            }
                        });
                    });

                    ui.add_space(12.0);

                    // Clean 4-tab switcher — zero cluttered scrolling!
                    let tab_idx = app.settings_tab.index();
                    let seg_w = (inner_w - 6.0) / 4.0;
                    if let Some(c) = widgets::segmented_control(
                        ui,
                        p,
                        &["General", "Library", "Appearance", "Shortcuts"],
                        tab_idx as f32,
                        tab_idx,
                        seg_w,
                        32.0,
                    ) {
                        app.settings_tab = SettingsTab::ALL[c];
                    }

                    ui.add_space(16.0);

                    let mut changed = false;
                    match app.settings_tab {
                        SettingsTab::General => {
                            changed |= render_general(app, ctx, ui, p, inner_w);
                        }
                        SettingsTab::Library => {
                            changed |= render_library(app, ctx, ui, p, inner_w);
                        }
                        SettingsTab::Appearance => {
                            changed |= render_appearance(app, ctx, ui, p, inner_w);
                        }
                        SettingsTab::Shortcuts => {
                            render_shortcuts(app, ui, p, inner_w);
                        }
                    }

                    if changed {
                        app.save_persisted();
                    }
                });
        });
}

fn render_general(
    app: &mut LumeDeskApp,
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    p: Palette,
    inner_w: f32,
) -> bool {
    let mut changed = false;
    section_title(ui, p, "DESKTOP & LOCK SCREEN");
    group_card(ui, p, inner_w, |ui, cw| {
        let mut dbl = app.settings.desktop_double_click_toggle;
        if toggle_row(
            ui,
            p,
            cw,
            "Double-click empty desktop hides icons",
            "Works on both displays · double-click again to restore",
            &mut dbl,
        ) {
            app.set_double_click_enabled(dbl);
        }
        card_divider(ui, p, cw);
        action_row(
            ui,
            p,
            cw,
            if app.desktop_icons_visible {
                "Desktop icons are visible"
            } else {
                "Desktop icons are hidden"
            },
            if app.desktop_icons_visible { "Hide Now" } else { "Show Now" },
            || {},
            |ui| {
                let lbl = if app.desktop_icons_visible { "Hide Now" } else { "Show Now" };
                if widgets::neutral_pill(ui, p, lbl, None).clicked() {
                    app.toggle_desktop_icons(ctx);
                }
            },
        );
        card_divider(ui, p, cw);
        changed |= toggle_row(
            ui,
            p,
            cw,
            "Sync Lock Screen with Display 1",
            "Uses your saved Frame crop via WinRT (no admin)",
            &mut app.settings.sync_lock_screen,
        );
        card_divider(ui, p, cw);
        action_row(
            ui,
            p,
            cw,
            "Apply Display 1 to Lock Screen",
            "Sync Now",
            || {},
            |ui| {
                if widgets::neutral_pill(ui, p, "Sync Now", None).clicked() {
                    app.sync_lock_screen_now(ctx);
                }
            },
        );
    });

    ui.add_space(16.0);
    section_title(ui, p, "SYSTEM");
    group_card(ui, p, inner_w, |ui, cw| {
        changed |= toggle_row(
            ui,
            p,
            cw,
            "Minimize to System Tray",
            "Closing keeps hotkeys, watcher & schedule active",
            &mut app.settings.minimize_to_tray,
        );
        card_divider(ui, p, cw);
        let mut startup = app.settings.start_with_windows;
        if toggle_row(
            ui,
            p,
            cw,
            "Start with Windows",
            "Launch silently in the tray on sign in",
            &mut startup,
        ) {
            app.set_start_with_windows(ctx, startup);
        }
    });

    changed
}

fn render_library(
    app: &mut LumeDeskApp,
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    p: Palette,
    inner_w: f32,
) -> bool {
    let mut changed = false;

    ui.horizontal(|ui| {
        section_title_inline(ui, p, "WALLPAPER FOLDERS");
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::neutral_pill(ui, p, "Add Folder", Some(Icon::Plus)).clicked() {
                app.add_wallpaper_folder(ctx);
            }
        });
    });
    ui.add_space(6.0);

    group_card(ui, p, inner_w, |ui, cw| {
        if app.settings.folders.is_empty() {
            ui.label(
                RichText::new("No folders added yet. Click \"Add Folder\" to index your wallpapers.")
                    .font(fonts::regular(12.0))
                    .color(p.label_3),
            );
        } else {
            let mut remove_idx = None;
            let len = app.settings.folders.len();
            for (i, folder) in app.settings.folders.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.set_width(cw);
                    ui.vertical(|ui| {
                        ui.set_max_width(cw - 44.0);
                        ui.add(
                            egui::Label::new(
                                RichText::new(folder).font(fonts::regular(12.0)).color(p.label),
                            )
                            .truncate(),
                        );
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::icon_button(ui, p, Icon::Close, "Remove folder", false).clicked() {
                            remove_idx = Some(i);
                        }
                    });
                });
                if i + 1 < len {
                    card_divider(ui, p, cw);
                }
            }
            if let Some(idx) = remove_idx {
                app.remove_wallpaper_folder(ctx, idx);
            }
        }
    });

    ui.add_space(14.0);
    section_title(ui, p, "SLIDESHOW");
    group_card(ui, p, inner_w, |ui, cw| {
        ui.horizontal(|ui| {
            ui.set_width(cw);
            ui.label(RichText::new("Auto-rotate both").font(fonts::regular(12.5)).color(p.label));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let idx = app.settings.slideshow_interval.index();
                if let Some(c) = widgets::segmented_control(
                    ui,
                    p,
                    &["Off", "15m", "30m", "1h", "Day"],
                    idx as f32,
                    idx,
                    48.0,
                    26.0,
                ) {
                    app.set_slideshow_interval(SlideshowInterval::ALL[c]);
                }
            });
        });

        if app.settings.slideshow_interval != SlideshowInterval::Off {
            card_divider(ui, p, cw);
            ui.horizontal(|ui| {
                ui.set_width(cw);
                ui.label(RichText::new("Source pool").font(fonts::regular(12.0)).color(p.label_2));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let p_idx = match app.settings.slideshow_pool {
                        SlideshowPool::All => 0,
                        SlideshowPool::Favorites => 1,
                        SlideshowPool::Collection => 2,
                    };
                    if let Some(c) = widgets::segmented_control(
                        ui,
                        p,
                        &["All", "Favorites", "Collection"],
                        p_idx as f32,
                        p_idx,
                        72.0,
                        26.0,
                    ) {
                        app.settings.slideshow_pool = match c {
                            0 => SlideshowPool::All,
                            1 => SlideshowPool::Favorites,
                            _ => SlideshowPool::Collection,
                        };
                        if app.settings.slideshow_pool == SlideshowPool::Collection
                            && app.settings.slideshow_collection.is_none()
                        {
                            app.settings.slideshow_collection =
                                app.collections.first().map(|c| c.name.clone());
                        }
                        changed = true;
                    }
                });
            });

            if app.settings.slideshow_pool == SlideshowPool::Collection && !app.collections.is_empty() {
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.set_width(cw);
                    ui.label(RichText::new("Collection").font(fonts::regular(12.0)).color(p.label_2));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let sel_txt = app
                            .settings
                            .slideshow_collection
                            .clone()
                            .unwrap_or_else(|| "Pick…".to_string());
                        egui::ComboBox::from_id_salt("slideshow_col_combo")
                            .selected_text(sel_txt)
                            .show_ui(ui, |ui| {
                                let names: Vec<String> =
                                    app.collections.iter().map(|c| c.name.clone()).collect();
                                for name in names {
                                    let sel =
                                        app.settings.slideshow_collection.as_deref() == Some(&name);
                                    if ui.selectable_label(sel, &name).clicked() {
                                        app.settings.slideshow_collection = Some(name);
                                        changed = true;
                                    }
                                }
                            });
                    });
                });
            }

            card_divider(ui, p, cw);
            ui.horizontal(|ui| {
                ui.set_width(cw);
                ui.label(
                    RichText::new(app.slideshow_status_label())
                        .font(fonts::regular(11.5))
                        .color(p.label_3),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if widgets::neutral_pill(ui, p, "Next Now", Some(Icon::Shuffle)).clicked() {
                        app.advance_slideshow(ctx);
                    }
                    let lbl = if app.settings.slideshow_paused { "Resume" } else { "Pause" };
                    if widgets::neutral_pill(ui, p, lbl, None).clicked() {
                        let paused = app.settings.slideshow_paused;
                        app.set_slideshow_paused(!paused);
                    }
                });
            });
        }
    });

    ui.add_space(14.0);
    section_title(ui, p, "INDEXING & DISPLAY");
    group_card(ui, p, inner_w, |ui, cw| {
        ui.horizontal(|ui| {
            ui.set_width(cw);
            ui.label(RichText::new("Wallpaper fit").font(fonts::regular(12.5)).color(p.label));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let current_fit = app.monitors.first().map(|m| m.fit_mode).unwrap_or(FitMode::Fill);
                let fit_idx = FitMode::ALL.iter().position(|&f| f == current_fit).unwrap_or(0);
                if let Some(c) = widgets::segmented_control(
                    ui,
                    p,
                    &["Fill", "Fit", "Span", "Center"],
                    fit_idx as f32,
                    fit_idx,
                    54.0,
                    26.0,
                ) {
                    app.set_fit_mode_all(ctx, FitMode::ALL[c]);
                }
            });
        });
        card_divider(ui, p, cw);
        changed |= toggle_row(
            ui,
            p,
            cw,
            "Scan subfolders",
            "Watch nested directories automatically",
            &mut app.settings.scan_subfolders,
        );
        card_divider(ui, p, cw);
        changed |= toggle_row(
            ui,
            p,
            cw,
            "Avoid recent repeats",
            "Keep shuffles fresh on every display",
            &mut app.settings.avoid_repeating_recent,
        );
        card_divider(ui, p, cw);
        changed |= toggle_row(
            ui,
            p,
            cw,
            "Show resolutions",
            "Display dimensions in Library tooltips",
            &mut app.settings.show_resolution,
        );
    });

    changed
}

fn render_appearance(
    app: &mut LumeDeskApp,
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    p: Palette,
    inner_w: f32,
) -> bool {
    let mut changed = false;

    section_title(ui, p, "THEME & SYNC");
    group_card(ui, p, inner_w, |ui, cw| {
        changed |= toggle_row(
            ui,
            p,
            cw,
            "Link Apps & System",
            "Switch Windows apps and taskbar together",
            &mut app.theme_settings.link_apps_and_system,
        );
        if !app.theme_settings.link_apps_and_system {
            card_divider(ui, p, cw);
            ui.horizontal(|ui| {
                ui.set_width(cw);
                ui.label(RichText::new("Apps").font(fonts::regular(12.5)).color(p.label_2));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let idx = if app.theme_settings.apps_theme == ThemeMode::Dark { 1 } else { 0 };
                    if let Some(c) = widgets::segmented_control(ui, p, &["Light", "Dark"], idx as f32, idx, 62.0, 26.0) {
                        app.set_apps_theme(ctx, if c == 1 { ThemeMode::Dark } else { ThemeMode::Light });
                    }
                });
            });
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.set_width(cw);
                ui.label(RichText::new("System / Taskbar").font(fonts::regular(12.5)).color(p.label_2));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let idx = if app.theme_settings.system_theme == ThemeMode::Dark { 1 } else { 0 };
                    if let Some(c) = widgets::segmented_control(ui, p, &["Light", "Dark"], idx as f32, idx, 62.0, 26.0) {
                        app.set_system_theme(ctx, if c == 1 { ThemeMode::Dark } else { ThemeMode::Light });
                    }
                });
            });
        }
        card_divider(ui, p, cw);
        changed |= toggle_row(
            ui,
            p,
            cw,
            "Pair wallpapers with theme",
            "Apply matching Light / Dark Look automatically",
            &mut app.theme_settings.sync_wallpapers_with_theme,
        );
    });

    ui.add_space(16.0);
    section_title(ui, p, "AUTO SCHEDULE");
    group_card(ui, p, inner_w, |ui, cw| {
        ui.horizontal(|ui| {
            ui.set_width(cw);
            ui.label(RichText::new("Mode").font(fonts::regular(12.5)).color(p.label));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let idx = match app.theme_settings.schedule_mode {
                    ScheduleMode::Manual => 0,
                    ScheduleMode::FixedTime => 1,
                    ScheduleMode::SunTimes => 2,
                };
                if let Some(c) = widgets::segmented_control(
                    ui,
                    p,
                    &["Manual", "Schedule", "Sun"],
                    idx as f32,
                    idx,
                    68.0,
                    28.0,
                ) {
                    app.theme_settings.schedule_mode = match c {
                        0 => ScheduleMode::Manual,
                        1 => ScheduleMode::FixedTime,
                        _ => ScheduleMode::SunTimes,
                    };
                    app.evaluate_schedule_now(ctx, true);
                    changed = true;
                }
            });
        });

        if app.theme_settings.schedule_mode == ScheduleMode::FixedTime {
            card_divider(ui, p, cw);
            ui.horizontal(|ui| {
                ui.set_width(cw);
                ui.label(RichText::new("Light hour").font(fonts::regular(12.5)).color(p.label_2));
                if ui
                    .add(
                        egui::DragValue::new(&mut app.theme_settings.light_start_hour)
                            .range(0..=23)
                            .suffix(":00"),
                    )
                    .changed()
                {
                    app.evaluate_schedule_now(ctx, true);
                    changed = true;
                }
                ui.add_space(18.0);
                ui.label(RichText::new("Dark hour").font(fonts::regular(12.5)).color(p.label_2));
                if ui
                    .add(
                        egui::DragValue::new(&mut app.theme_settings.dark_start_hour)
                            .range(0..=23)
                            .suffix(":00"),
                    )
                    .changed()
                {
                    app.evaluate_schedule_now(ctx, true);
                    changed = true;
                }
            });
        } else if app.theme_settings.schedule_mode == ScheduleMode::SunTimes {
            card_divider(ui, p, cw);
            ui.horizontal(|ui| {
                ui.set_width(cw);
                ui.label(RichText::new("City (offline)").font(fonts::regular(12.5)).color(p.label_2));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("sun_city_combo")
                        .width(164.0)
                        .selected_text(&app.theme_settings.sun_city)
                        .show_ui(ui, |ui| {
                            for city in crate::schedule::CITY_PRESETS {
                                let sel = app.theme_settings.sun_city == city.name;
                                if ui.selectable_label(sel, city.name).clicked() {
                                    app.theme_settings.sun_city = city.name.to_string();
                                    app.theme_settings.sun_lat = city.lat;
                                    app.theme_settings.sun_lon = city.lon;
                                    app.evaluate_schedule_now(ctx, true);
                                    changed = true;
                                }
                            }
                        });
                });
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.set_width(cw);
                ui.label(RichText::new("Latitude").font(fonts::regular(12.0)).color(p.label_3));
                if ui
                    .add(
                        egui::DragValue::new(&mut app.theme_settings.sun_lat)
                            .range(-66.0..=66.0)
                            .speed(0.1)
                            .fixed_decimals(2),
                    )
                    .changed()
                {
                    app.theme_settings.sun_city = "Custom".to_string();
                    app.evaluate_schedule_now(ctx, true);
                    changed = true;
                }
                ui.add_space(16.0);
                ui.label(RichText::new("Longitude").font(fonts::regular(12.0)).color(p.label_3));
                if ui
                    .add(
                        egui::DragValue::new(&mut app.theme_settings.sun_lon)
                            .range(-180.0..=180.0)
                            .speed(0.1)
                            .fixed_decimals(2),
                    )
                    .changed()
                {
                    app.theme_settings.sun_city = "Custom".to_string();
                    app.evaluate_schedule_now(ctx, true);
                    changed = true;
                }
            });
        }

        if let (Some(summary), Some(next_lbl)) = (&app.schedule_summary, &app.schedule_next_label) {
            ui.add_space(8.0);
            ui.label(
                RichText::new(format!("{summary}  ·  Next: {next_lbl}"))
                    .font(fonts::regular(11.5))
                    .color(p.label_3),
            );
        }
    });

    ui.add_space(16.0);
    section_title(ui, p, "ADVANCED");
    group_card(ui, p, inner_w, |ui, cw| {
        ui.horizontal(|ui| {
            ui.set_width(cw);
            ui.label(
                RichText::new(format!("Broadcast timeout · {} ms", app.theme_settings.abort_timeout_ms))
                    .font(fonts::regular(12.5))
                    .color(p.label_2),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui
                    .add(egui::Slider::new(&mut app.theme_settings.abort_timeout_ms, 50..=500).show_value(false))
                    .changed()
                {
                    changed = true;
                }
            });
        });
    });

    changed
}

fn render_shortcuts(app: &LumeDeskApp, ui: &mut egui::Ui, p: Palette, inner_w: f32) {
    section_title(ui, p, "GLOBAL HOTKEYS & GESTURES");
    group_card(ui, p, inner_w, |ui, cw| {
        let mut rows: Vec<(&str, &str)> = app
            .hotkeys
            .iter()
            .map(|h| (h.action, h.shortcut))
            .collect();
        rows.push(("Toggle Light / Dark", "Middle-click Tray"));
        rows.push(("Hide / Show desktop icons", "Double-click Desktop"));

        for (i, (action, key)) in rows.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.set_width(cw);
                ui.label(RichText::new(*action).font(fonts::regular(12.5)).color(p.label));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    Frame::new()
                        .fill(p.surface)
                        .corner_radius(CornerRadius::same(7))
                        .stroke(Stroke::new(1.0_f32, p.separator_strong))
                        .inner_margin(Margin::symmetric(9, 3))
                        .show(ui, |ui| {
                            ui.label(RichText::new(*key).font(fonts::semibold(11.0)).color(p.label));
                        });
                });
            });
            if i + 1 < rows.len() {
                card_divider(ui, p, cw);
            }
        }
    });
}

fn section_title(ui: &mut egui::Ui, p: Palette, text: &str) {
    ui.label(RichText::new(text).font(fonts::semibold(10.5)).color(p.label_3));
    ui.add_space(6.0);
}

fn section_title_inline(ui: &mut egui::Ui, p: Palette, text: &str) {
    ui.label(RichText::new(text).font(fonts::semibold(10.5)).color(p.label_3));
}

fn group_card<R>(
    ui: &mut egui::Ui,
    p: Palette,
    outer_w: f32,
    add: impl FnOnce(&mut egui::Ui, f32) -> R,
) -> R {
    let pad = 14.0_f32;
    let cw = (outer_w - pad * 2.0).max(200.0);
    Frame::new()
        .fill(p.surface_elevated)
        .corner_radius(CornerRadius::same(13))
        .stroke(Stroke::new(1.0_f32, p.separator))
        .inner_margin(Margin::same(pad as i8))
        .show(ui, |ui| {
            ui.set_width(cw);
            add(ui, cw)
        })
        .inner
}

fn card_divider(ui: &mut egui::Ui, p: Palette, width: f32) {
    ui.add_space(8.0);
    let (r, _) = ui.allocate_exact_size(Vec2::new(width, 1.0), Sense::hover());
    ui.painter()
        .line_segment([r.left_center(), r.right_center()], Stroke::new(1.0_f32, p.separator));
    ui.add_space(8.0);
}

fn action_row(
    ui: &mut egui::Ui,
    p: Palette,
    width: f32,
    label: &str,
    _btn_hint: &str,
    _unused: impl FnOnce(),
    right: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.label(RichText::new(label).font(fonts::regular(12.5)).color(p.label_2));
        ui.with_layout(Layout::right_to_left(Align::Center), right);
    });
}

fn toggle_row(
    ui: &mut egui::Ui,
    p: Palette,
    width: f32,
    title: &str,
    subtitle: &str,
    value: &mut bool,
) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.vertical(|ui| {
            ui.set_max_width(width - 54.0);
            ui.spacing_mut().item_spacing.y = 1.5;
            ui.label(RichText::new(title).font(fonts::regular(12.5)).color(p.label));
            ui.label(RichText::new(subtitle).font(fonts::regular(11.0)).color(p.label_3));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::toggle_switch(ui, p, value).changed() {
                changed = true;
            }
        });
    });
    changed
}
