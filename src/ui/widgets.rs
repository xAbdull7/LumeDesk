use crate::fonts;
use crate::models::ThemeMode;
use crate::theme::Palette;
use eframe::egui::{
    self, Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Response, Sense, Stroke, StrokeKind,
    TextureHandle, Vec2,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Sun,
    Moon,
    Shuffle,
    Prev,
    Next,
    Gear,
    Compact,
    Expand,
    Close,
    Heart(bool),
    Folder,
    Plus,
    Trash,
    Check,
    Crop,
}

pub fn draw_icon(
    painter: &Painter,
    center: Pos2,
    size: f32,
    color: Color32,
    bg: Color32,
    icon: Icon,
) {
    let r = size * 0.5;
    let stroke = Stroke::new(1.4_f32, color);

    match icon {
        Icon::Sun => {
            painter.circle_filled(center, r * 0.42, color);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::TAU / 8.0;
                let p0 = center + Vec2::new(a.cos(), a.sin()) * (r * 0.65);
                let p1 = center + Vec2::new(a.cos(), a.sin()) * (r * 0.94);
                painter.line_segment([p0, p1], Stroke::new(1.3_f32, color));
            }
        }
        Icon::Moon => {
            let rad = r * 0.72;
            painter.circle_filled(center, rad, color);
            painter.circle_filled(center + Vec2::new(rad * 0.44, -rad * 0.30), rad * 0.80, bg);
        }
        Icon::Shuffle => {
            let l = center.x - r * 0.80;
            let ri = center.x + r * 0.80;
            let t = center.y - r * 0.42;
            let b = center.y + r * 0.42;
            painter.line_segment([Pos2::new(l, b), Pos2::new(center.x - r * 0.14, b)], stroke);
            painter.line_segment([Pos2::new(center.x - r * 0.14, b), Pos2::new(center.x + r * 0.22, t)], stroke);
            painter.line_segment([Pos2::new(center.x + r * 0.22, t), Pos2::new(ri, t)], stroke);
            painter.line_segment([Pos2::new(l, t), Pos2::new(center.x - r * 0.14, t)], stroke);
            painter.line_segment([Pos2::new(center.x + r * 0.22, b), Pos2::new(ri, b)], stroke);
            painter.line_segment([Pos2::new(ri - r * 0.26, t - r * 0.26), Pos2::new(ri, t)], stroke);
            painter.line_segment([Pos2::new(ri - r * 0.26, t + r * 0.26), Pos2::new(ri, t)], stroke);
            painter.line_segment([Pos2::new(ri - r * 0.26, b - r * 0.26), Pos2::new(ri, b)], stroke);
            painter.line_segment([Pos2::new(ri - r * 0.26, b + r * 0.26), Pos2::new(ri, b)], stroke);
        }
        Icon::Prev => {
            let tip = center + Vec2::new(-r * 0.30, 0.0);
            painter.line_segment([tip, center + Vec2::new(r * 0.26, -r * 0.54)], stroke);
            painter.line_segment([tip, center + Vec2::new(r * 0.26, r * 0.54)], stroke);
        }
        Icon::Next => {
            let tip = center + Vec2::new(r * 0.30, 0.0);
            painter.line_segment([tip, center + Vec2::new(-r * 0.26, -r * 0.54)], stroke);
            painter.line_segment([tip, center + Vec2::new(-r * 0.26, r * 0.54)], stroke);
        }
        Icon::Gear => {
            painter.circle_stroke(center, r * 0.42, stroke);
            for i in 0..8 {
                let a = (i as f32) * std::f32::consts::TAU / 8.0;
                let p0 = center + Vec2::new(a.cos(), a.sin()) * (r * 0.62);
                let p1 = center + Vec2::new(a.cos(), a.sin()) * (r * 0.88);
                painter.line_segment([p0, p1], stroke);
            }
        }
        Icon::Compact => {
            let outer = Rect::from_center_size(center, Vec2::splat(size * 0.82));
            painter.rect_stroke(outer, CornerRadius::same(3), stroke, StrokeKind::Inside);
            let inner = Rect::from_min_max(
                outer.left_top() + Vec2::new(2.0, 2.0),
                outer.center() + Vec2::new(1.0, 1.0),
            );
            painter.rect_filled(inner, CornerRadius::same(1), color);
        }
        Icon::Expand => {
            let outer = Rect::from_center_size(center, Vec2::splat(size * 0.82));
            painter.rect_stroke(outer, CornerRadius::same(3), stroke, StrokeKind::Inside);
            painter.line_segment(
                [
                    outer.left_bottom() + Vec2::new(3.0, -3.0),
                    outer.right_top() + Vec2::new(-3.0, 3.0),
                ],
                stroke,
            );
        }
        Icon::Close => {
            let d = r * 0.52;
            painter.line_segment([center + Vec2::new(-d, -d), center + Vec2::new(d, d)], stroke);
            painter.line_segment([center + Vec2::new(d, -d), center + Vec2::new(-d, d)], stroke);
        }
        Icon::Heart(filled) => {
            let cl = center + Vec2::new(-r * 0.32, -r * 0.22);
            let cr = center + Vec2::new(r * 0.32, -r * 0.22);
            let tip = center + Vec2::new(0.0, r * 0.68);
            if filled {
                painter.circle_filled(cl, r * 0.38, color);
                painter.circle_filled(cr, r * 0.38, color);
                painter.add(egui::Shape::convex_polygon(
                    vec![
                        center + Vec2::new(-r * 0.66, -r * 0.04),
                        center + Vec2::new(r * 0.66, -r * 0.04),
                        tip,
                    ],
                    color,
                    Stroke::NONE,
                ));
            } else {
                painter.circle_stroke(cl, r * 0.34, stroke);
                painter.circle_stroke(cr, r * 0.34, stroke);
                painter.line_segment([center + Vec2::new(-r * 0.62, r * 0.04), tip], stroke);
                painter.line_segment([center + Vec2::new(r * 0.62, r * 0.04), tip], stroke);
            }
        }
        Icon::Folder => {
            let body = Rect::from_min_max(
                center + Vec2::new(-r * 0.82, -r * 0.28),
                center + Vec2::new(r * 0.82, r * 0.62),
            );
            painter.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line_segment(
                [center + Vec2::new(-r * 0.82, -r * 0.28), center + Vec2::new(-r * 0.82, -r * 0.60)],
                stroke,
            );
            painter.line_segment(
                [center + Vec2::new(-r * 0.82, -r * 0.60), center + Vec2::new(-r * 0.14, -r * 0.60)],
                stroke,
            );
            painter.line_segment(
                [center + Vec2::new(-r * 0.14, -r * 0.60), center + Vec2::new(r * 0.12, -r * 0.28)],
                stroke,
            );
        }
        Icon::Plus => {
            let d = r * 0.66;
            painter.line_segment([center + Vec2::new(-d, 0.0), center + Vec2::new(d, 0.0)], stroke);
            painter.line_segment([center + Vec2::new(0.0, -d), center + Vec2::new(0.0, d)], stroke);
        }
        Icon::Trash => {
            painter.line_segment(
                [center + Vec2::new(-r * 0.66, -r * 0.44), center + Vec2::new(r * 0.66, -r * 0.44)],
                stroke,
            );
            let body = Rect::from_min_max(
                center + Vec2::new(-r * 0.48, -r * 0.42),
                center + Vec2::new(r * 0.48, r * 0.72),
            );
            painter.rect_stroke(body, CornerRadius::same(2), stroke, StrokeKind::Inside);
            painter.line_segment(
                [center + Vec2::new(-r * 0.22, -r * 0.68), center + Vec2::new(r * 0.22, -r * 0.68)],
                stroke,
            );
        }
        Icon::Check => {
            painter.line_segment(
                [center + Vec2::new(-r * 0.56, r * 0.02), center + Vec2::new(-r * 0.12, r * 0.48)],
                Stroke::new(1.8_f32, color),
            );
            painter.line_segment(
                [center + Vec2::new(-r * 0.12, r * 0.48), center + Vec2::new(r * 0.62, -r * 0.44)],
                Stroke::new(1.8_f32, color),
            );
        }
        Icon::Crop => {
            let s = r * 0.68;
            // Top-left L bracket
            painter.line_segment([center + Vec2::new(-s, -s * 0.35), center + Vec2::new(-s, -s)], stroke);
            painter.line_segment([center + Vec2::new(-s, -s), center + Vec2::new(-s * 0.35, -s)], stroke);
            // Bottom-right L bracket
            painter.line_segment([center + Vec2::new(s, s * 0.35), center + Vec2::new(s, s)], stroke);
            painter.line_segment([center + Vec2::new(s, s), center + Vec2::new(s * 0.35, s)], stroke);
            // Subtle inner frame corners
            let inner = Rect::from_center_size(center, Vec2::splat(s * 0.9));
            painter.rect_stroke(inner, CornerRadius::same(1), Stroke::new(1.0_f32, color), StrokeKind::Inside);
        }
    }
}

/// Renders a true pixel-smoothed Gaussian drop shadow via 9-slice UV mapping.
/// Zero banding, zero stepped rings — pure Apple hardware product-shot grounding.
pub fn paint_soft_shadow(
    painter: &Painter,
    shadow_tex: &TextureHandle,
    rect: Rect,
    spread: f32,
    offset_y: f32,
    alpha: u8,
) {
    let target = rect.translate(Vec2::new(0.0, offset_y)).expand(spread);
    let corner = spread * 1.15;
    let cx = corner.min(target.width() * 0.45);
    let cy = corner.min(target.height() * 0.45);

    let xs = [target.left(), target.left() + cx, target.right() - cx, target.right()];
    let ys = [target.top(), target.top() + cy, target.bottom() - cy, target.bottom()];
    let us = [0.0_f32, 0.36_f32, 0.64_f32, 1.0_f32];
    let vs = [0.0_f32, 0.36_f32, 0.64_f32, 1.0_f32];
    let tint = Color32::from_rgba_unmultiplied(255, 255, 255, alpha);

    let mut mesh = Mesh::with_texture(shadow_tex.id());
    for iy in 0..4 {
        for ix in 0..4 {
            mesh.vertices.push(egui::epaint::Vertex {
                pos: Pos2::new(xs[ix], ys[iy]),
                uv: Pos2::new(us[ix], vs[iy]),
                color: tint,
            });
        }
    }
    for iy in 0..3 {
        for ix in 0..3 {
            let i0 = (iy * 4 + ix) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + 4;
            let i3 = i2 + 1;
            mesh.add_triangle(i0, i1, i3);
            mesh.add_triangle(i0, i3, i2);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Minimal icon button meeting Apple's 28x28 desktop hit-target floor.
pub fn icon_button(
    ui: &mut egui::Ui,
    p: Palette,
    icon: Icon,
    tooltip: &str,
    active: bool,
) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::click());
    let bg = if active {
        p.track
    } else if resp.hovered() {
        p.hover
    } else {
        Color32::TRANSPARENT
    };
    let fg = if active || resp.hovered() {
        p.label
    } else {
        p.label_2
    };
    if bg != Color32::TRANSPARENT {
        ui.painter().rect_filled(rect, CornerRadius::same(8), bg);
    }
    draw_icon(ui.painter(), rect.center(), 13.5, fg, p.bg, icon);
    resp.on_hover_text(tooltip)
        .on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn neutral_pill(ui: &mut egui::Ui, p: Palette, label: &str, icon: Option<Icon>) -> Response {
    pill(ui, p, label, icon, false)
}

pub fn solid_pill(ui: &mut egui::Ui, p: Palette, label: &str, icon: Option<Icon>) -> Response {
    pill(ui, p, label, icon, true)
}

fn pill(
    ui: &mut egui::Ui,
    p: Palette,
    label: &str,
    icon: Option<Icon>,
    solid: bool,
) -> Response {
    let fg = if solid { p.on_solid } else { p.label };
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), fonts::semibold(12.0), fg);
    let icon_w = if icon.is_some() { 18.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(galley.size().x + icon_w + 24.0, 30.0), Sense::click());

    let (fill, stroke) = if solid {
        let f = if resp.hovered() {
            crate::theme::lerp_color(p.solid_bg, p.label_2, 0.16)
        } else {
            p.solid_bg
        };
        (f, Stroke::NONE)
    } else {
        let f = if resp.hovered() { p.hover } else { p.track };
        (f, Stroke::new(1.0_f32, p.separator))
    };

    ui.painter()
        .rect_filled(rect, CornerRadius::same(15), fill);
    if stroke != Stroke::NONE {
        ui.painter()
            .rect_stroke(rect, CornerRadius::same(15), stroke, StrokeKind::Inside);
    }

    let mut x = rect.left() + 12.0;
    if let Some(ic) = icon {
        draw_icon(ui.painter(), Pos2::new(x + 6.0, rect.center().y), 12.0, fg, fill, ic);
        x += icon_w;
    }
    ui.painter().galley(
        Pos2::new(x, rect.center().y - galley.size().y * 0.5),
        galley,
        fg,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Exact apple-style.css segmented control with smooth sliding thumb.
pub fn segmented_control(
    ui: &mut egui::Ui,
    p: Palette,
    labels: &[&str],
    thumb_pos: f32,
    selected_idx: usize,
    seg_w: f32,
    height: f32,
) -> Option<usize> {
    let pad = 3.0_f32;
    let total_w = seg_w * labels.len() as f32 + pad * 2.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(total_w, height), Sense::hover());

    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), p.track);

    let clamped = thumb_pos.clamp(0.0, (labels.len().saturating_sub(1)) as f32);
    let thumb_rect = Rect::from_min_size(
        Pos2::new(rect.left() + pad + clamped * seg_w, rect.top() + pad),
        Vec2::new(seg_w, height - pad * 2.0),
    );
    // Tiny subtle Apple elevation shadow under selected segment in Light mode
    if p.dark_t < 0.7 {
        let a = ((1.0 - p.dark_t) * 28.0) as u8;
        ui.painter().rect_filled(
            thumb_rect.translate(Vec2::new(0.0, 1.0)),
            CornerRadius::same(7),
            Color32::from_rgba_unmultiplied(0, 0, 0, a),
        );
    }
    ui.painter()
        .rect_filled(thumb_rect, CornerRadius::same(7), p.seg_selected);

    let mut clicked = None;
    for (i, label) in labels.iter().enumerate() {
        let seg_rect = Rect::from_min_size(
            Pos2::new(rect.left() + pad + i as f32 * seg_w, rect.top() + pad),
            Vec2::new(seg_w, height - pad * 2.0),
        );
        let resp = ui.interact(seg_rect, ui.id().with(("seg_opt", labels[0], i)), Sense::click());
        let is_sel = i == selected_idx;
        let fg = if is_sel {
            if p.dark_t >= 0.5 {
                Color32::WHITE
            } else {
                Color32::BLACK
            }
        } else if resp.hovered() {
            p.label
        } else {
            p.label_2
        };
        ui.painter().text(
            seg_rect.center(),
            egui::Align2::CENTER_CENTER,
            *label,
            if is_sel {
                fonts::semibold(12.5)
            } else {
                fonts::regular(12.5)
            },
            fg,
        );
        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
            clicked = Some(i);
        }
    }
    clicked
}

/// Quiet monochrome Light / Dark segmented switcher.
pub fn appearance_switch(
    ui: &mut egui::Ui,
    p: Palette,
    current: ThemeMode,
    dark_t: f32,
    width: f32,
) -> Option<ThemeMode> {
    let h = 36.0_f32;
    let pad = 3.0_f32;
    let half = ((width - pad * 2.0) * 0.5).max(70.0);
    let total_w = half * 2.0 + pad * 2.0;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(total_w, h), Sense::click());

    ui.painter()
        .rect_filled(rect, CornerRadius::same(10), p.track);

    let tx = egui::lerp((rect.left() + pad)..=(rect.left() + pad + half), dark_t);
    let thumb = Rect::from_min_size(Pos2::new(tx, rect.top() + pad), Vec2::new(half, h - pad * 2.0));
    if p.dark_t < 0.7 {
        let a = ((1.0 - p.dark_t) * 28.0) as u8;
        ui.painter().rect_filled(
            thumb.translate(Vec2::new(0.0, 1.0)),
            CornerRadius::same(7),
            Color32::from_rgba_unmultiplied(0, 0, 0, a),
        );
    }
    ui.painter()
        .rect_filled(thumb, CornerRadius::same(7), p.seg_selected);

    let light_c = Pos2::new(rect.left() + pad + half * 0.5, rect.center().y);
    let dark_c = Pos2::new(rect.left() + pad + half * 1.5, rect.center().y);

    let l_fg = if dark_t < 0.5 { Color32::BLACK } else { p.label_2 };
    let d_fg = if dark_t >= 0.5 { Color32::WHITE } else { p.label_2 };

    draw_icon(
        ui.painter(),
        light_c + Vec2::new(-22.0, 0.0),
        12.5,
        l_fg,
        if dark_t < 0.5 { p.seg_selected } else { p.track },
        Icon::Sun,
    );
    ui.painter().text(
        light_c + Vec2::new(8.0, 0.0),
        egui::Align2::CENTER_CENTER,
        "Light",
        if dark_t < 0.5 { fonts::semibold(12.5) } else { fonts::regular(12.5) },
        l_fg,
    );

    draw_icon(
        ui.painter(),
        dark_c + Vec2::new(-20.0, 0.0),
        12.5,
        d_fg,
        if dark_t >= 0.5 { p.seg_selected } else { p.track },
        Icon::Moon,
    );
    ui.painter().text(
        dark_c + Vec2::new(9.0, 0.0),
        egui::Align2::CENTER_CENTER,
        "Dark",
        if dark_t >= 0.5 { fonts::semibold(12.5) } else { fonts::regular(12.5) },
        d_fg,
    );

    let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
    if resp.clicked() {
        let mode = resp
            .interact_pointer_pos()
            .map(|pos| if pos.x < rect.center().x { ThemeMode::Light } else { ThemeMode::Dark })
            .unwrap_or(current.flipped());
        Some(if mode == current { current.flipped() } else { mode })
    } else {
        None
    }
}

pub fn toggle_switch(ui: &mut egui::Ui, p: Palette, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(40.0, 22.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_responsive(resp.id, *on);
    let track = crate::theme::lerp_color(p.track, p.solid_bg, t);
    ui.painter()
        .rect_filled(rect, CornerRadius::same(11), track);
    let knob_x = egui::lerp((rect.left() + 11.0)..=(rect.right() - 11.0), t);
    let knob_col = crate::theme::lerp_color(Color32::WHITE, p.on_solid, t);
    ui.painter()
        .circle_filled(Pos2::new(knob_x, rect.center().y), 8.2, knob_col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
