use crate::app::LumeDeskApp;
use crate::fonts;
use crate::models::{
    ColorFamily, LibraryOrientFilter, LibraryToneFilter, Orientation, ThemeMode, WallpaperItem,
};
use crate::theme::Palette;
use crate::ui::widgets::{self, Icon};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, Vec2,
};

/// Computes center-crop UV rectangle so any aspect-ratio image fills a 1:1 square cleanly.
fn square_crop_uv(width: u32, height: u32) -> Rect {
    let w = width.max(1) as f32;
    let h = height.max(1) as f32;
    if w > h {
        let frac = h / w;
        let pad = (1.0 - frac) * 0.5;
        Rect::from_min_max(Pos2::new(pad, 0.0), Pos2::new(1.0 - pad, 1.0))
    } else if h > w {
        let frac = w / h;
        let pad = (1.0 - frac) * 0.5;
        Rect::from_min_max(Pos2::new(0.0, pad), Pos2::new(1.0, 1.0 - pad))
    } else {
        Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0))
    }
}

pub fn render(app: &mut LumeDeskApp, ctx: &egui::Context, ui: &mut egui::Ui, p: Palette) {
    // Lean full-width filter toolbar (zero clipping!)
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        Frame::new()
            .fill(p.track)
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut app.library_search)
                        .hint_text("Search")
                        .text_color(p.label)
                        .frame(false)
                        .desired_width(148.0),
                );
            });

        // Orientation segmented filter
        let o_idx = match app.library_orient {
            LibraryOrientFilter::All => 0,
            LibraryOrientFilter::Landscape => 1,
            LibraryOrientFilter::Portrait => 2,
        };
        if let Some(c) = widgets::segmented_control(
            ui,
            p,
            &["All", "16:9", "9:16"],
            o_idx as f32,
            o_idx,
            56.0,
            30.0,
        ) {
            app.library_orient = match c {
                0 => LibraryOrientFilter::All,
                1 => LibraryOrientFilter::Landscape,
                _ => LibraryOrientFilter::Portrait,
            };
        }

        // Tone / Favorites segmented filter
        let t_idx = match app.library_tone {
            LibraryToneFilter::All => 0,
            LibraryToneFilter::Light => 1,
            LibraryToneFilter::Dark => 2,
            LibraryToneFilter::Favorites => 3,
        };
        if let Some(c) = widgets::segmented_control(
            ui,
            p,
            &["Any", "Light", "Dark", "Fav"],
            t_idx as f32,
            t_idx,
            54.0,
            30.0,
        ) {
            app.library_tone = match c {
                0 => LibraryToneFilter::All,
                1 => LibraryToneFilter::Light,
                2 => LibraryToneFilter::Dark,
                _ => LibraryToneFilter::Favorites,
            };
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            if !app.has_real_folder() {
                if widgets::solid_pill(ui, p, "Add Folder", Some(Icon::Folder)).clicked() {
                    app.add_wallpaper_folder(ctx);
                }
            } else {
                if widgets::neutral_pill(ui, p, "Rescan", Some(Icon::Shuffle)).clicked() {
                    app.start_folder_scan(ctx);
                }
                if widgets::neutral_pill(ui, p, "Dupes", None).clicked() {
                    app.start_duplicate_scan(ctx);
                }
                if widgets::neutral_pill(ui, p, "+ Folder", Some(Icon::Folder)).clicked() {
                    app.add_wallpaper_folder(ctx);
                }
            }
        });
    });

    ui.add_space(8.0);

    // Row 2: Color palette dot filter + Collections chips
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;

        // Color dot filter pills
        for cf in ColorFamily::FILTERS {
            let active = app.library_color == cf;
            if cf == ColorFamily::All {
                let lbl_col = if active { p.on_solid } else { p.label_2 };
                let bg = if active { p.solid_bg } else { p.track };
                let (r, resp) = ui.allocate_exact_size(Vec2::new(34.0, 24.0), Sense::click());
                ui.painter().rect_filled(r, CornerRadius::same(12), bg);
                ui.painter().text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    "All",
                    fonts::semibold(10.5),
                    lbl_col,
                );
                if resp
                    .on_hover_text("All colors")
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    app.library_color = ColorFamily::All;
                }
            } else {
                let sw = cf.swatch();
                let dot_col = Color32::from_rgb(sw[0], sw[1], sw[2]);
                let (r, resp) = ui.allocate_exact_size(Vec2::splat(24.0), Sense::click());
                if active {
                    ui.painter().circle_stroke(
                        r.center(),
                        10.5,
                        Stroke::new(1.8_f32, p.ring),
                    );
                }
                ui.painter().circle_filled(r.center(), if active { 7.0 } else { 6.5 }, dot_col);
                if resp
                    .on_hover_text(cf.label())
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    app.library_color = if active { ColorFamily::All } else { cf };
                }
            }
        }

        ui.add_space(10.0);
        let sep_r = ui.allocate_exact_size(Vec2::new(1.0, 16.0), Sense::hover()).0;
        ui.painter()
            .line_segment([sep_r.center_top(), sep_r.center_bottom()], Stroke::new(1.0_f32, p.separator_strong));
        ui.add_space(6.0);

        // Collections chips
        let all_col_active = app.library_collection.is_none();
        let (ac_r, ac_resp) = ui.allocate_exact_size(Vec2::new(72.0, 24.0), Sense::click());
        ui.painter().rect_filled(
            ac_r,
            CornerRadius::same(12),
            if all_col_active { p.solid_bg } else { p.track },
        );
        ui.painter().text(
            ac_r.center(),
            egui::Align2::CENTER_CENTER,
            "All Sets",
            fonts::semibold(10.5),
            if all_col_active { p.on_solid } else { p.label_2 },
        );
        if ac_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            app.library_collection = None;
        }

        let col_names: Vec<String> = app.collections.iter().map(|c| c.name.clone()).collect();
        let mut del_col = None;
        for name in col_names {
            let active = app.library_collection.as_deref() == Some(name.as_str());
            let w_est = (name.len() as f32 * 6.8 + 22.0).clamp(48.0, 128.0);
            let (cr, cresp) = ui.allocate_exact_size(Vec2::new(w_est, 24.0), Sense::click());
            ui.painter().rect_filled(
                cr,
                CornerRadius::same(12),
                if active { p.solid_bg } else { p.track },
            );
            ui.painter().text(
                cr.center(),
                egui::Align2::CENTER_CENTER,
                &name,
                fonts::semibold(10.5),
                if active { p.on_solid } else { p.label_2 },
            );
            let cresp = cresp.on_hover_cursor(egui::CursorIcon::PointingHand);
            if cresp.clicked() {
                app.library_collection = if active { None } else { Some(name.clone()) };
            }
            cresp.context_menu(|ui| {
                if ui.button(format!("Delete \"{name}\"")).clicked() {
                    del_col = Some(name.clone());
                    ui.close_menu();
                }
            });
        }
        if let Some(name) = del_col {
            app.delete_collection(ctx, &name);
        }

        // Inline "+ Collection" quick creator
        Frame::new()
            .fill(p.track)
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(8, 3))
            .show(ui, |ui| {
                let te = ui.add(
                    egui::TextEdit::singleline(&mut app.new_collection_name)
                        .hint_text("+ Set…")
                        .text_color(p.label)
                        .frame(false)
                        .desired_width(64.0),
                );
                if te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    let name = app.new_collection_name.clone();
                    app.create_collection(ctx, name);
                }
            });
    });

    ui.add_space(12.0);

    // Drag drop-zone targets shown while actively dragging a wallpaper
    let pointer_pos = ctx.input(|i| i.pointer.latest_pos());
    let pointer_released = ctx.input(|i| i.pointer.primary_released());
    if app.dragging_wp_id.is_some() {
        let w = ui.available_width().max(400.0);
        let half = ((w - 12.0) * 0.5).max(160.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            for (mon_id, label) in [
                (0usize, "Drop on Display 1 (Main)"),
                (1usize, "Drop on Display 2 (Vertical)"),
            ] {
                let (r, _) = ui.allocate_exact_size(Vec2::new(half, 38.0), Sense::hover());
                let hovered = pointer_pos.is_some_and(|pos| r.contains(pos));
                ui.painter().rect_filled(
                    r,
                    CornerRadius::same(10),
                    if hovered { p.surface_elevated } else { p.track },
                );
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(10),
                    Stroke::new(
                        if hovered { 1.5_f32 } else { 1.0_f32 },
                        if hovered { p.ring } else { p.separator_strong },
                    ),
                    StrokeKind::Inside,
                );
                ui.painter().text(
                    r.center(),
                    egui::Align2::CENTER_CENTER,
                    label,
                    fonts::semibold(12.0),
                    p.label,
                );
                if hovered && pointer_released {
                    if let Some(wp_id) = app.dragging_wp_id.take() {
                        app.assign_wallpaper(ctx, mon_id, wp_id);
                    }
                }
            }
        });
        ui.add_space(12.0);
    }

    // Filter full library cleanly
    let search = app.library_search.trim().to_lowercase();
    let active_col = app.library_collection.clone();
    let col_paths: Option<std::collections::HashSet<String>> = active_col.as_ref().and_then(|name| {
        app.collections
            .iter()
            .find(|c| &c.name == name)
            .map(|c| c.paths.iter().cloned().collect())
    });

    let filtered: Vec<WallpaperItem> = app
        .wallpapers
        .iter()
        .filter(|wp| match app.library_orient {
            LibraryOrientFilter::All => true,
            LibraryOrientFilter::Landscape => wp.orientation == Orientation::Landscape,
            LibraryOrientFilter::Portrait => wp.orientation == Orientation::Portrait,
        })
        .filter(|wp| match app.library_tone {
            LibraryToneFilter::All => true,
            LibraryToneFilter::Favorites => wp.favorite,
            LibraryToneFilter::Light => wp.mood_detected && wp.mood == ThemeMode::Light,
            LibraryToneFilter::Dark => wp.mood_detected && wp.mood == ThemeMode::Dark,
        })
        .filter(|wp| match app.library_color {
            ColorFamily::All => true,
            cf => wp.mood_detected && wp.color_family == cf,
        })
        .filter(|wp| match &col_paths {
            None => true,
            Some(set) => set.contains(&wp.file_path),
        })
        .filter(|wp| {
            search.is_empty()
                || wp.title.to_lowercase().contains(&search)
                || wp.file_name.to_lowercase().contains(&search)
        })
        .cloned()
        .collect();

    // Subtle status line
    ui.horizontal(|ui| {
        let count_text = if app.indexing {
            format!("Indexing… {} found", filtered.len())
        } else {
            format!("{} wallpapers", filtered.len())
        };
        ui.label(RichText::new(count_text).font(fonts::regular(11.5)).color(p.label_3));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(
                RichText::new("Click to apply · Right-click for options")
                    .font(fonts::regular(11.0))
                    .color(p.label_3),
            );
        });
    });

    ui.add_space(8.0);

    if filtered.is_empty() {
        Frame::new()
            .fill(p.surface)
            .corner_radius(CornerRadius::same(16))
            .stroke(Stroke::new(1.0_f32, p.separator))
            .inner_margin(Margin::symmetric(24, 42))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new("No wallpapers match these filters")
                            .font(fonts::semibold(13.5))
                            .color(p.label),
                    );
                });
            });
        return;
    }

    // Apple Photos-style unified 1:1 full-width responsive square grid!
    let avail_w = ui.available_width().max(480.0);
    let gap = 12.0_f32;
    let target_cell = 166.0_f32;
    let cols = ((avail_w + gap) / (target_cell + gap)).floor().clamp(3.0, 8.0) as usize;
    let card = ((avail_w - gap * (cols - 1) as f32) / cols as f32).max(110.0);
    let row_stride = card + gap;
    let total_rows = (filtered.len() + cols - 1) / cols;

    // Reserve exact scroll bounds so row culling & lazy thumbnail loading stay 60fps at 5,000+ images!
    let visible_clip = ui.clip_rect();
    let grid_top = ui.cursor().top();
    let total_height = (total_rows as f32 * row_stride - gap).max(card);
    let (grid_rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, total_height), Sense::hover());

    // Compute visible row range + 1-row prefetch above & below
    let vis_top = (visible_clip.top() - grid_top).max(0.0);
    let vis_bot = (visible_clip.bottom() - grid_top).max(0.0);
    let first_row = ((vis_top / row_stride).floor() as usize).saturating_sub(1);
    let last_row = ((vis_bot / row_stride).ceil() as usize + 1).min(total_rows.saturating_sub(1));

    let active_ids: [Option<usize>; 2] = [
        app.monitors.get(0).and_then(|m| m.wallpaper_id),
        app.monitors.get(1).and_then(|m| m.wallpaper_id),
    ];

    for row in first_row..=last_row {
        let start = row * cols;
        let end = (start + cols).min(filtered.len());
        let y = grid_rect.top() + row as f32 * row_stride;

        for (col_i, wp) in filtered[start..end].iter().enumerate() {
            let x = grid_rect.left() + col_i as f32 * (card + gap);
            let rect = Rect::from_min_size(Pos2::new(x, y), Vec2::splat(card));

            // Request thumbnail lazily ONLY for visible rows!
            app.ensure_thumbnail(wp.id);

            let target_mon = match wp.orientation {
                Orientation::Landscape => 0,
                Orientation::Portrait => if app.monitors.len() > 1 { 1 } else { 0 },
            };
            let is_active = active_ids[0] == Some(wp.id) || active_ids[1] == Some(wp.id);

            let resp = ui.interact(rect, ui.id().with(("sq_wp", wp.id)), Sense::click_and_drag());

            // Card base / placeholder while lazy thumbnail decodes
            ui.painter()
                .rect_filled(rect, CornerRadius::same(12), p.track);

            if let Some(tex) = app.textures.get(&wp.id) {
                let uv = square_crop_uv(wp.width, wp.height);
                egui::Image::new(tex)
                    .uv(uv)
                    .corner_radius(CornerRadius::same(12))
                    .paint_at(ui, rect);
            } else {
                // Quiet minimal loading indicator
                ui.painter().text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    wp.orientation.short_ratio(),
                    fonts::regular(11.0),
                    p.label_3,
                );
            }

            // Top-left: active check badge OR crisp tiny 16:9 / 9:16 pill
            if is_active {
                let chk = Rect::from_min_size(rect.left_top() + Vec2::splat(8.0), Vec2::splat(22.0));
                ui.painter().circle_filled(chk.center(), 11.0, p.solid_bg);
                widgets::draw_icon(ui.painter(), chk.center(), 10.5, p.on_solid, p.solid_bg, Icon::Check);
            } else {
                let badge = Rect::from_min_size(rect.left_top() + Vec2::splat(8.0), Vec2::new(36.0, 20.0));
                ui.painter().rect_filled(
                    badge,
                    CornerRadius::same(10),
                    Color32::from_rgba_unmultiplied(0, 0, 0, 145),
                );
                ui.painter().text(
                    badge.center(),
                    egui::Align2::CENTER_CENTER,
                    wp.orientation.short_ratio(),
                    fonts::semibold(10.0),
                    Color32::WHITE,
                );
            }

            // Top-right: accessible favorite heart button
            let fav_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 30.0, rect.top() + 8.0),
                Vec2::splat(22.0),
            );
            let fav_resp = ui.interact(fav_rect, ui.id().with(("sq_fav", wp.id)), Sense::click());
            let fav_visible = wp.favorite || resp.hovered() || fav_resp.hovered();
            if fav_visible {
                let fbg = Color32::from_rgba_unmultiplied(0, 0, 0, if wp.favorite { 175 } else { 115 });
                ui.painter().circle_filled(fav_rect.center(), 11.0, fbg);
                widgets::draw_icon(
                    ui.painter(),
                    fav_rect.center(),
                    10.0,
                    Color32::WHITE,
                    fbg,
                    Icon::Heart(wp.favorite),
                );
            }

            // Quick-assign [1] / [2] pills bottom-right on hover (1 click sends any photo to any monitor!)
            let b2_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 28.0, rect.bottom() - 28.0),
                Vec2::splat(21.0),
            );
            let b1_rect = Rect::from_min_size(
                Pos2::new(rect.right() - 52.0, rect.bottom() - 28.0),
                Vec2::splat(21.0),
            );
            let b1_resp = ui.interact(b1_rect, ui.id().with(("sq_b1", wp.id)), Sense::click());
            let b2_resp = ui.interact(b2_rect, ui.id().with(("sq_b2", wp.id)), Sense::click());
            let show_quick = resp.hovered() || b1_resp.hovered() || b2_resp.hovered();
            if show_quick {
                let qbg = Color32::from_rgba_unmultiplied(0, 0, 0, 165);
                ui.painter().circle_filled(b1_rect.center(), 10.5, qbg);
                ui.painter().text(b1_rect.center(), egui::Align2::CENTER_CENTER, "1", fonts::semibold(10.0), Color32::WHITE);
                if app.monitors.len() > 1 {
                    ui.painter().circle_filled(b2_rect.center(), 10.5, qbg);
                    ui.painter().text(b2_rect.center(), egui::Align2::CENTER_CENTER, "2", fonts::semibold(10.0), Color32::WHITE);
                }
            }

            // Bottom-left: Sun/Moon tone override (shown once detected or on hover)
            let tone_rect = Rect::from_min_size(
                Pos2::new(rect.left() + 8.0, rect.bottom() - 30.0),
                Vec2::splat(22.0),
            );
            let tone_resp = ui.interact(tone_rect, ui.id().with(("sq_tone", wp.id)), Sense::click());
            if wp.mood_detected && (show_quick || tone_resp.hovered()) {
                let tbg = Color32::from_rgba_unmultiplied(0, 0, 0, 145);
                ui.painter().circle_filled(tone_rect.center(), 11.0, tbg);
                widgets::draw_icon(
                    ui.painter(),
                    tone_rect.center(),
                    10.0,
                    Color32::WHITE,
                    tbg,
                    if wp.mood == ThemeMode::Light { Icon::Sun } else { Icon::Moon },
                );
            }

            // Hover-only quiet bottom title scrim (keeps resting grid pure Apple Photos art!)
            if show_quick {
                let bar = Rect::from_min_max(
                    Pos2::new(rect.left(), rect.bottom() - 36.0),
                    rect.max,
                );
                ui.painter().rect_filled(
                    bar,
                    CornerRadius { nw: 0, ne: 0, sw: 12, se: 12 },
                    Color32::from_rgba_unmultiplied(0, 0, 0, 120),
                );
                let clip = ui.painter().with_clip_rect(Rect::from_min_max(
                    Pos2::new(rect.left() + 34.0, rect.bottom() - 32.0),
                    Pos2::new(rect.right() - 56.0, rect.bottom() - 4.0),
                ));
                clip.text(
                    Pos2::new(rect.left() + 34.0, rect.bottom() - 19.0),
                    egui::Align2::LEFT_CENTER,
                    &wp.title,
                    fonts::semibold(10.5),
                    Color32::WHITE,
                );
                // Re-draw crisp quick-assign pills above scrim
                let qbg = Color32::from_rgba_unmultiplied(28, 28, 30, 215);
                ui.painter().circle_filled(b1_rect.center(), 10.5, qbg);
                ui.painter().text(b1_rect.center(), egui::Align2::CENTER_CENTER, "1", fonts::semibold(10.0), Color32::WHITE);
                if app.monitors.len() > 1 {
                    ui.painter().circle_filled(b2_rect.center(), 10.5, qbg);
                    ui.painter().text(b2_rect.center(), egui::Align2::CENTER_CENTER, "2", fonts::semibold(10.0), Color32::WHITE);
                }
                if wp.mood_detected {
                    let tbg = Color32::from_rgba_unmultiplied(28, 28, 30, 200);
                    ui.painter().circle_filled(tone_rect.center(), 11.0, tbg);
                    widgets::draw_icon(
                        ui.painter(),
                        tone_rect.center(),
                        10.0,
                        Color32::WHITE,
                        tbg,
                        if wp.mood == ThemeMode::Light { Icon::Sun } else { Icon::Moon },
                    );
                }
            }

            // Outer selection / hover ring
            let ring_stroke = if is_active {
                Stroke::new(2.0_f32, p.ring)
            } else if show_quick {
                Stroke::new(1.2_f32, p.separator_strong)
            } else {
                Stroke::new(0.75_f32, p.separator)
            };
            ui.painter()
                .rect_stroke(rect, CornerRadius::same(12), ring_stroke, StrokeKind::Inside);

            if show_quick
                && b1_resp
                    .on_hover_text("Apply to Display 1")
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
            {
                app.assign_wallpaper(ctx, 0, wp.id);
            } else if show_quick
                && app.monitors.len() > 1
                && b2_resp
                    .on_hover_text("Apply to Display 2")
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
            {
                app.assign_wallpaper(ctx, 1, wp.id);
            } else if fav_visible && fav_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                app.toggle_favorite(wp.id);
            } else if wp.mood_detected
                && (show_quick || tone_resp.hovered())
                && tone_resp
                    .on_hover_text("Override Light / Dark tag")
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
            {
                app.flip_wallpaper_tone(ctx, wp.id);
            } else {
                if resp.drag_started() {
                    app.dragging_wp_id = Some(wp.id);
                }
                if resp.clicked() {
                    app.assign_wallpaper(ctx, target_mon, wp.id);
                }
            }

            if !wp.file_path.is_empty() {
                resp.context_menu(|ui| {
                    if ui.button("Apply to Display 1").clicked() {
                        app.assign_wallpaper(ctx, 0, wp.id);
                        ui.close_menu();
                    }
                    if app.monitors.len() > 1 && ui.button("Apply to Display 2").clicked() {
                        app.assign_wallpaper(ctx, 1, wp.id);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button("Frame for Display 1…").clicked() {
                        app.open_crop_editor(ctx, 0, wp.id);
                        ui.close_menu();
                    }
                    if app.monitors.len() > 1 && ui.button("Frame for Display 2…").clicked() {
                        app.open_crop_editor(ctx, 1, wp.id);
                        ui.close_menu();
                    }
                    if app.monitors.len() >= 2 && ui.button("Span across all displays").clicked() {
                        app.span_wallpaper_across_displays(ctx, wp.id);
                        ui.close_menu();
                    }
                    if !app.collections.is_empty() {
                        ui.separator();
                        let col_names: Vec<String> =
                            app.collections.iter().map(|c| c.name.clone()).collect();
                        ui.menu_button("Collections", |ui| {
                            for name in col_names {
                                let in_col = app.is_in_collection(&name, &wp.file_path);
                                let lbl = if in_col {
                                    format!("✓  {name}")
                                } else {
                                    format!("    {name}")
                                };
                                if ui.button(lbl).clicked() {
                                    app.toggle_in_collection(ctx, &name, &wp.file_path);
                                    ui.close_menu();
                                }
                            }
                        });
                    }
                    ui.separator();
                    if ui.button(format!("Tag as {}", wp.mood.flipped().label())).clicked() {
                        app.flip_wallpaper_tone(ctx, wp.id);
                        ui.close_menu();
                    }
                    if ui.button("Show in Explorer").clicked() {
                        crate::win32::open_in_explorer(&wp.file_path);
                        ui.close_menu();
                    }
                });
            }

            let _ = resp
                .on_hover_text(format!("{} · {}", wp.title, wp.resolution_label()))
                .on_hover_cursor(egui::CursorIcon::PointingHand);
        }
    }
}
