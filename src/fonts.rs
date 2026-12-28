use eframe::egui::{self, FontData, FontDefinitions, FontFamily, FontId};
use std::fs;
use std::sync::Arc;

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semibold".into()))
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn regular(size: f32) -> FontId {
    FontId::proportional(size)
}

/// Loads Windows native Segoe UI weights directly from C:\Windows\Fonts (zero bundle bloat).
/// Falls back cleanly to egui defaults if any file is absent.
pub fn install_system_fonts(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();

    let reg = load_font_file(r"C:\Windows\Fonts\segoeui.ttf");
    let semi = load_font_file(r"C:\Windows\Fonts\seguisb.ttf");
    let bold_data = load_font_file(r"C:\Windows\Fonts\segoeuib.ttf");

    if let Some(data) = reg {
        defs.font_data.insert("segoe_regular".into(), Arc::new(data));
        defs.families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe_regular".into());
    }

    if let Some(data) = semi {
        defs.font_data.insert("segoe_semibold".into(), Arc::new(data));
        let mut chain = vec!["segoe_semibold".to_string()];
        if defs.font_data.contains_key("segoe_regular") {
            chain.push("segoe_regular".to_string());
        }
        defs.families.insert(FontFamily::Name("semibold".into()), chain);
    } else {
        defs.families.insert(
            FontFamily::Name("semibold".into()),
            defs.families
                .get(&FontFamily::Proportional)
                .cloned()
                .unwrap_or_default(),
        );
    }

    if let Some(data) = bold_data {
        defs.font_data.insert("segoe_bold".into(), Arc::new(data));
        let mut chain = vec!["segoe_bold".to_string()];
        if defs.font_data.contains_key("segoe_semibold") {
            chain.push("segoe_semibold".to_string());
        }
        defs.families.insert(FontFamily::Name("bold".into()), chain);
    } else {
        defs.families.insert(
            FontFamily::Name("bold".into()),
            defs.families
                .get(&FontFamily::Name("semibold".into()))
                .cloned()
                .unwrap_or_default(),
        );
    }

    ctx.set_fonts(defs);
}

fn load_font_file(path: &str) -> Option<FontData> {
    let bytes = fs::read(path).ok()?;
    Some(FontData::from_owned(bytes))
}
