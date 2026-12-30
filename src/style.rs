use std::fs;
use std::path::Path;

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow,
    Stroke, TextStyle, Visuals,
};

#[derive(Clone, Copy)]
pub struct MacPalette {
    pub sidebar_bg: Color32,
    pub canvas_bg: Color32,
    pub surface_bg: Color32,
    pub hover_bg: Color32,
    pub pill_selected_bg: Color32,
    pub hairline: Color32,
    pub accent: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub code_bg: Color32,
}

impl MacPalette {
    pub fn for_mode(dark: bool) -> Self {
        if dark {
            Self {
                sidebar_bg: Color32::from_rgb(19, 21, 34),
                canvas_bg: Color32::from_rgb(15, 17, 28),
                surface_bg: Color32::from_rgb(27, 31, 48),
                hover_bg: Color32::from_rgba_unmultiplied(255, 255, 255, 14),
                pill_selected_bg: Color32::from_rgba_unmultiplied(45, 212, 191, 44),
                hairline: Color32::from_rgb(38, 43, 64),
                accent: Color32::from_rgb(45, 212, 191),
                text_primary: Color32::from_rgb(236, 239, 250),
                text_secondary: Color32::from_rgb(144, 150, 174),
                code_bg: Color32::from_rgb(11, 13, 22),
            }
        } else {
            Self {
                sidebar_bg: Color32::from_rgb(244, 246, 251),
                canvas_bg: Color32::from_rgb(255, 255, 255),
                surface_bg: Color32::from_rgb(248, 250, 253),
                hover_bg: Color32::from_rgba_unmultiplied(15, 23, 42, 12),
                pill_selected_bg: Color32::from_rgba_unmultiplied(13, 148, 136, 34),
                hairline: Color32::from_rgb(226, 232, 240),
                accent: Color32::from_rgb(13, 148, 136),
                text_primary: Color32::from_rgb(24, 28, 44),
                text_secondary: Color32::from_rgb(100, 110, 132),
                code_bg: Color32::from_rgb(245, 247, 251),
            }
        }
    }
}

pub fn load_macos_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let sans_candidates = [
        // Linux (Fedora, Debian/Ubuntu, Arch)
        "/usr/share/fonts/adwaita-sans-fonts/AdwaitaSans-Regular.ttf",
        "/usr/share/fonts/abattis-cantarell-fonts/Cantarell-Regular.otf",
        "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf",
        "/usr/share/fonts/TTF/DejaVuSans.ttf",
        // macOS
        "/System/Library/Fonts/Supplemental/Arial.ttf",
        "/Library/Fonts/Arial.ttf",
        // Windows
        "C:\\Windows\\Fonts\\segoeui.ttf",
        "C:\\Windows\\Fonts\\arial.ttf",
    ];
    for path in sans_candidates {
        if Path::new(path).exists()
            && let Ok(bytes) = fs::read(path)
        {
            fonts
                .font_data
                .insert("mac_sans".to_owned(), FontData::from_owned(bytes).into());
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Proportional) {
                fam.insert(0, "mac_sans".to_owned());
            }
            break;
        }
    }

    // Optional bold family for rendered Markdown. Falls back when missing.
    let bold_candidates = [
        "/usr/share/fonts/google-noto/NotoSans-Bold.ttf",
        "/usr/share/fonts/adwaita-sans-fonts/AdwaitaSans-Bold.ttf",
        "/usr/share/fonts/abattis-cantarell-fonts/Cantarell-Bold.otf",
        "/usr/share/fonts/google-droid-sans-fonts/DroidSans-Bold.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
        "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
        "/Library/Fonts/Arial Bold.ttf",
        "C:\\Windows\\Fonts\\segoeuib.ttf",
        "C:\\Windows\\Fonts\\arialbd.ttf",
    ];
    for path in bold_candidates {
        if Path::new(path).exists()
            && let Ok(bytes) = fs::read(path)
        {
            fonts
                .font_data
                .insert("mac_bold".to_owned(), FontData::from_owned(bytes).into());
            let mut family = vec!["mac_bold".to_owned()];
            if let Some(prop) = fonts.families.get(&FontFamily::Proportional) {
                family.extend(prop.iter().cloned());
            }
            fonts
                .families
                .insert(FontFamily::Name("bold".into()), family);
            break;
        }
    }

    let mono_candidates = [
        "/usr/share/fonts/adwaita-mono-fonts/AdwaitaMono-Regular.ttf",
        "/usr/share/fonts/google-noto/NotoSansMono-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/dejavu-sans-mono-fonts/DejaVuSansMono.ttf",
        "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
        "/System/Library/Fonts/Supplemental/Andale Mono.ttf",
        "/Library/Fonts/Andale Mono.ttf",
        "C:\\Windows\\Fonts\\consola.ttf",
    ];
    for path in mono_candidates {
        if Path::new(path).exists()
            && let Ok(bytes) = fs::read(path)
        {
            fonts
                .font_data
                .insert("mac_mono".to_owned(), FontData::from_owned(bytes).into());
            if let Some(fam) = fonts.families.get_mut(&FontFamily::Monospace) {
                fam.insert(0, "mac_mono".to_owned());
            }
            break;
        }
    }

    // Monochrome emoji and symbol fallback fonts cover glyphs that the
    // bundled fonts miss (maps, notes, stars, check marks, arrows).
    let fallback_candidates = [
        "/usr/share/fonts/google-noto-emoji-fonts/NotoEmoji-Regular.ttf",
        "/usr/share/fonts/truetype/noto/NotoEmoji-Regular.ttf",
        "/usr/share/fonts/noto-emoji/NotoEmoji-Regular.ttf",
        "/usr/share/fonts/gdouros-symbola/Symbola.ttf",
        "/usr/share/fonts/truetype/symbola/Symbola.ttf",
        "/usr/share/fonts/TTF/Symbola.ttf",
    ];
    for (i, path) in fallback_candidates.iter().enumerate() {
        if !Path::new(path).exists() {
            continue;
        }
        let Ok(bytes) = fs::read(path) else { continue };
        for family in [FontFamily::Proportional, FontFamily::Monospace] {
            let name = format!("nusty_fallback_{i}");
            fonts
                .font_data
                .insert(name.clone(), FontData::from_owned(bytes.clone()).into());
            if let Some(fam) = fonts.families.get_mut(&family) {
                fam.push(name);
            }
        }
    }

    ctx.set_fonts(fonts);
}

/// Build a palette with a custom accent color.
pub fn palette_with_accent(dark: bool, accent: Color32) -> MacPalette {
    let mut p = MacPalette::for_mode(dark);
    p.accent = accent;
    p.pill_selected_bg = Color32::from_rgba_unmultiplied(
        accent.r(),
        accent.g(),
        accent.b(),
        if dark { 40 } else { 30 },
    );
    p
}

pub fn apply_macos_theme(ctx: &egui::Context, dark: bool, accent: Color32, font_size: f32) {
    let pal = palette_with_accent(dark, accent);
    let font_size = font_size.clamp(11.0, 26.0);
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.panel_fill = pal.canvas_bg;
    visuals.window_fill = pal.surface_bg;
    visuals.extreme_bg_color = pal.code_bg;
    visuals.faint_bg_color = pal.surface_bg;

    visuals.window_corner_radius = CornerRadius::same(14);
    visuals.menu_corner_radius = CornerRadius::same(11);
    visuals.window_stroke = Stroke::new(1.0_f32, pal.hairline);
    visuals.window_shadow = Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, if dark { 120 } else { 36 }),
    };

    visuals.selection.bg_fill = pal.pill_selected_bg;
    visuals.selection.stroke = Stroke::new(1.0_f32, pal.accent);

    // Smooth, rounded macOS-style widgets
    visuals.widgets.noninteractive.bg_fill = pal.surface_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.hairline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(9);

    // Sliders draw their rail and knob with `inactive.bg_fill`, so keep it
    // visible on both canvas and dialog backgrounds while buttons stay
    // transparent through `weak_bg_fill`.
    visuals.widgets.inactive.bg_fill = if dark {
        Color32::from_rgba_unmultiplied(255, 255, 255, 40)
    } else {
        Color32::from_rgba_unmultiplied(0, 0, 0, 30)
    };
    visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.hairline);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(9);

    visuals.widgets.hovered.bg_fill = pal.hover_bg;
    visuals.widgets.hovered.weak_bg_fill = pal.hover_bg;
    visuals.widgets.hovered.bg_stroke = Stroke::NONE;
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(9);

    visuals.widgets.active.bg_fill = pal.pill_selected_bg;
    visuals.widgets.active.weak_bg_fill = pal.pill_selected_bg;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, pal.accent.gamma_multiply(0.6));
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(9);

    visuals.widgets.open.bg_fill = pal.hover_bg;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, pal.hairline);
    visuals.widgets.open.corner_radius = CornerRadius::same(9);

    ctx.set_visuals(visuals);

    // Enable smooth anti-aliased tessellation feathering for curved edges
    ctx.tessellation_options_mut(|opts| {
        opts.feathering = true;
        opts.feathering_size_in_pixels = 1.25;
    });

    let mut style = (*ctx.style()).clone();
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(font_size * 1.55, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(font_size, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(font_size - 1.0, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(font_size - 2.5, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Monospace,
        FontId::new(font_size - 1.0, FontFamily::Monospace),
    );

    style.spacing.item_spacing = egui::vec2(8.0, 7.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.5);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.menu_margin = Margin::same(8);
    style.spacing.indent = 16.0;
    ctx.set_style(style);
}
