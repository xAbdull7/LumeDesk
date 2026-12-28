use eframe::egui::{self, Color32, CornerRadius, Stroke, Visuals};

/// True Apple Neutral palette derived directly from apple-design-skill (tokens.md / apple-style.css).
/// Monochrome chrome keeps 100% of visual richness inside the wallpapers themselves.
#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark_t: f32, // 0.0 = Light (#F2F2F7), 1.0 = Dark (#000000)
    pub bg: Color32,
    pub surface: Color32,
    pub surface_elevated: Color32,
    pub track: Color32,
    pub seg_selected: Color32,
    pub hover: Color32,
    pub separator: Color32,
    pub separator_strong: Color32,
    pub label: Color32,
    pub label_2: Color32,
    pub label_3: Color32,
    pub on_solid: Color32,
    pub solid_bg: Color32,
    pub bezel: Color32,
    pub bezel_edge: Color32,
    pub ring: Color32,
    pub danger: Color32,
}

impl Palette {
    pub fn light() -> Self {
        Self {
            dark_t: 0.0,
            bg: Color32::from_rgb(242, 242, 247),                // #F2F2F7 systemGroupedBackground
            surface: Color32::from_rgb(255, 255, 255),           // #FFFFFF secondarySystemGroupedBackground
            surface_elevated: Color32::from_rgb(248, 248, 251),
            track: Color32::from_rgb(229, 229, 234),             // #E5E5EA systemGray5
            seg_selected: Color32::from_rgb(255, 255, 255),      // #FFFFFF
            hover: Color32::from_rgba_unmultiplied(60, 60, 67, 18),
            separator: Color32::from_rgba_unmultiplied(60, 60, 67, 34),
            separator_strong: Color32::from_rgba_unmultiplied(60, 60, 67, 68),
            label: Color32::from_rgb(0, 0, 0),                   // #000000 (18.8:1 on #F2F2F7)
            label_2: Color32::from_rgb(72, 72, 78),              // ~8.7:1 on white
            label_3: Color32::from_rgb(108, 108, 114),           // ~5.2:1 on white
            on_solid: Color32::from_rgb(255, 255, 255),
            solid_bg: Color32::from_rgb(28, 28, 30),             // #1C1C1E crisp ink
            bezel: Color32::from_rgb(24, 24, 28),
            bezel_edge: Color32::from_rgba_unmultiplied(255, 255, 255, 42),
            ring: Color32::from_rgb(28, 28, 30),
            danger: Color32::from_rgb(215, 51, 42),
        }
    }

    pub fn dark() -> Self {
        Self {
            dark_t: 1.0,
            bg: Color32::from_rgb(0, 0, 0),                      // #000000 systemGroupedBackground
            surface: Color32::from_rgb(28, 28, 30),              // #1C1C1E secondarySystemGroupedBackground
            surface_elevated: Color32::from_rgb(38, 38, 41),     // subtle elevated card
            track: Color32::from_rgb(38, 38, 42),                // #26262A segmented track
            seg_selected: Color32::from_rgb(99, 99, 102),        // #636366 apple-style.css exact
            hover: Color32::from_rgba_unmultiplied(235, 235, 245, 24),
            separator: Color32::from_rgba_unmultiplied(84, 84, 88, 105),
            separator_strong: Color32::from_rgba_unmultiplied(120, 120, 128, 145),
            label: Color32::from_rgb(255, 255, 255),             // #FFFFFF (17.2:1 on #1C1C1E)
            label_2: Color32::from_rgb(176, 176, 184),           // ~7.8:1 on #1C1C1E
            label_3: Color32::from_rgb(142, 142, 147),           // #8E8E93 systemGray (~5.1:1 on #1C1C1E)
            on_solid: Color32::from_rgb(0, 0, 0),
            solid_bg: Color32::from_rgb(245, 245, 247),
            bezel: Color32::from_rgb(12, 12, 14),
            bezel_edge: Color32::from_rgba_unmultiplied(255, 255, 255, 24),
            ring: Color32::from_rgb(255, 255, 255),
            danger: Color32::from_rgb(255, 69, 58),
        }
    }

    pub fn lerp_from(t: f32) -> Self {
        let t = t.clamp(0.0, 1.0);
        if t <= 0.001 {
            return Self::light();
        }
        if t >= 0.999 {
            return Self::dark();
        }
        let l = Self::light();
        let d = Self::dark();
        Self {
            dark_t: t,
            bg: lerp_color(l.bg, d.bg, t),
            surface: lerp_color(l.surface, d.surface, t),
            surface_elevated: lerp_color(l.surface_elevated, d.surface_elevated, t),
            track: lerp_color(l.track, d.track, t),
            seg_selected: lerp_color(l.seg_selected, d.seg_selected, t),
            hover: lerp_color(l.hover, d.hover, t),
            separator: lerp_color(l.separator, d.separator, t),
            separator_strong: lerp_color(l.separator_strong, d.separator_strong, t),
            label: lerp_color(l.label, d.label, t),
            label_2: lerp_color(l.label_2, d.label_2, t),
            label_3: lerp_color(l.label_3, d.label_3, t),
            on_solid: lerp_color(l.on_solid, d.on_solid, t),
            solid_bg: lerp_color(l.solid_bg, d.solid_bg, t),
            bezel: lerp_color(l.bezel, d.bezel, t),
            bezel_edge: lerp_color(l.bezel_edge, d.bezel_edge, t),
            ring: lerp_color(l.ring, d.ring, t),
            danger: lerp_color(l.danger, d.danger, t),
        }
    }
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Color32::from_rgba_unmultiplied(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
        (a.a() as f32 * inv + b.a() as f32 * t).round() as u8,
    )
}

pub fn apply_egui_visuals(ctx: &egui::Context, p: Palette) {
    let mut visuals = if p.dark_t >= 0.5 {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    // Never set override_text_color — it breaks inverted/selected contrast in ComboBox & buttons!
    visuals.override_text_color = None;
    visuals.panel_fill = p.bg;
    visuals.window_fill = p.surface;
    visuals.window_stroke = Stroke::new(1.0_f32, p.separator_strong);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.faint_bg_color = p.track;
    visuals.extreme_bg_color = p.track;
    visuals.hyperlink_color = p.label;
    // Crisp neutral selection pill so text stays 100% readable in both Dark & Light modes
    visuals.selection.bg_fill = p.seg_selected;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.label);
    visuals.popup_shadow = egui::Shadow {
        offset: [0, 8],
        blur: 20,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if p.dark_t >= 0.5 { 130 } else { 36 }),
    };

    visuals.widgets.noninteractive.bg_fill = p.surface;
    visuals.widgets.noninteractive.weak_bg_fill = p.surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.separator);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.label_2);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);

    visuals.widgets.inactive.bg_fill = p.track;
    visuals.widgets.inactive.weak_bg_fill = p.track;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.separator);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.label);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(9);

    visuals.widgets.hovered.bg_fill = p.surface_elevated;
    visuals.widgets.hovered.weak_bg_fill = p.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.separator_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.label);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(9);

    visuals.widgets.open.bg_fill = p.seg_selected;
    visuals.widgets.open.weak_bg_fill = p.seg_selected;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, p.separator_strong);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, p.label);
    visuals.widgets.open.corner_radius = CornerRadius::same(9);

    visuals.widgets.active.bg_fill = p.seg_selected;
    visuals.widgets.active.weak_bg_fill = p.seg_selected;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.ring);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.label);
    visuals.widgets.active.corner_radius = CornerRadius::same(9);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 8.0);
    style.spacing.button_padding = egui::vec2(12.0, 6.0);
    style.spacing.slider_width = 148.0;
    style.spacing.combo_width = 160.0;
    style.spacing.combo_height = 240.0;
    style.spacing.scroll.bar_width = 5.0;
    style.spacing.scroll.floating = true;
    ctx.set_style(style);
}
