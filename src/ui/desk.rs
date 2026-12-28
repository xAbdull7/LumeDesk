use crate::app::LumeDeskApp;
use crate::crop;
use crate::fonts;
use crate::models::{LookPreset, MonitorState, NavTab, ThemeMode, WindowMode};
use crate::theme::Palette;
use crate::ui::widgets::{self, Icon};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, Vec2,
};

pub fn render(app: &mut LumeDeskApp, ctx: &egui::Context, ui: &mut egui::Ui, p: Palette) {
    match app.window_mode {
        WindowMode::Studio => render_studio(app, ctx, ui, p),
        WindowMode::Compact => render_compact(app, ctx, ui, p),
    }
}

fn render_studio(app: &mut LumeDeskApp, ctx: &egui::Context, ui: &mut egui::Ui, p: Palette) {
    let avail = ui.available_size();
    let w = avail.x.max(580.0);
    let h = avail.y.max(460.0);

    let spacing_y = ui.spacing().item_spacing.y;
    let looks_header_h = 22.0_f32;
    let looks_row_h = 80.0_f32;
    let switch_band_h = 56.0_f32;
    let gap_1 = 18.0_f32;
    let gap_2 = 14.0_f32;
    let gap_3 = 6.0_f32;
    let gaps_total = gap_1 + gap_2 + gap_3 + spacing_y * 6.0 + 4.0;
    let stage_h = (h - switch_band_h - looks_header_h - looks_row_h - gaps_total).max(200.0);

    // 1. Hardware Stage Card
    let (stage_rect, _) = ui.allocate_exact_size(Vec2::new(w, stage_h), Sense::hover());
    ui.painter()
        .rect_filled(stage_rect, CornerRadius::same(20), p.surface);
    ui.painter().rect_stroke(
        stage_rect,
        CornerRadius::same(20),
        Stroke::new(1.0_f32, p.separator),
        StrokeKind::Inside,
    );

    let caption_reserve = 50.0_f32;
    let top_pad = 30.0_f32;
    let usable_h = (stage_h - top_pad - caption_reserve).max(120.0);
    let usable_w = (w - 96.0).max(360.0);

    let monitors = app.monitors.clone();
    let pointer_pos = ctx.input(|i| i.pointer.latest_pos());
    let pointer_released = ctx.input(|i| i.pointer.primary_released());

    if monitors.len() == 1 {
        let mut mw = (usable_h * 0.88) * 16.0 / 9.0;
        let mut mh = usable_h * 0.88;
        if mw > usable_w * 0.8 {
            let s = (usable_w * 0.8) / mw;
            mw *= s;
            mh *= s;
        }
        let r = Rect::from_center_size(
            Pos2::new(stage_rect.center().x, stage_rect.top() + top_pad + usable_h * 0.5),
            Vec2::new(mw, mh),
        );
        handle_and_draw_monitor(app, ctx, ui, p, &monitors[0], r, pointer_pos, pointer_released);
    } else if monitors.len() == 2 {
        let gap = (usable_w * 0.055).clamp(28.0, 56.0);
        let mut main_h = (usable_h * 0.80).min(248.0);
        let mut vert_h = (usable_h * 0.96).min(296.0);
        let mut main_w = main_h * (monitors[0].width.max(1) as f32 / monitors[0].height.max(1) as f32);
        let mut vert_w = vert_h * (monitors[1].width.max(1) as f32 / monitors[1].height.max(1) as f32);
        if main_w + gap + vert_w > usable_w {
            let s = (usable_w - gap) / (main_w + vert_w);
            main_w *= s;
            main_h *= s;
            vert_w *= s;
            vert_h *= s;
        }

        let start_x = stage_rect.center().x - (main_w + gap + vert_w) * 0.5;
        let base_y = stage_rect.top() + top_pad + vert_h + (usable_h - vert_h) * 0.5;

        let main_rect = Rect::from_min_size(Pos2::new(start_x, base_y - main_h), Vec2::new(main_w, main_h));
        let vert_rect = Rect::from_min_size(Pos2::new(start_x + main_w + gap, base_y - vert_h), Vec2::new(vert_w, vert_h));

        handle_and_draw_monitor(app, ctx, ui, p, &monitors[0], main_rect, pointer_pos, pointer_released);
        handle_and_draw_monitor(app, ctx, ui, p, &monitors[1], vert_rect, pointer_pos, pointer_released);
    } else {
        // Dynamic physical layout for 3+ monitors using real virtual-desktop bounds
        let min_x = monitors.iter().map(|m| m.left).min().unwrap_or(0) as f32;
        let min_y = monitors.iter().map(|m| m.top).min().unwrap_or(0) as f32;
        let max_x = monitors.iter().map(|m| m.left + m.width as i32).max().unwrap_or(1920) as f32;
        let max_y = monitors.iter().map(|m| m.top + m.height as i32).max().unwrap_or(1080) as f32;
        let span_w = (max_x - min_x).max(1.0);
        let span_h = (max_y - min_y).max(1.0);
        let scale = (usable_w / span_w).min(usable_h / span_h);
        let draw_w = span_w * scale;
        let draw_h = span_h * scale;
        let ox = stage_rect.center().x - draw_w * 0.5;
        let oy = stage_rect.top() + top_pad + (usable_h - draw_h) * 0.5;
        for mon in &monitors {
            let rx = ox + (mon.left as f32 - min_x) * scale;
            let ry = oy + (mon.top as f32 - min_y) * scale;
            let rw = (mon.width as f32 * scale - 10.0).max(40.0);
            let rh = (mon.height as f32 * scale - 6.0).max(40.0);
            let r = Rect::from_min_size(Pos2::new(rx + 5.0, ry + 3.0), Vec2::new(rw, rh));
            handle_and_draw_monitor(app, ctx, ui, p, mon, r, pointer_pos, pointer_released);
        }
    }

    // Subtle "Choose Folder" pill inside stage top-right only when no real folder is selected yet
    if !app.has_real_folder() {
        let cta_rect = Rect::from_min_size(
            Pos2::new(stage_rect.right() - 148.0, stage_rect.top() + 14.0),
            Vec2::new(134.0, 30.0),
        );
        let mut cta_ui = ui.new_child(egui::UiBuilder::new().max_rect(cta_rect));
        if widgets::neutral_pill(&mut cta_ui, p, "Choose Folder", Some(Icon::Folder)).clicked() {
            app.pick_wallpaper_folder(ctx);
        }
    } else if app.indexing {
        let lbl_rect = Rect::from_min_size(
            Pos2::new(stage_rect.right() - 148.0, stage_rect.top() + 14.0),
            Vec2::new(134.0, 26.0),
        );
        ui.painter().text(
            lbl_rect.right_center(),
            egui::Align2::RIGHT_CENTER,
            format!("Indexing… {}", app.wallpapers.len()),
            fonts::regular(11.5),
            p.label_3,
        );
    } else if monitors.len() >= 2 {
        if let Some(wp_id) = monitors[0].wallpaper_id {
            let span_rect = Rect::from_min_size(
                Pos2::new(stage_rect.right() - 134.0, stage_rect.top() + 14.0),
                Vec2::new(120.0, 28.0),
            );
            let mut span_ui = ui.new_child(egui::UiBuilder::new().max_rect(span_rect));
            span_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::neutral_pill(ui, p, "Span Both", Some(Icon::Crop))
                    .on_hover_text("Span Display 1 wallpaper seamlessly across all displays")
                    .clicked()
                {
                    app.span_wallpaper_across_displays(ctx, wp_id);
                }
            });
        }
    }

    ui.add_space(gap_1);

    // 2. Centered Appearance Switch
    ui.allocate_ui_with_layout(
        Vec2::new(w, switch_band_h),
        Layout::top_down(Align::Center),
        |ui| {
            if let Some(next) = widgets::appearance_switch(
                ui,
                p,
                app.theme_settings.apps_theme,
                app.theme_t,
                220.0,
            ) {
                app.set_apps_theme(ctx, next);
            }
            ui.add_space(4.0);
            let caption = match app.theme_settings.last_switch_ms {
                Some(ms) => format!("Switched in {:.1} ms  ·  Ctrl+Alt+D", ms),
                None => "Ctrl+Alt+D  ·  Double-click desktop hides icons".to_string(),
            };
            ui.label(RichText::new(caption).font(fonts::regular(11.0)).color(p.label_3));
        },
    );

    ui.add_space(gap_2);

    // 3. Looks Strip
    ui.allocate_ui_with_layout(
        Vec2::new(w, looks_header_h),
        Layout::left_to_right(Align::Center),
        |ui| {
            let hdr = if app.looks.is_empty() { "Quick Picks" } else { "Looks" };
            ui.label(RichText::new(hdr).font(fonts::semibold(13.0)).color(p.label));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let link = ui
                    .add(
                        egui::Button::new(
                            RichText::new(if app.looks.is_empty() { "Open Looks" } else { "View all" })
                                .font(fonts::regular(12.0))
                                .color(p.label_2),
                        )
                        .frame(false),
                    )
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if link.clicked() {
                    app.active_tab = NavTab::Looks;
                }
                if app.looks.is_empty() {
                    ui.add_space(10.0);
                    let save_link = ui
                        .add(
                            egui::Button::new(
                                RichText::new("+ Save Desk")
                                    .font(fonts::semibold(12.0))
                                    .color(p.label),
                            )
                            .frame(false),
                        )
                        .on_hover_cursor(egui::CursorIcon::PointingHand);
                    if save_link.clicked() {
                        app.save_current_look(ctx);
                    }
                }
            });
        },
    );

    ui.add_space(gap_3);

    let looks_snap: Vec<LookPreset> = app.looks.iter().take(4).cloned().collect();
    if looks_snap.is_empty() {
        let mut picks: Vec<_> = app.wallpapers.iter().filter(|wp| wp.favorite).take(4).cloned().collect();
        if picks.len() < 4 {
            for wp in &app.wallpapers {
                if picks.len() >= 4 {
                    break;
                }
                if !picks.iter().any(|x| x.id == wp.id) {
                    picks.push(wp.clone());
                }
            }
        }
        if picks.is_empty() {
            Frame::new()
                .fill(p.surface)
                .corner_radius(CornerRadius::same(14))
                .stroke(Stroke::new(1.0_f32, p.separator))
                .inner_margin(Margin::symmetric(16, 20))
                .show(ui, |ui| {
                    ui.set_width(w - 32.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Choose a folder or pair Display 1 & 2, then save your first Look.")
                                .font(fonts::regular(12.5))
                                .color(p.label_2),
                        );
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::solid_pill(ui, p, "Save Desk", Some(Icon::Plus)).clicked() {
                                app.save_current_look(ctx);
                            }
                        });
                    });
                });
        } else {
            let count = picks.len().max(1);
            let col_gap = 14.0_f32;
            let card_w = ((w - col_gap * (count - 1) as f32) / count as f32).max(120.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = col_gap;
                for wp in &picks {
                    app.ensure_thumbnail(wp.id);
                    let target_mon = if wp.orientation == crate::models::Orientation::Landscape {
                        0
                    } else if app.monitors.len() > 1 {
                        1
                    } else {
                        0
                    };
                    let active = app.monitors.get(target_mon).and_then(|m| m.wallpaper_id) == Some(wp.id);
                    if quick_pick_card(app, ui, p, wp, Vec2::new(card_w, looks_row_h), active).clicked() {
                        app.assign_wallpaper(ctx, target_mon, wp.id);
                    }
                }
            });
        }
    } else {
        let count = looks_snap.len().max(1);
        let col_gap = 14.0_f32;
        let card_w = ((w - col_gap * (count - 1) as f32) / count as f32).max(120.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = col_gap;
            for look in &looks_snap {
                app.ensure_thumbnail(look.main_wp_id);
                app.ensure_thumbnail(look.vertical_wp_id);
                let active = app.is_look_active(look);
                if look_strip_card(app, ui, p, look, Vec2::new(card_w, looks_row_h), active).clicked()
                {
                    app.apply_look(ctx, look.id);
                }
            }
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_and_draw_monitor(
    app: &mut LumeDeskApp,
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    p: Palette,
    mon: &MonitorState,
    screen_rect: Rect,
    pointer_pos: Option<Pos2>,
    pointer_released: bool,
) {
    if let Some(id) = mon.wallpaper_id {
        app.ensure_thumbnail(id);
    }
    let wp_title = mon
        .wallpaper_id
        .and_then(|id| app.wallpaper_by_id(id))
        .map(|w| w.title.clone())
        .unwrap_or_else(|| "Unassigned".to_string());

    let drop_zone = screen_rect.expand(12.0);
    let hovered = pointer_pos.is_some_and(|pos| drop_zone.contains(pos));
    let drop_hover = app.dragging_wp_id.is_some() && hovered;
    if drop_hover && pointer_released {
        if let Some(wp_id) = app.dragging_wp_id.take() {
            app.assign_wallpaper(ctx, mon.id, wp_id);
        }
    }

    let (prev_clicked, next_clicked, crop_clicked) =
        draw_hardware_monitor(app, ui, p, mon, screen_rect, &wp_title, hovered, drop_hover);
    if crop_clicked {
        if let Some(wp_id) = mon.wallpaper_id {
            app.open_crop_editor(ctx, mon.id, wp_id);
        }
    } else if prev_clicked {
        app.step_monitor_wallpaper(ctx, mon.id, false);
    } else if next_clicked {
        app.step_monitor_wallpaper(ctx, mon.id, true);
    }
}

fn render_compact(app: &mut LumeDeskApp, ctx: &egui::Context, ui: &mut egui::Ui, p: Palette) {
    let w = ui.available_width().max(280.0);

    let stage_h = 196.0_f32;
    let (stage_rect, _) = ui.allocate_exact_size(Vec2::new(w, stage_h), Sense::hover());
    ui.painter()
        .rect_filled(stage_rect, CornerRadius::same(18), p.surface);
    ui.painter().rect_stroke(
        stage_rect,
        CornerRadius::same(18),
        Stroke::new(1.0_f32, p.separator),
        StrokeKind::Inside,
    );

    let main_h = 114.0_f32;
    let main_w = (main_h * 16.0 / 9.0).min(w * 0.56);
    let vert_h = 138.0_f32;
    let vert_w = vert_h * 9.0 / 16.0;
    let gap = 20.0_f32;
    let start_x = stage_rect.center().x - (main_w + gap + vert_w) * 0.5;
    let base_y = stage_rect.bottom() - 32.0;

    let main_rect = Rect::from_min_size(Pos2::new(start_x, base_y - main_h), Vec2::new(main_w, main_h));
    let vert_rect = Rect::from_min_size(Pos2::new(start_x + main_w + gap, base_y - vert_h), Vec2::new(vert_w, vert_h));

    let monitors = app.monitors.clone();
    for (idx, mon) in monitors.iter().take(2).enumerate() {
        let r = if idx == 0 { main_rect } else { vert_rect };
        let bezel = r.expand(4.0);
        let sh_alpha = if p.dark_t > 0.5 { 130 } else { 62 };
        widgets::paint_soft_shadow(ui.painter(), &app.shadow_tex, bezel, 18.0, 8.0, sh_alpha);
        ui.painter()
            .rect_filled(bezel, CornerRadius::same(9), p.bezel);
        if let Some(wp_id) = mon.wallpaper_id {
            if let Some(tex) = app.textures.get(&wp_id) {
                let (iw, ih) = app.wallpaper_by_id(wp_id).map(|w| (w.width, w.height)).unwrap_or((mon.width, mon.height));
                let uv = crop::compute_uv(iw, ih, mon.width, mon.height, app.crop_for(mon.id, wp_id));
                egui::Image::new(tex)
                    .uv(uv)
                    .corner_radius(CornerRadius::same(5))
                    .paint_at(ui, r);
            }
        }
        ui.painter().text(
            Pos2::new(r.center().x, bezel.bottom() + 14.0),
            egui::Align2::CENTER_CENTER,
            mon.orientation.short_ratio(),
            fonts::regular(10.5),
            p.label_3,
        );
    }

    ui.add_space(16.0);

    if let Some(next) = widgets::appearance_switch(ui, p, app.theme_settings.apps_theme, app.theme_t, w) {
        app.set_apps_theme(ctx, next);
    }

    ui.add_space(14.0);

    let monitors = app.monitors.clone();
    Frame::new()
        .fill(p.surface)
        .corner_radius(CornerRadius::same(14))
        .stroke(Stroke::new(1.0_f32, p.separator))
        .inner_margin(Margin::symmetric(14, 4))
        .show(ui, |ui| {
            for (i, mon) in monitors.iter().enumerate() {
                if i > 0 {
                    let (lr, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), Sense::hover());
                    ui.painter().line_segment([lr.left_center(), lr.right_center()], Stroke::new(1.0_f32, p.separator));
                }
                if let Some(id) = mon.wallpaper_id {
        app.ensure_thumbnail(id);
    }
    let wp_title = mon
                    .wallpaper_id
                    .and_then(|id| app.wallpaper_by_id(id))
                    .map(|x| x.title.clone())
                    .unwrap_or_else(|| "Unassigned".to_string());
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 0.0;
                        ui.label(RichText::new(&mon.name).font(fonts::semibold(12.5)).color(p.label));
                        ui.label(RichText::new(wp_title).font(fonts::regular(11.0)).color(p.label_3));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 2.0;
                        if widgets::icon_button(ui, p, Icon::Next, "Next", false).clicked() {
                            app.step_monitor_wallpaper(ctx, mon.id, true);
                        }
                        if widgets::icon_button(ui, p, Icon::Prev, "Previous", false).clicked() {
                            app.step_monitor_wallpaper(ctx, mon.id, false);
                        }
                    });
                });
                ui.add_space(6.0);
            }
        });

    ui.add_space(12.0);
    let looks_snap: Vec<LookPreset> = app.looks.iter().take(4).cloned().collect();
    if !looks_snap.is_empty() {
        ui.label(RichText::new("Looks").font(fonts::semibold(12.5)).color(p.label_2));
        ui.add_space(6.0);
        let gap = 10.0_f32;
        let cw = ((w - gap) * 0.5).max(120.0);
        for row in looks_snap.chunks(2) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for look in row {
                    let active = app.is_look_active(look);
                    if look_strip_card(app, ui, p, look, Vec2::new(cw, 70.0), active).clicked() {
                        app.apply_look(ctx, look.id);
                    }
                }
            });
            ui.add_space(8.0);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_hardware_monitor(
    app: &LumeDeskApp,
    ui: &mut egui::Ui,
    p: Palette,
    mon: &MonitorState,
    inner_rect: Rect,
    wp_title: &str,
    hovered: bool,
    drop_hover: bool,
) -> (bool, bool, bool) {
    let bezel = inner_rect.expand(5.5);

    let sh_alpha = if p.dark_t > 0.5 { 165 } else { 78 };
    widgets::paint_soft_shadow(ui.painter(), &app.shadow_tex, bezel, 28.0, 14.0, sh_alpha);

    ui.painter()
        .rect_filled(bezel, CornerRadius::same(11), p.bezel);
    ui.painter().rect_stroke(
        bezel,
        CornerRadius::same(11),
        Stroke::new(
            if drop_hover { 2.0_f32 } else { 1.0_f32 },
            if drop_hover { p.ring } else { p.bezel_edge },
        ),
        StrokeKind::Inside,
    );

    if let Some(wp_id) = mon.wallpaper_id {
        if let Some(tex) = app.textures.get(&wp_id) {
            let (iw, ih) = app
                .wallpaper_by_id(wp_id)
                .map(|w| (w.width, w.height))
                .unwrap_or((mon.width, mon.height));
            let uv = crop::compute_uv(iw, ih, mon.width, mon.height, app.crop_for(mon.id, wp_id));
            egui::Image::new(tex)
                .uv(uv)
                .corner_radius(CornerRadius::same(6))
                .paint_at(ui, inner_rect);
        }
    } else {
        ui.painter()
            .rect_filled(inner_rect, CornerRadius::same(6), p.track);
        ui.painter().text(
            inner_rect.center(),
            egui::Align2::CENTER_CENTER,
            "Drop wallpaper",
            fonts::regular(11.5),
            p.label_3,
        );
    }

    let tb_h = 8.0_f32;
    let tb_rect = Rect::from_min_max(
        Pos2::new(inner_rect.left(), inner_rect.bottom() - tb_h),
        inner_rect.max,
    );
    let (tb_bg, tb_pill) = match app.theme_settings.system_theme {
        ThemeMode::Dark => (
            Color32::from_rgba_unmultiplied(12, 12, 14, 190),
            Color32::from_rgba_unmultiplied(255, 255, 255, 130),
        ),
        ThemeMode::Light => (
            Color32::from_rgba_unmultiplied(245, 245, 247, 215),
            Color32::from_rgba_unmultiplied(0, 0, 0, 115),
        ),
    };
    ui.painter().rect_filled(tb_rect, CornerRadius { nw: 0, ne: 0, sw: 6, se: 6 }, tb_bg);
    ui.painter().rect_filled(
        Rect::from_center_size(tb_rect.center(), Vec2::new(28.0, 3.0)),
        CornerRadius::same(2),
        tb_pill,
    );

    if drop_hover {
        ui.painter().rect_filled(
            inner_rect,
            CornerRadius::same(6),
            Color32::from_rgba_unmultiplied(0, 0, 0, 125),
        );
        ui.painter().text(
            inner_rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("Drop on {}", mon.name),
            fonts::semibold(12.5),
            Color32::WHITE,
        );
    }

    let mut prev_clicked = false;
    let mut next_clicked = false;
    let mut crop_clicked = false;
    if hovered && !drop_hover {
        let btn_y = inner_rect.center().y;
        let prev_rect = Rect::from_center_size(Pos2::new(inner_rect.left() + 20.0, btn_y), Vec2::splat(26.0));
        let next_rect = Rect::from_center_size(Pos2::new(inner_rect.right() - 20.0, btn_y), Vec2::splat(26.0));
        let pr = ui.interact(prev_rect, ui.id().with(("mon_prev", mon.id)), Sense::click());
        let nr = ui.interact(next_rect, ui.id().with(("mon_next", mon.id)), Sense::click());
        let chip_bg = Color32::from_rgba_unmultiplied(0, 0, 0, 148);
        ui.painter().circle_filled(prev_rect.center(), 13.0, chip_bg);
        ui.painter().circle_filled(next_rect.center(), 13.0, chip_bg);
        widgets::draw_icon(ui.painter(), prev_rect.center(), 11.5, Color32::WHITE, chip_bg, Icon::Prev);
        widgets::draw_icon(ui.painter(), next_rect.center(), 11.5, Color32::WHITE, chip_bg, Icon::Next);
        prev_clicked = pr.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
        next_clicked = nr.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();

        if mon.wallpaper_id.is_some() {
            let crop_rect = Rect::from_min_size(
                Pos2::new(inner_rect.right() - 72.0, inner_rect.top() + 10.0),
                Vec2::new(62.0, 24.0),
            );
            let cr = ui.interact(crop_rect, ui.id().with(("mon_crop", mon.id)), Sense::click());
            ui.painter().rect_filled(crop_rect, CornerRadius::same(12), chip_bg);
            widgets::draw_icon(
                ui.painter(),
                Pos2::new(crop_rect.left() + 13.0, crop_rect.center().y),
                11.0,
                Color32::WHITE,
                chip_bg,
                Icon::Crop,
            );
            ui.painter().text(
                Pos2::new(crop_rect.left() + 26.0, crop_rect.center().y),
                egui::Align2::LEFT_CENTER,
                "Frame",
                fonts::semibold(10.5),
                Color32::WHITE,
            );
            crop_clicked = cr
                .on_hover_text("Adjust crop, pan & zoom for this display")
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked();
        }
    }

    ui.painter().text(
        Pos2::new(inner_rect.center().x, bezel.bottom() + 18.0),
        egui::Align2::CENTER_CENTER,
        format!("{} · {}", mon.name, mon.resolution_label()),
        fonts::semibold(11.5),
        p.label_2,
    );
    ui.painter().text(
        Pos2::new(inner_rect.center().x, bezel.bottom() + 34.0),
        egui::Align2::CENTER_CENTER,
        wp_title,
        fonts::regular(11.0),
        p.label_3,
    );

    (prev_clicked, next_clicked, crop_clicked)
}

fn quick_pick_card(
    app: &LumeDeskApp,
    ui: &mut egui::Ui,
    p: Palette,
    wp: &crate::models::WallpaperItem,
    size: Vec2,
    active: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if resp.hovered() { p.surface_elevated } else { p.surface };
    let border = if active {
        Stroke::new(1.6_f32, p.ring)
    } else if resp.hovered() {
        Stroke::new(1.0_f32, p.separator_strong)
    } else {
        Stroke::new(1.0_f32, p.separator)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(14), bg);

    let thumb_s = 54.0_f32;
    let t_rect = Rect::from_min_size(
        Pos2::new(rect.left() + 12.0, rect.center().y - thumb_s * 0.5),
        Vec2::splat(thumb_s),
    );
    if let Some(tex) = app.textures.get(&wp.id) {
        let uv = crop::compute_uv(wp.width, wp.height, 1, 1, crop::CropState::default());
        egui::Image::new(tex)
            .uv(uv)
            .corner_radius(CornerRadius::same(9))
            .paint_at(ui, t_rect);
    } else {
        ui.painter().rect_filled(t_rect, CornerRadius::same(9), p.track);
    }

    let text_x = t_rect.right() + 12.0;
    let clip = ui.painter().with_clip_rect(Rect::from_min_max(
        Pos2::new(text_x, rect.top() + 6.0),
        Pos2::new(rect.right() - 10.0, rect.bottom() - 6.0),
    ));
    clip.text(
        Pos2::new(text_x, rect.center().y - 8.0),
        egui::Align2::LEFT_CENTER,
        &wp.title,
        fonts::semibold(12.0),
        p.label,
    );
    clip.text(
        Pos2::new(text_x, rect.center().y + 9.0),
        egui::Align2::LEFT_CENTER,
        format!("{} · {}", wp.orientation.short_ratio(), wp.mood.label()),
        fonts::regular(10.5),
        p.label_3,
    );

    ui.painter()
        .rect_stroke(rect, CornerRadius::same(14), border, StrokeKind::Inside);

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn look_strip_card(
    app: &LumeDeskApp,
    ui: &mut egui::Ui,
    p: Palette,
    look: &LookPreset,
    size: Vec2,
    active: bool,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let bg = if resp.hovered() { p.surface_elevated } else { p.surface };
    let border = if active {
        Stroke::new(1.6_f32, p.ring)
    } else if resp.hovered() {
        Stroke::new(1.0_f32, p.separator_strong)
    } else {
        Stroke::new(1.0_f32, p.separator)
    };
    ui.painter().rect_filled(rect, CornerRadius::same(14), bg);

    let mw = 48.0_f32;
    let mh = 27.0_f32;
    let vh = 33.0_f32;
    let vw = 18.5_f32;
    let m_rect = Rect::from_min_size(Pos2::new(rect.left() + 14.0, rect.center().y - mh * 0.5), Vec2::new(mw, mh));
    let v_rect = Rect::from_min_size(Pos2::new(m_rect.right() + 5.0, rect.center().y - vh * 0.5), Vec2::new(vw, vh));

    if let Some(tex) = app.textures.get(&look.main_wp_id) {
        let (iw, ih) = app.wallpaper_by_id(look.main_wp_id).map(|w| (w.width, w.height)).unwrap_or((16, 9));
        let uv = crop::compute_uv(iw, ih, 16, 9, app.crop_for(0, look.main_wp_id));
        egui::Image::new(tex).uv(uv).corner_radius(CornerRadius::same(5)).paint_at(ui, m_rect);
    }
    if let Some(tex) = app.textures.get(&look.vertical_wp_id) {
        let (iw, ih) = app.wallpaper_by_id(look.vertical_wp_id).map(|w| (w.width, w.height)).unwrap_or((9, 16));
        let uv = crop::compute_uv(iw, ih, 9, 16, app.crop_for(1, look.vertical_wp_id));
        egui::Image::new(tex).uv(uv).corner_radius(CornerRadius::same(4)).paint_at(ui, v_rect);
    }

    let text_x = v_rect.right() + 13.0;
    let clip = ui.painter().with_clip_rect(Rect::from_min_max(
        Pos2::new(text_x, rect.top() + 6.0),
        Pos2::new(rect.right() - 12.0, rect.bottom() - 6.0),
    ));
    clip.text(
        Pos2::new(text_x, rect.center().y - 8.0),
        egui::Align2::LEFT_CENTER,
        &look.name,
        fonts::semibold(12.5),
        p.label,
    );
    clip.text(
        Pos2::new(text_x, rect.center().y + 9.0),
        egui::Align2::LEFT_CENTER,
        look.mode.label(),
        fonts::regular(11.0),
        if active { p.label_2 } else { p.label_3 },
    );

    ui.painter()
        .rect_stroke(rect, CornerRadius::same(14), border, StrokeKind::Inside);

    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
