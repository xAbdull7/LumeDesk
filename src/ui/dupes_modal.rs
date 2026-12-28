use crate::app::LumeDeskApp;
use crate::fonts;
use crate::theme::Palette;
use crate::ui::widgets::{self, Icon};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Rect, RichText, Sense, Stroke, Vec2,
};

fn fmt_bytes(b: u64) -> String {
    if b >= 1_048_576 {
        format!("{:.1} MB", b as f64 / 1_048_576.0)
    } else if b >= 1024 {
        format!("{} KB", b / 1024)
    } else {
        format!("{b} B")
    }
}

pub fn render(app: &mut LumeDeskApp, ctx: &egui::Context, screen: Rect, p: Palette) {
    egui::Area::new(egui::Id::new("dupes_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(screen.left_top())
        .show(ctx, |ui| {
            let (rect, resp) = ui.allocate_exact_size(screen.size(), Sense::click());
            let scrim = Color32::from_rgba_unmultiplied(0, 0, 0, if p.dark_t > 0.5 { 160 } else { 90 });
            ui.painter().rect_filled(rect, CornerRadius::same(0), scrim);
            if resp.clicked() {
                app.dupes_open = false;
            }
        });

    let modal_w = (screen.width() - 64.0).clamp(520.0, 740.0);
    let modal_h = (screen.height() - 80.0).clamp(380.0, 620.0);

    let mut recycle_id: Option<usize> = None;

    egui::Area::new(egui::Id::new("dupes_modal"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            Frame::new()
                .fill(p.surface)
                .corner_radius(CornerRadius::same(18))
                .stroke(Stroke::new(1.0_f32, p.separator_strong))
                .inner_margin(Margin::same(22))
                .show(ui, |ui| {
                    let inner_w = modal_w - 44.0;
                    ui.set_width(inner_w);
                    ui.set_max_height(modal_h - 44.0);

                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.5;
                            ui.label(RichText::new("Duplicate Finder").font(fonts::bold(17.5)).color(p.label));
                            ui.label(
                                RichText::new("Checks exact file hashes and visual similarity (moves safely to Recycle Bin)")
                                    .font(fonts::regular(11.5))
                                    .color(p.label_3),
                            );
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if widgets::icon_button(ui, p, Icon::Close, "Close (Esc)", false).clicked() {
                                app.dupes_open = false;
                            }
                        });
                    });

                    ui.add_space(12.0);

                    if app.dupes_scanning {
                        Frame::new()
                            .fill(p.surface_elevated)
                            .corner_radius(CornerRadius::same(14))
                            .stroke(Stroke::new(1.0_f32, p.separator))
                            .inner_margin(Margin::symmetric(20, 36))
                            .show(ui, |ui| {
                                ui.set_width(inner_w - 40.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new("Scanning library for exact and visually similar duplicates…")
                                            .font(fonts::semibold(13.0))
                                            .color(p.label_2),
                                    );
                                });
                            });
                    } else if app.duplicate_groups.is_empty() {
                        Frame::new()
                            .fill(p.surface_elevated)
                            .corner_radius(CornerRadius::same(14))
                            .stroke(Stroke::new(1.0_f32, p.separator))
                            .inner_margin(Margin::symmetric(20, 36))
                            .show(ui, |ui| {
                                ui.set_width(inner_w - 40.0);
                                ui.vertical_centered(|ui| {
                                    ui.label(
                                        RichText::new("No duplicates found")
                                            .font(fonts::semibold(14.0))
                                            .color(p.label),
                                    );
                                    ui.add_space(4.0);
                                    ui.label(
                                        RichText::new("Your wallpaper library looks completely clean.")
                                            .font(fonts::regular(12.0))
                                            .color(p.label_3),
                                    );
                                });
                            });
                    } else {
                        let groups_snap = app.duplicate_groups.clone();
                        egui::ScrollArea::vertical()
                            .id_salt("dupes_scroll")
                            .max_height(modal_h - 140.0)
                            .show(ui, |ui| {
                                for (gi, g) in groups_snap.iter().enumerate() {
                                    Frame::new()
                                        .fill(p.surface_elevated)
                                        .corner_radius(CornerRadius::same(13))
                                        .stroke(Stroke::new(1.0_f32, p.separator))
                                        .inner_margin(Margin::same(12))
                                        .show(ui, |ui| {
                                            ui.set_width(inner_w - 28.0);
                                            ui.label(
                                                RichText::new(format!("Group {} · {}", gi + 1, g.reason))
                                                    .font(fonts::semibold(11.5))
                                                    .color(p.label_3),
                                            );
                                            ui.add_space(8.0);
                                            for (idx, &wp_id) in g.wp_ids.iter().enumerate() {
                                                app.ensure_thumbnail(wp_id);
                                                let Some(wp) = app.wallpaper_by_id(wp_id).cloned() else {
                                                    continue;
                                                };
                                                ui.horizontal(|ui| {
                                                    let (tr, _) = ui.allocate_exact_size(
                                                        Vec2::new(64.0, 42.0),
                                                        Sense::hover(),
                                                    );
                                                    if let Some(tex) = app.textures.get(&wp_id) {
                                                        egui::Image::new(tex)
                                                            .corner_radius(CornerRadius::same(6))
                                                            .paint_at(ui, tr);
                                                    } else {
                                                        ui.painter().rect_filled(
                                                            tr,
                                                            CornerRadius::same(6),
                                                            p.track,
                                                        );
                                                    }
                                                    ui.vertical(|ui| {
                                                        ui.spacing_mut().item_spacing.y = 1.0;
                                                        ui.label(
                                                            RichText::new(&wp.title)
                                                                .font(fonts::semibold(12.0))
                                                                .color(p.label),
                                                        );
                                                        ui.label(
                                                            RichText::new(format!(
                                                                "{} · {}",
                                                                wp.resolution_label(),
                                                                fmt_bytes(wp.file_size)
                                                            ))
                                                            .font(fonts::regular(11.0))
                                                            .color(p.label_3),
                                                        );
                                                    });
                                                    ui.with_layout(
                                                        Layout::right_to_left(Align::Center),
                                                        |ui| {
                                                            if idx == 0 {
                                                                Frame::new()
                                                                    .fill(p.solid_bg)
                                                                    .corner_radius(CornerRadius::same(99))
                                                                    .inner_margin(Margin::symmetric(10, 3))
                                                                    .show(ui, |ui| {
                                                                        ui.label(
                                                                            RichText::new("KEEP")
                                                                                .font(fonts::bold(10.0))
                                                                                .color(p.on_solid),
                                                                        );
                                                                    });
                                                            } else if widgets::neutral_pill(
                                                                ui,
                                                                p,
                                                                "Recycle",
                                                                None,
                                                            )
                                                            .clicked()
                                                            {
                                                                recycle_id = Some(wp_id);
                                                            }
                                                        },
                                                    );
                                                });
                                                if idx + 1 < g.wp_ids.len() {
                                                    ui.add_space(6.0);
                                                }
                                            }
                                        });
                                    ui.add_space(8.0);
                                }
                            });
                    }
                });
        });

    if let Some(id) = recycle_id {
        app.recycle_duplicate(ctx, id);
    }
}
