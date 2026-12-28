mod crop_modal;
mod desk;
mod dupes_modal;
mod library;
mod looks;
mod settings_sheet;
mod widgets;

use crate::app::LumeDeskApp;
use crate::fonts;
use crate::models::{NavTab, Orientation, WindowMode};
use crate::theme::Palette;
use eframe::egui::{
    self, Align, CornerRadius, Frame, Layout, Margin, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2,
};
use widgets::Icon;

pub fn render_shell(app: &mut LumeDeskApp, ctx: &egui::Context, p: Palette) {
    let screen = ctx.screen_rect();
    let pad_x = if app.window_mode == WindowMode::Compact {
        18_i8
    } else {
        28_i8
    };

    egui::CentralPanel::default()
        .frame(Frame::new().fill(p.bg).inner_margin(Margin::same(0)))
        .show(ctx, |ui| {
            // Unified macOS-style top toolbar (56px) aligned to outer content margins
            render_toolbar(app, ctx, ui, p, pad_x as f32);

            let line_y = ui.cursor().top();
            let full = ui.max_rect();
            ui.painter().line_segment(
                [
                    Pos2::new(full.left() + pad_x as f32, line_y),
                    Pos2::new(full.right() - pad_x as f32, line_y),
                ],
                Stroke::new(1.0_f32, p.separator),
            );

            // Body canvas — Desk fits cleanly inside 100% of available height (zero clipping!)
            Frame::new()
                .inner_margin(Margin {
                    left: pad_x,
                    right: pad_x,
                    top: 20,
                    bottom: 22,
                })
                .show(ui, |ui| match app.active_tab {
                    NavTab::Desk => desk::render(app, ctx, ui, p),
                    NavTab::Library => {
                        egui::ScrollArea::vertical()
                            .id_salt("lib_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| library::render(app, ctx, ui, p));
                    }
                    NavTab::Looks => {
                        egui::ScrollArea::vertical()
                            .id_salt("looks_scroll")
                            .auto_shrink([false, false])
                            .show(ui, |ui| looks::render(app, ctx, ui, p));
                    }
                });
        });

    // Drag ghost preview when dragging a wallpaper
    if let Some(wp_id) = app.dragging_wp_id {
        if let (Some(pos), Some(tex), Some(wp)) = (
            ctx.input(|i| i.pointer.latest_pos()),
            app.textures.get(&wp_id),
            app.wallpaper_by_id(wp_id),
        ) {
            let size = match wp.orientation {
                Orientation::Landscape => Vec2::new(112.0, 63.0),
                Orientation::Portrait => Vec2::new(54.0, 96.0),
            };
            egui::Area::new(egui::Id::new("drag_wp_ghost"))
                .order(egui::Order::Tooltip)
                .interactable(false)
                .fixed_pos(pos - size * 0.5 + Vec2::new(8.0, -12.0))
                .show(ctx, |ui| {
                    let (r, _) = ui.allocate_exact_size(size, Sense::hover());
                    widgets::paint_soft_shadow(ui.painter(), &app.shadow_tex, r, 16.0, 6.0, 120);
                    egui::Image::new(tex)
                        .corner_radius(CornerRadius::same(7))
                        .paint_at(ui, r);
                    ui.painter().rect_stroke(
                        r,
                        CornerRadius::same(7),
                        Stroke::new(1.5_f32, p.ring),
                        StrokeKind::Inside,
                    );
                });
        }
    }

    // Quiet monochrome toast pill anchored cleanly beneath top toolbar
    if let Some(toast) = app.toast.clone() {
        egui::Area::new(egui::Id::new("lumedesk_toast_v3"))
            .order(egui::Order::Foreground)
            .anchor(egui::Align2::CENTER_TOP, Vec2::new(0.0, 68.0))
            .interactable(false)
            .show(ctx, |ui| {
                Frame::new()
                    .fill(p.surface_elevated)
                    .corner_radius(CornerRadius::same(16))
                    .stroke(Stroke::new(1.0_f32, p.separator_strong))
                    .inner_margin(Margin::symmetric(14, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(toast.text)
                                    .font(fonts::semibold(12.0))
                                    .color(p.label),
                            );
                            ui.label(egui::RichText::new("·").color(p.label_3));
                            ui.label(
                                egui::RichText::new(toast.detail)
                                    .font(fonts::regular(11.5))
                                    .color(p.label_2),
                            );
                        });
                    });
            });
    }

    if app.crop_editor.is_some() {
        crop_modal::render(app, ctx, screen, p);
    } else if app.dupes_open {
        dupes_modal::render(app, ctx, screen, p);
    } else if app.settings_open {
        settings_sheet::render(app, ctx, screen, p);
    }
}

fn render_toolbar(
    app: &mut LumeDeskApp,
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    p: Palette,
    pad_x: f32,
) {
    let h = 56.0_f32;
    let (bar_rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::hover());
    let inner = bar_rect.shrink2(Vec2::new(pad_x, 0.0));

    // Left: compact Split Pebble #09 mark + app name
    let left_rect = Rect::from_min_max(inner.left_top(), Pos2::new(inner.left() + 180.0, inner.bottom()));
    let mut left_ui = ui.new_child(egui::UiBuilder::new().max_rect(left_rect));
    left_ui.horizontal_centered(|ui| {
        let (logo_rect, _) = ui.allocate_exact_size(Vec2::splat(22.0), Sense::hover());
        egui::Image::new(&app.brand_icon).paint_at(ui, logo_rect);
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new("LumeDesk")
                .font(fonts::semibold(14.0))
                .color(p.label),
        );
    });

    // Exact Horizontal Center: Apple Segmented Control
    let (labels, seg_w, sel_idx, anim_pos): (Vec<&str>, f32, usize, f32) =
        if app.window_mode == WindowMode::Compact {
            let idx = if app.active_tab == NavTab::Looks { 1 } else { 0 };
            (vec!["Desk", "Looks"], 74.0, idx, idx as f32)
        } else {
            (
                vec!["Desk", "Library", "Looks"],
                88.0,
                app.active_tab.index(),
                app.tab_t,
            )
        };
    let seg_total_w = seg_w * labels.len() as f32 + 6.0;
    let center_rect = Rect::from_center_size(inner.center(), Vec2::new(seg_total_w, 34.0));
    let mut center_ui = ui.new_child(egui::UiBuilder::new().max_rect(center_rect));
    if let Some(clicked) =
        widgets::segmented_control(&mut center_ui, p, &labels, anim_pos, sel_idx, seg_w, 34.0)
    {
        app.active_tab = if app.window_mode == WindowMode::Compact {
            if clicked == 1 {
                NavTab::Looks
            } else {
                NavTab::Desk
            }
        } else {
            NavTab::ALL[clicked]
        };
    }

    // Right: quiet monochrome toolbar icons
    let right_rect = Rect::from_min_max(Pos2::new(inner.right() - 140.0, inner.top()), inner.right_bottom());
    let mut right_ui = ui.new_child(egui::UiBuilder::new().max_rect(right_rect));
    right_ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        if widgets::icon_button(ui, p, Icon::Gear, "Settings", app.settings_open).clicked() {
            app.settings_open = !app.settings_open;
        }
        let (win_ic, win_tip) = match app.window_mode {
            WindowMode::Studio => (Icon::Compact, "Compact Mode (Ctrl+Alt+M)"),
            WindowMode::Compact => (Icon::Expand, "Studio Mode (Ctrl+Alt+M)"),
        };
        if widgets::icon_button(ui, p, win_ic, win_tip, false).clicked() {
            app.toggle_window_mode(ctx);
        }
        if widgets::icon_button(ui, p, Icon::Shuffle, "Shuffle Both (Ctrl+Alt+W)", false).clicked()
        {
            app.shuffle_both(ctx);
        }
    });
}
