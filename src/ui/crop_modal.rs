use crate::app::LumeDeskApp;
use crate::crop::{self, CropState};
use crate::fonts;
use crate::theme::Palette;
use crate::ui::widgets::{self, Icon};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, Vec2,
};

pub fn render(app: &mut LumeDeskApp, ctx: &egui::Context, screen: Rect, p: Palette) {
    let Some(mut editor) = app.crop_editor.take() else {
        return;
    };

    let wp = app.wallpaper_by_id(editor.wp_id).cloned();
    let mon = app.monitors.iter().find(|m| m.id == editor.mon_id).cloned();
    let (Some(wp), Some(mon)) = (wp, mon) else {
        return;
    };

    let mut close_without_apply = false;
    let mut apply_now = false;

    // Backdrop scrim
    egui::Area::new(egui::Id::new("crop_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.left_top())
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let scrim = Color32::from_rgba_unmultiplied(0, 0, 0, if p.dark_t > 0.5 { 175 } else { 105 });
            ui.painter().rect_filled(rect, CornerRadius::same(0), scrim);
            if resp.clicked() {
                close_without_apply = true;
            }
        });

    let modal_w = (screen.width() - 56.0).clamp(520.0, 920.0);
    let modal_h = (screen.height() - 64.0).clamp(460.0, 660.0);

    egui::Area::new(egui::Id::new("crop_editor_modal"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(p.surface)
                .corner_radius(CornerRadius::same(18))
                .stroke(Stroke::new(1.0_f32, p.separator_strong))
                .inner_margin(Margin::same(20))
                .show(ui, |ui| {
                    let inner_w = modal_w - 40.0;
                    ui.set_width(inner_w);

                    // Header
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(
                                RichText::new(format!("Frame for {} · {}", mon.name, mon.resolution_label()))
                                    .font(fonts::semibold(16.0))
                                    .color(p.label),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "{} ({})  —  Drag to reposition, scroll to zoom",
                                    wp.title,
                                    wp.resolution_label()
                                ))
                                .font(fonts::regular(11.5))
                                .color(p.label_3),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::icon_button(ui, p, Icon::Close, "Close (Esc)", false).clicked() {
                                close_without_apply = true;
                            }
                        });
                    });

                    ui.add_space(14.0);

                    // Interactive Crop Stage
                    let stage_h = (modal_h - 178.0).max(260.0);
                    let (stage_rect, _) =
                        ui.allocate_exact_size(Vec2::new(inner_w, stage_h), Sense::hover());
                    ui.painter().rect_filled(
                        stage_rect,
                        CornerRadius::same(14),
                        if p.dark_t > 0.5 {
                            Color32::from_rgb(8, 8, 10)
                        } else {
                            Color32::from_rgb(232, 232, 237)
                        },
                    );

                    let tex = editor
                        .preview_tex
                        .as_ref()
                        .or_else(|| app.textures.get(&wp.id));

                    let img_ar = (wp.width.max(1) as f32) / (wp.height.max(1) as f32);
                    let mon_ar = (mon.width.max(1) as f32) / (mon.height.max(1) as f32);

                    // Fit the full uncropped image inside stage_rect with crisp padding
                    let pad_rect = stage_rect.shrink2(Vec2::new(28.0, 22.0));
                    let mut fit_w = pad_rect.width();
                    let mut fit_h = fit_w / img_ar;
                    if fit_h > pad_rect.height() {
                        fit_h = pad_rect.height();
                        fit_w = fit_h * img_ar;
                    }
                    let full_img_rect =
                        Rect::from_center_size(pad_rect.center(), Vec2::new(fit_w, fit_h));

                    // Compute the live target crop window sitting on top of the full image
                    let uv = crop::compute_uv(wp.width, wp.height, mon.width, mon.height, editor.crop);
                    let crop_rect = Rect::from_min_max(
                        Pos2::new(
                            full_img_rect.left() + uv.left() * full_img_rect.width(),
                            full_img_rect.top() + uv.top() * full_img_rect.height(),
                        ),
                        Pos2::new(
                            full_img_rect.left() + uv.right() * full_img_rect.width(),
                            full_img_rect.top() + uv.bottom() * full_img_rect.height(),
                        ),
                    );

                    let interact = ui.interact(
                        full_img_rect,
                        ui.id().with("crop_drag_canvas"),
                        Sense::click_and_drag(),
                    );

                    // Scroll wheel zoom inside stage
                    if interact.hovered() {
                        let scroll_y = ctx.input(|i| i.raw_scroll_delta.y);
                        if scroll_y.abs() > 0.1 {
                            editor.crop.zoom = (editor.crop.zoom + scroll_y * 0.0022).clamp(1.0, 3.0);
                        }
                    }

                    // Drag pointer directly shifts the crop frame!
                    let is_dragging = interact.dragged();
                    if is_dragging {
                        let delta = interact.drag_delta();
                        let slack_px_x = (full_img_rect.width() - crop_rect.width()).max(0.0);
                        let slack_px_y = (full_img_rect.height() - crop_rect.height()).max(0.0);
                        if slack_px_x > 1.0 {
                            editor.crop.pan_x = (editor.crop.pan_x + (delta.x * 2.0) / slack_px_x).clamp(-1.0, 1.0);
                        }
                        if slack_px_y > 1.0 {
                            editor.crop.pan_y = (editor.crop.pan_y + (delta.y * 2.0) / slack_px_y).clamp(-1.0, 1.0);
                        }
                    }
                    let _ = interact.on_hover_cursor(if is_dragging {
                        egui::CursorIcon::Grabbing
                    } else {
                        egui::CursorIcon::Grab
                    });

                    // Recompute after input so rendering has zero 1-frame lag!
                    let uv = crop::compute_uv(wp.width, wp.height, mon.width, mon.height, editor.crop);
                    let crop_rect = Rect::from_min_max(
                        Pos2::new(
                            full_img_rect.left() + uv.left() * full_img_rect.width(),
                            full_img_rect.top() + uv.top() * full_img_rect.height(),
                        ),
                        Pos2::new(
                            full_img_rect.left() + uv.right() * full_img_rect.width(),
                            full_img_rect.top() + uv.bottom() * full_img_rect.height(),
                        ),
                    );

                    // 1. Full image faintly visible underneath (so you see what's cropped!)
                    if let Some(t) = tex {
                        egui::Image::new(t)
                            .corner_radius(CornerRadius::same(8))
                            .paint_at(ui, full_img_rect);
                    }

                    // 2. Dim regions outside the crop box (4 crisp rectangles — zero seam!)
                    let dim = Color32::from_rgba_unmultiplied(0, 0, 0, 168);
                    let clip = ui.painter().with_clip_rect(full_img_rect);
                    // Top
                    clip.rect_filled(
                        Rect::from_min_max(full_img_rect.left_top(), Pos2::new(full_img_rect.right(), crop_rect.top())),
                        CornerRadius::ZERO,
                        dim,
                    );
                    // Bottom
                    clip.rect_filled(
                        Rect::from_min_max(Pos2::new(full_img_rect.left(), crop_rect.bottom()), full_img_rect.right_bottom()),
                        CornerRadius::ZERO,
                        dim,
                    );
                    // Left
                    clip.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(full_img_rect.left(), crop_rect.top()),
                            Pos2::new(crop_rect.left(), crop_rect.bottom()),
                        ),
                        CornerRadius::ZERO,
                        dim,
                    );
                    // Right
                    clip.rect_filled(
                        Rect::from_min_max(
                            Pos2::new(crop_rect.right(), crop_rect.top()),
                            Pos2::new(full_img_rect.right(), crop_rect.bottom()),
                        ),
                        CornerRadius::ZERO,
                        dim,
                    );

                    // 3. Subtle rule-of-thirds guides inside active crop box
                    let grid_col = Color32::from_rgba_unmultiplied(255, 255, 255, if is_dragging { 125 } else { 52 });
                    for frac in [1.0_f32 / 3.0_f32, 2.0_f32 / 3.0_f32] {
                        let gx = crop_rect.left() + crop_rect.width() * frac;
                        let gy = crop_rect.top() + crop_rect.height() * frac;
                        ui.painter().line_segment(
                            [Pos2::new(gx, crop_rect.top()), Pos2::new(gx, crop_rect.bottom())],
                            Stroke::new(1.0_f32, grid_col),
                        );
                        ui.painter().line_segment(
                            [Pos2::new(crop_rect.left(), gy), Pos2::new(crop_rect.right(), gy)],
                            Stroke::new(1.0_f32, grid_col),
                        );
                    }

                    // 4. Crisp white active frame border + subtle corner ticks
                    ui.painter().rect_stroke(
                        crop_rect,
                        CornerRadius::same(4),
                        Stroke::new(2.0_f32, Color32::WHITE),
                        StrokeKind::Inside,
                    );

                    // Tiny aspect pill top-left of crop window
                    let ratio_lbl = if mon_ar >= 1.0 { "16:9" } else { "9:16" };
                    let b = Rect::from_min_size(crop_rect.left_top() + Vec2::splat(8.0), Vec2::new(38.0, 20.0));
                    ui.painter().rect_filled(b, CornerRadius::same(10), Color32::from_rgba_unmultiplied(0, 0, 0, 165));
                    ui.painter().text(b.center(), egui::Align2::CENTER_CENTER, ratio_lbl, fonts::semibold(10.0), Color32::WHITE);

                    if editor.preview_loading {
                        ui.painter().text(
                            Pos2::new(stage_rect.right() - 16.0, stage_rect.bottom() - 14.0),
                            egui::Align2::RIGHT_BOTTOM,
                            "Loading HD preview…",
                            fonts::regular(11.0),
                            p.label_3,
                        );
                    }

                    ui.add_space(14.0);

                    // Bottom controls: quick align + Zoom slider + Reset + Cancel / Apply
                    ui.horizontal(|ui| {
                        // Quick horizontal or vertical snap buttons depending on dominant slack
                        if img_ar > mon_ar {
                            if widgets::neutral_pill(ui, p, "Left", None).clicked() {
                                editor.crop.pan_x = -1.0;
                            }
                            if widgets::neutral_pill(ui, p, "Center", None).clicked() {
                                editor.crop.pan_x = 0.0;
                            }
                            if widgets::neutral_pill(ui, p, "Right", None).clicked() {
                                editor.crop.pan_x = 1.0;
                            }
                        } else {
                            if widgets::neutral_pill(ui, p, "Top", None).clicked() {
                                editor.crop.pan_y = -1.0;
                            }
                            if widgets::neutral_pill(ui, p, "Center", None).clicked() {
                                editor.crop.pan_y = 0.0;
                            }
                            if widgets::neutral_pill(ui, p, "Bottom", None).clicked() {
                                editor.crop.pan_y = 1.0;
                            }
                        }

                        ui.add_space(12.0);
                        ui.label(
                            RichText::new(format!("{:.2}×", editor.crop.zoom))
                                .font(fonts::semibold(12.0))
                                .color(p.label_2),
                        );
                        ui.add(egui::Slider::new(&mut editor.crop.zoom, 1.0..=3.0).show_value(false));

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if widgets::solid_pill(ui, p, "Apply", Some(Icon::Check)).clicked() {
                                apply_now = true;
                            }
                            if widgets::neutral_pill(ui, p, "Reset", None).clicked() {
                                editor.crop = CropState::default();
                            }
                            if widgets::neutral_pill(ui, p, "Cancel", None).clicked() {
                                close_without_apply = true;
                            }
                        });
                    });
                });
        });

    if apply_now {
        let crop_to_save = editor.crop.clamped();
        app.commit_crop(ctx, editor.mon_id, editor.wp_id, crop_to_save);
    } else if !close_without_apply {
        app.crop_editor = Some(editor);
    }
}
