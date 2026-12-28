use crate::app::LumeDeskApp;
use crate::crop;
use crate::fonts;
use crate::models::ThemeMode;
use crate::theme::Palette;
use crate::ui::widgets::{self, Icon};
use eframe::egui::{
    self, Align, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, Vec2,
};

pub fn render(app: &mut LumeDeskApp, ctx: &egui::Context, ui: &mut egui::Ui, p: Palette) {
    ui.horizontal_wrapped(|ui| {
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.label(RichText::new("Looks").font(fonts::semibold(18.0)).color(p.label));
            ui.label(
                RichText::new("Switch appearance and both displays together in one click.")
                    .font(fonts::regular(12.5))
                    .color(p.label_2),
            );
        });

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if widgets::solid_pill(ui, p, "Save Desk", Some(Icon::Plus)).clicked() {
                app.save_current_look(ctx);
            }
            if widgets::neutral_pill(ui, p, "Suggest Pair", Some(Icon::Shuffle)).clicked() {
                app.suggest_pair_look(ctx);
            }
            Frame::new()
                .fill(p.track)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(10, 5))
                .show(ui, |ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.new_look_name)
                            .hint_text("Name current desk...")
                            .text_color(p.label)
                            .frame(false)
                            .desired_width(155.0),
                    );
                });
        });
    });

    ui.add_space(18.0);

    let looks_snap = app.looks.clone();
    if looks_snap.is_empty() {
        Frame::new()
            .fill(p.surface)
            .corner_radius(CornerRadius::same(16))
            .stroke(Stroke::new(1.0_f32, p.separator))
            .inner_margin(Margin::symmetric(24, 42))
            .show(ui, |ui| {
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("No saved Looks yet").font(fonts::semibold(14.5)).color(p.label));
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Save your current displays, or let LumeDesk suggest a matching pair.")
                            .font(fonts::regular(12.5))
                            .color(p.label_3),
                    );
                    ui.add_space(14.0);
                    ui.horizontal(|ui| {
                        let cw = 260.0_f32;
                        let pad = ((ui.available_width() - cw) * 0.5).max(0.0);
                        ui.add_space(pad);
                        if widgets::solid_pill(ui, p, "Suggest Pair", Some(Icon::Shuffle)).clicked() {
                            app.suggest_pair_look(ctx);
                        }
                        if widgets::neutral_pill(ui, p, "Save Desk", Some(Icon::Plus)).clicked() {
                            app.save_current_look(ctx);
                        }
                    });
                });
            });
        return;
    }

    let avail = ui.available_width().max(300.0);
    let cols = if avail >= 740.0 { 2 } else { 1 };
    let gap = 16.0_f32;
    let card_w = ((avail - gap * (cols - 1) as f32) / cols as f32).max(240.0);

    for chunk in looks_snap.chunks(cols) {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for look in chunk {
                app.ensure_thumbnail(look.main_wp_id);
                app.ensure_thumbnail(look.vertical_wp_id);
                let active = app.is_look_active(look);
                let card_h = 200.0_f32;
                let (card_rect, resp) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::click());

                ui.painter().rect_filled(card_rect, CornerRadius::same(16), p.surface);

                let stage_rect = Rect::from_min_size(
                    card_rect.left_top() + Vec2::new(14.0, 14.0),
                    Vec2::new(card_w - 28.0, 122.0),
                );
                let stage_bg = match look.mode {
                    ThemeMode::Dark => Color32::from_rgb(10, 10, 12),
                    ThemeMode::Light => Color32::from_rgb(242, 242, 247),
                };
                ui.painter().rect_filled(stage_rect, CornerRadius::same(12), stage_bg);

                let main_w = (stage_rect.width() * 0.44).min(156.0);
                let main_h = main_w * 9.0 / 16.0;
                let vert_h = (main_h + 18.0).min(stage_rect.height() - 24.0);
                let vert_w = vert_h * 9.0 / 16.0;
                let sx = stage_rect.center().x - (main_w + 14.0 + vert_w) * 0.5;
                let base_y = stage_rect.bottom() - 14.0;

                let m_rect = Rect::from_min_size(Pos2::new(sx, base_y - main_h), Vec2::new(main_w, main_h));
                let v_rect = Rect::from_min_size(Pos2::new(sx + main_w + 14.0, base_y - vert_h), Vec2::new(vert_w, vert_h));

                let bezel = Color32::from_rgb(16, 16, 20);
                ui.painter().rect_filled(m_rect.expand(3.0), CornerRadius::same(6), bezel);
                ui.painter().rect_filled(v_rect.expand(3.0), CornerRadius::same(6), bezel);
                if let Some(tex) = app.textures.get(&look.main_wp_id) {
                    let (iw, ih) = app.wallpaper_by_id(look.main_wp_id).map(|w| (w.width, w.height)).unwrap_or((16, 9));
                    let uv = crop::compute_uv(iw, ih, 16, 9, app.crop_for(0, look.main_wp_id));
                    egui::Image::new(tex).uv(uv).corner_radius(CornerRadius::same(4)).paint_at(ui, m_rect);
                }
                if let Some(tex) = app.textures.get(&look.vertical_wp_id) {
                    let (iw, ih) = app.wallpaper_by_id(look.vertical_wp_id).map(|w| (w.width, w.height)).unwrap_or((9, 16));
                    let uv = crop::compute_uv(iw, ih, 9, 16, app.crop_for(1, look.vertical_wp_id));
                    egui::Image::new(tex).uv(uv).corner_radius(CornerRadius::same(4)).paint_at(ui, v_rect);
                }

                let pill_rect = Rect::from_min_size(
                    Pos2::new(stage_rect.right() - 64.0, stage_rect.top() + 8.0),
                    Vec2::new(56.0, 22.0),
                );
                let (pill_bg, pill_fg) = match look.mode {
                    ThemeMode::Dark => (Color32::from_rgba_unmultiplied(28, 28, 30, 220), Color32::WHITE),
                    ThemeMode::Light => (Color32::from_rgba_unmultiplied(255, 255, 255, 235), Color32::BLACK),
                };
                ui.painter().rect_filled(pill_rect, CornerRadius::same(11), pill_bg);
                widgets::draw_icon(
                    ui.painter(),
                    Pos2::new(pill_rect.left() + 12.0, pill_rect.center().y),
                    10.0,
                    pill_fg,
                    pill_bg,
                    if look.mode == ThemeMode::Light { Icon::Sun } else { Icon::Moon },
                );
                ui.painter().text(
                    Pos2::new(pill_rect.left() + 24.0, pill_rect.center().y),
                    egui::Align2::LEFT_CENTER,
                    look.mode.label(),
                    fonts::semibold(10.5),
                    pill_fg,
                );

                ui.painter().text(
                    Pos2::new(card_rect.left() + 16.0, stage_rect.bottom() + 21.0),
                    egui::Align2::LEFT_CENTER,
                    &look.name,
                    fonts::semibold(13.5),
                    p.label,
                );
                ui.painter().text(
                    Pos2::new(card_rect.left() + 16.0, stage_rect.bottom() + 40.0),
                    egui::Align2::LEFT_CENTER,
                    &look.caption,
                    fonts::regular(11.5),
                    p.label_3,
                );

                let mut deleted = false;
                if look.custom {
                    let del_rect = Rect::from_min_size(
                        Pos2::new(card_rect.right() - 40.0, stage_rect.bottom() + 17.0),
                        Vec2::splat(26.0),
                    );
                    let del_resp = ui.interact(del_rect, ui.id().with(("del_look_real", look.id)), Sense::click());
                    if del_resp.hovered() {
                        ui.painter().rect_filled(del_rect, CornerRadius::same(8), p.hover);
                    }
                    widgets::draw_icon(
                        ui.painter(),
                        del_rect.center(),
                        12.0,
                        if del_resp.hovered() { p.danger } else { p.label_3 },
                        p.surface,
                        Icon::Trash,
                    );
                    if del_resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        app.delete_look(ctx, look.id);
                        deleted = true;
                    }
                } else if active {
                    let act = Rect::from_min_size(
                        Pos2::new(card_rect.right() - 66.0, stage_rect.bottom() + 19.0),
                        Vec2::new(50.0, 22.0),
                    );
                    ui.painter().rect_filled(act, CornerRadius::same(11), p.solid_bg);
                    ui.painter().text(act.center(), egui::Align2::CENTER_CENTER, "Active", fonts::semibold(10.5), p.on_solid);
                }

                ui.painter().rect_stroke(
                    card_rect,
                    CornerRadius::same(16),
                    Stroke::new(
                        if active { 1.6_f32 } else { 1.0_f32 },
                        if active {
                            p.ring
                        } else if resp.hovered() {
                            p.separator_strong
                        } else {
                            p.separator
                        },
                    ),
                    StrokeKind::Inside,
                );

                if !deleted && resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    app.apply_look(ctx, look.id);
                }
            }
        });
        ui.add_space(gap);
    }
}
