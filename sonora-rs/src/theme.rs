use egui::{Color32, CornerRadius, Stroke, Visuals};

/// Акцентный цвет приложения (перекрашивается под обложку при dynamic_colors).
#[derive(Clone, Copy)]
pub struct Palette {
    pub accent: Color32,
    pub accent_soft: Color32,
    pub bg: Color32,
    pub bg_panel: Color32,
    pub bg_card: Color32,
    pub bg_hover: Color32,
    pub fg: Color32,
    pub fg_dim: Color32,
    pub fg_faint: Color32,
    pub danger: Color32,
    pub border: Color32,
    pub dark: bool,
}

impl Palette {
    pub fn dark(accent: Color32) -> Palette {
        Palette {
            accent,
            accent_soft: accent.gamma_multiply(0.35),
            bg: Color32::from_rgb(18, 18, 22),
            bg_panel: Color32::from_rgb(24, 24, 30),
            bg_card: Color32::from_rgb(32, 32, 40),
            bg_hover: Color32::from_rgb(42, 42, 52),
            fg: Color32::from_rgb(240, 240, 245),
            fg_dim: Color32::from_rgb(170, 170, 182),
            fg_faint: Color32::from_rgb(110, 110, 124),
            danger: Color32::from_rgb(232, 90, 90),
            border: Color32::from_rgb(48, 48, 58),
            dark: true,
        }
    }
    pub fn light(accent: Color32) -> Palette {
        Palette {
            accent,
            accent_soft: accent.gamma_multiply(0.35),
            bg: Color32::from_rgb(247, 247, 250),
            bg_panel: Color32::from_rgb(255, 255, 255),
            bg_card: Color32::from_rgb(255, 255, 255),
            bg_hover: Color32::from_rgb(238, 238, 244),
            fg: Color32::from_rgb(26, 26, 32),
            fg_dim: Color32::from_rgb(90, 90, 104),
            fg_faint: Color32::from_rgb(150, 150, 162),
            danger: Color32::from_rgb(210, 64, 64),
            border: Color32::from_rgb(226, 226, 232),
            dark: false,
        }
    }
}

pub const DEFAULT_ACCENT: Color32 = Color32::from_rgb(124, 92, 252);

pub fn apply_style(ctx: &egui::Context, dark: bool) {
    let mut style = (*ctx.style()).clone();
    style.visuals = if dark { Visuals::dark() } else { Visuals::light() };
    style.visuals.widgets.noninteractive.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.inactive.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.hovered.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.active.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.open.corner_radius = CornerRadius::same(10);
    style.visuals.widgets.noninteractive.bg_stroke = Stroke::NONE;
    style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;
    style.visuals.window_corner_radius = CornerRadius::same(16);
    style.visuals.popup_shadow = egui::epaint::Shadow {
        offset: [0, 6],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(80),
    };
    style.visuals.widgets.hovered.weak_bg_fill = Color32::from_white_alpha(10);
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(14.0, 8.0);
    style.spacing.scroll = egui::style::ScrollStyle::thin();
    style.animation_time = 0.18;
    ctx.set_style(style);
}

/// Средний акцентный цвет обложки: насыщенный пиксель из уменьшенной копии.
pub fn accent_from_image(img: &egui::ColorImage) -> Color32 {
    let mut best = DEFAULT_ACCENT;
    let mut best_score = 0.0f32;
    let step = (img.width() * img.height() / 2000).max(1);
    for i in 0..img.pixels.len() / step.max(1) {
        let c = img.pixels[i * step];
        let r = c.r() as f32 / 255.0;
        let g = c.g() as f32 / 255.0;
        let b = c.b() as f32 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let sat = if max > 0.0 { (max - min) / max } else { 0.0 };
        let light = (max + min) / 2.0;
        // ищем насыщенный, но не слишком тёмный/светлый цвет
        let score = sat * (1.0 - (light - 0.55).abs());
        if score > best_score && sat > 0.25 {
            best_score = score;
            best = c;
        }
    }
    // осветляем для контраста на тёмном фоне
    lighten(best, 1.25)
}

pub fn lighten(c: Color32, factor: f32) -> Color32 {
    let r = (c.r() as f32 * factor).min(255.0) as u8;
    let g = (c.g() as f32 * factor).min(255.0) as u8;
    let b = (c.b() as f32 * factor).min(255.0) as u8;
    Color32::from_rgb(r, g, b)
}
