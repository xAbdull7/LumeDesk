use crate::app::LumeDeskApp;
use crate::fonts;
use crate::models::{FitMode, ScheduleMode, SlideshowInterval, SlideshowPool, ThemeMode};
use crate::theme::Palette;
use crate::ui::widgets::{self, Icon};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2,
};

pub fn render(app: &mut LumeDeskApp, ctx: &egui::Context, screen: Rect, p: Palette) {
    egui::Area::new(egui::Id::new("settings_scrim_real"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.left_top())
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let scrim = Color32::from_rgba_unmultiplied(0, 0, 0, if p.dark_t > 0.5 { 145 } else { 70 });
            ui.painter().rect_filled(rect, CornerRadius::same(0), scrim);
            if resp.clicked() {
                app.settings_open = false;
            }
        });

    let sheet_w = (screen.width() - 48.0).min(530.0);
    let sheet_h = (screen.height() - 64.0).min(620.0);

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
                    ui.set_width(sheet_w - 44.0);
                    ui.set_max_height(sheet_h - 44.0);

                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Settings").font(fonts::bold(18.0)).color(p.label));
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::icon_button(ui, p, Icon::Close, "Close (Esc)", false).clicked() {
                                app.settings_open = false;
                            }
                        });
                    });

                    ui.add_space(10.0);
                    hairline(ui, p);
                    ui.add_space(10.0);

                    egui::ScrollArea::vertical()
                        .id_salt("settings_real_scroll")
                        .show(ui, |ui| {
                            section_heading(ui, p, "LIBRARY");
                            ui.horizontal(|ui| {
                                Frame::new()
                                    .fill(p.track)
                                    .corner_radius(CornerRadius::same(10))
                                    .inner_margin(Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.add(
                                            egui::TextEdit::singleline(&mut app.settings.wallpaper_folder)
                                                .hint_text("Pick a wallpaper folder…")
                                                .text_color(p.label)
                                                .frame(false)
                                                .desired_width((ui.available_width() - 108.0).max(120.0)),
                                        );
                                    });
                                if widgets::neutral_pill(ui, p, "Browse", Some(Icon::Folder)).clicked() {
                                    app.pick_wallpaper_folder(ctx);
                                }
                            });
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Wallpaper fit").font(fonts::regular(12.5)).color(p.label));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let current_fit = app.monitors.first().map(|m| m.fit_mode).unwrap_or(FitMode::Fill);
                                    let fit_idx = FitMode::ALL.iter().position(|&f| f == current_fit).unwrap_or(0);
                                    if let Some(clicked) = widgets::segmented_control(
                                        ui,
                                        p,
                                        &["Fill", "Fit", "Span", "Center"],
                                        fit_idx as f32,
                                        fit_idx,
                                        56.0,
                                        28.0,
                                    ) {
                                        app.set_fit_mode_all(ctx, FitMode::ALL[clicked]);
                                    }
                                });
                            });
                            ui.add_space(8.0);
                            let mut changed = false;
                            changed |= toggle_row(ui, p, "Scan subfolders", "Index nested folders automatically", &mut app.settings.scan_subfolders);
                            changed |= toggle_row(ui, p, "Avoid recent repeats", "Keep shuffles fresh on both displays", &mut app.settings.avoid_repeating_recent);
                            changed |= toggle_row(ui, p, "Show resolutions", "Display dimensions inside Library", &mut app.settings.show_resolution);

                            ui.add_space(10.0);
                            hairline(ui, p);
                            ui.add_space(10.0);

                            section_heading(ui, p, "SLIDESHOW");
                            ui.horizontal(|ui| {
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
                                        28.0,
                                    ) {
                                        app.set_slideshow_interval(SlideshowInterval::ALL[c]);
                                    }
                                });
                            });
                            if app.settings.slideshow_interval != SlideshowInterval::Off {
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Pool").font(fonts::regular(12.0)).color(p.label_2));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let p_idx = if app.settings.slideshow_pool == SlideshowPool::Favorites { 1 } else { 0 };
                                        if let Some(c) = widgets::segmented_control(ui, p, &["All", "Favorites"], p_idx as f32, p_idx, 72.0, 26.0) {
                                            app.settings.slideshow_pool = if c == 1 { SlideshowPool::Favorites } else { SlideshowPool::All };
                                            changed = true;
                                        }
                                    });
                                });
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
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
                                        let p_lbl = if app.settings.slideshow_paused { "Resume" } else { "Pause" };
                                        if widgets::neutral_pill(ui, p, p_lbl, None).clicked() {
                                            let paused = app.settings.slideshow_paused;
                                            app.set_slideshow_paused(!paused);
                                        }
                                    });
                                });
                            }

                            ui.add_space(10.0);
                            hairline(ui, p);
                            ui.add_space(10.0);

                            section_heading(ui, p, "DESKTOP & LOCK SCREEN");
                            changed |= toggle_row(
                                ui,
                                p,
                                "Sync Lock Screen with Display 1",
                                "Applies framed crop via WinRT (no admin needed)",
                                &mut app.settings.sync_lock_screen,
                            );
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Apply current Display 1").font(fonts::regular(12.0)).color(p.label_2));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if widgets::neutral_pill(ui, p, "Sync Lock Screen", None).clicked() {
                                        app.sync_lock_screen_now(ctx);
                                    }
                                });
                            });
                            ui.add_space(6.0);
                            let mut dbl = app.settings.desktop_double_click_toggle;
                            if toggle_row(
                                ui,
                                p,
                                "Double-click empty desktop hides icons",
                                "Double-click again to restore icons (works on both displays)",
                                &mut dbl,
                            ) {
                                app.set_double_click_enabled(dbl);
                            }
                            ui.horizontal(|ui| {
                                let status = if app.desktop_icons_visible {
                                    "Desktop icons are visible"
                                } else {
                                    "Desktop icons are hidden"
                                };
                                ui.label(RichText::new(status).font(fonts::regular(12.0)).color(p.label_2));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let lbl = if app.desktop_icons_visible { "Hide Now" } else { "Show Now" };
                                    if widgets::neutral_pill(ui, p, lbl, None).clicked() {
                                        app.toggle_desktop_icons(ctx);
                                    }
                                });
                            });

                            ui.add_space(10.0);
                            hairline(ui, p);
                            ui.add_space(10.0);

                            section_heading(ui, p, "APPEARANCE");
                            changed |= toggle_row(ui, p, "Link Apps & System", "Switch apps and taskbar together", &mut app.theme_settings.link_apps_and_system);
                            if !app.theme_settings.link_apps_and_system {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Apps").font(fonts::regular(12.5)).color(p.label_2));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let idx = if app.theme_settings.apps_theme == ThemeMode::Dark { 1 } else { 0 };
                                        if let Some(c) = widgets::segmented_control(ui, p, &["Light", "Dark"], idx as f32, idx, 60.0, 26.0) {
                                            app.set_apps_theme(ctx, if c == 1 { ThemeMode::Dark } else { ThemeMode::Light });
                                        }
                                    });
                                });
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("System / Taskbar").font(fonts::regular(12.5)).color(p.label_2));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        let idx = if app.theme_settings.system_theme == ThemeMode::Dark { 1 } else { 0 };
                                        if let Some(c) = widgets::segmented_control(ui, p, &["Light", "Dark"], idx as f32, idx, 60.0, 26.0) {
                                            app.set_system_theme(ctx, if c == 1 { ThemeMode::Dark } else { ThemeMode::Light });
                                        }
                                    });
                                });
                                ui.add_space(6.0);
                            }
                            changed |= toggle_row(ui, p, "Pair wallpapers with theme", "Apply matching Light/Dark Look automatically", &mut app.theme_settings.sync_wallpapers_with_theme);

                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Schedule").font(fonts::regular(12.5)).color(p.label));
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    let idx = match app.theme_settings.schedule_mode {
                                        ScheduleMode::Manual => 0,
                                        ScheduleMode::FixedTime => 1,
                                        ScheduleMode::SunTimes => 2,
                                    };
                                    if let Some(c) = widgets::segmented_control(ui, p, &["Manual", "Schedule", "Sun"], idx as f32, idx, 68.0, 28.0) {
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
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Light").font(fonts::regular(12.0)).color(p.label_2));
                                    if ui.add(egui::DragValue::new(&mut app.theme_settings.light_start_hour).range(0..=23).suffix(":00")).changed() {
                                        app.evaluate_schedule_now(ctx, true);
                                        changed = true;
                                    }
                                    ui.add_space(12.0);
                                    ui.label(RichText::new("Dark").font(fonts::regular(12.0)).color(p.label_2));
                                    if ui.add(egui::DragValue::new(&mut app.theme_settings.dark_start_hour).range(0..=23).suffix(":00")).changed() {
                                        app.evaluate_schedule_now(ctx, true);
                                        changed = true;
                                    }
                                });
                            } else if app.theme_settings.schedule_mode == ScheduleMode::SunTimes {
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("City (offline)").font(fonts::regular(12.0)).color(p.label_2));
                                    egui::ComboBox::from_id_salt("sun_city_combo")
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
                                ui.add_space(4.0);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Lat").font(fonts::regular(11.5)).color(p.label_3));
                                    if ui.add(egui::DragValue::new(&mut app.theme_settings.sun_lat).range(-66.0..=66.0).speed(0.1).fixed_decimals(2)).changed() {
                                        app.theme_settings.sun_city = "Custom".to_string();
                                        app.evaluate_schedule_now(ctx, true);
                                        changed = true;
                                    }
                                    ui.add_space(10.0);
                                    ui.label(RichText::new("Lon").font(fonts::regular(11.5)).color(p.label_3));
                                    if ui.add(egui::DragValue::new(&mut app.theme_settings.sun_lon).range(-180.0..=180.0).speed(0.1).fixed_decimals(2)).changed() {
                                        app.theme_settings.sun_city = "Custom".to_string();
                                        app.evaluate_schedule_now(ctx, true);
                                        changed = true;
                                    }
                                });
                            }
                            if let (Some(summary), Some(next_lbl)) = (&app.schedule_summary, &app.schedule_next_label) {
                                ui.add_space(4.0);
                                ui.label(
                                    RichText::new(format!("{summary}  ·  Next: {next_lbl}"))
                                        .font(fonts::regular(11.0))
                                        .color(p.label_3),
                                );
                            }
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(format!("Broadcast timeout ({} ms)", app.theme_settings.abort_timeout_ms))
                                        .font(fonts::regular(12.5))
                                        .color(p.label_2),
                                );
                                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                    if ui.add(egui::Slider::new(&mut app.theme_settings.abort_timeout_ms, 50..=500).show_value(false)).changed() {
                                        changed = true;
                                    }
                                });
                            });

                            ui.add_space(10.0);
                            hairline(ui, p);
                            ui.add_space(10.0);

                            section_heading(ui, p, "SYSTEM");
                            changed |= toggle_row(ui, p, "Minimize to System Tray", "Closing keeps hotkeys and desktop toggle running", &mut app.settings.minimize_to_tray);
                            let mut startup = app.settings.start_with_windows;
                            if toggle_row(ui, p, "Start with Windows", "Launch silently in the tray on sign in", &mut startup) {
                                app.set_start_with_windows(ctx, startup);
                            }

                            if changed {
                                app.save_persisted();
                            }

                            ui.add_space(10.0);
                            hairline(ui, p);
                            ui.add_space(10.0);

                            section_heading(ui, p, "GLOBAL HOTKEYS");
                            for hk in &app.hotkeys {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new(hk.action).font(fonts::regular(12.5)).color(p.label_2));
                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        Frame::new()
                                            .fill(p.track)
                                            .corner_radius(CornerRadius::same(6))
                                            .inner_margin(Margin::symmetric(8, 2))
                                            .show(ui, |ui| {
                                                ui.label(RichText::new(hk.shortcut).font(fonts::semibold(11.0)).color(p.label));
                                            });
                                    });
                                });
                                ui.add_space(3.0);
                            }
                        });
                });
        });
}

fn section_heading(ui: &mut egui::Ui, p: Palette, text: &str) {
    ui.label(RichText::new(text).font(fonts::semibold(10.5)).color(p.label_3));
    ui.add_space(6.0);
}

fn hairline(ui: &mut egui::Ui, p: Palette) {
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .line_segment([r.left_center(), r.right_center()], Stroke::new(1.0_f32, p.separator));
}

fn toggle_row(ui: &mut egui::Ui, p: Palette, title: &str, subtitle: &str, value: &mut bool) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(RichText::new(title).font(fonts::semibold(12.5)).color(p.label));
            ui.label(RichText::new(subtitle).font(fonts::regular(11.0)).color(p.label_3));
        });
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::toggle_switch(ui, p, value).changed() {
                changed = true;
            }
        });
    });
    ui.add_space(6.0);
    changed
}
