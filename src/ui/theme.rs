//! Hệ thống màu sắc **Modern Minimalist** (`ThemePalette`) lấy cảm hứng từ thiết kế Linear / macOS:
//! - Dark Mode: True Obsidian / Zinc (`#09090B` / `#111114`) với viền hairline tinh tế và 1 điểm nhấn xanh dương hiện đại.
//! - Light Mode: Pure Alabaster (`#FAFAFA` / `#FFFFFF`) tối giản, sạch mắt, độ tương phản cao.

use egui::{Color32, CornerRadius, FontFamily, FontId, Shadow, Stroke, Style, TextStyle, Visuals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppThemeMode {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub is_dark: bool,

    // Minimalist elevation & hairline tokens
    pub glass_highlight: Color32,
    pub glass_shadow: Color32,
    pub bg_grad_tl: Color32,
    pub bg_grad_tr: Color32,
    pub bg_grad_bl: Color32,
    pub bg_grad_br: Color32,
    pub section_divider: Color32,

    // Shell surfaces
    pub top_bar_bg: Color32,
    pub top_bar_border: Color32,
    pub top_bar_text: Color32,
    pub top_bar_pill_bg: Color32,
    pub top_bar_pill_border: Color32,
    pub top_bar_pill_fg: Color32,
    pub sidebar_bg: Color32,
    pub sidebar_footer_bg: Color32,
    pub sidebar_border: Color32,
    pub sidebar_active_bg: Color32,
    pub sidebar_active_border: Color32,
    pub sidebar_active_text: Color32,
    pub sidebar_text: Color32,
    pub sidebar_section: Color32,

    // Page & Card surfaces
    pub page_bg: Color32,
    pub card_bg: Color32,
    pub card_hover_bg: Color32,
    pub card_border: Color32,
    pub card_active_border: Color32,
    pub input_bg: Color32,
    pub input_border: Color32,

    // Typography
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,

    // Console
    pub console_outer_bg: Color32,
    pub console_inner_bg: Color32,
    pub console_border: Color32,
    pub console_text: Color32,

    // Semantic accents (refined & balanced, never loud)
    pub primary_bg: Color32,
    pub primary_fg: Color32,
    pub success_bg: Color32,
    pub success_fg: Color32,
    pub warning_bg: Color32,
    pub warning_fg: Color32,
    pub danger_bg: Color32,
    pub danger_fg: Color32,
    pub secondary_bg: Color32,
    pub secondary_border: Color32,
    pub secondary_fg: Color32,
    pub accent_cyan: Color32,

    // Subtle status badges
    pub badge_green_bg: Color32,
    pub badge_green_fg: Color32,
    pub badge_red_bg: Color32,
    pub badge_red_fg: Color32,
    pub badge_amber_bg: Color32,
    pub badge_amber_fg: Color32,
    pub badge_blue_bg: Color32,
    pub badge_blue_fg: Color32,
}

pub const DARK_PALETTE: ThemePalette = ThemePalette {
    is_dark: true,

    glass_highlight: Color32::from_rgba_premultiplied(255, 255, 255, 28),
    glass_shadow: Color32::from_rgba_premultiplied(0, 0, 0, 80),
    bg_grad_tl: Color32::from_rgb(0x14, 0x17, 0x1F),
    bg_grad_tr: Color32::from_rgb(0x18, 0x1C, 0x26),
    bg_grad_bl: Color32::from_rgb(0x13, 0x16, 0x1E),
    bg_grad_br: Color32::from_rgb(0x16, 0x1A, 0x24),
    section_divider: Color32::from_rgb(0x30, 0x39, 0x4B),

    top_bar_bg: Color32::from_rgb(0x1B, 0x20, 0x2C),
    top_bar_border: Color32::from_rgb(0x31, 0x3A, 0x4D),
    top_bar_text: Color32::from_rgb(0xF8, 0xFA, 0xFC),
    top_bar_pill_bg: Color32::from_rgb(0x24, 0x2C, 0x3C),
    top_bar_pill_border: Color32::from_rgb(0x3C, 0x48, 0x60),
    top_bar_pill_fg: Color32::from_rgb(0xF1, 0xF5, 0xF9),

    sidebar_bg: Color32::from_rgb(0x17, 0x1B, 0x24),
    sidebar_footer_bg: Color32::from_rgb(0x13, 0x17, 0x20),
    sidebar_border: Color32::from_rgb(0x2D, 0x36, 0x47),
    sidebar_active_bg: Color32::from_rgb(0x25, 0x33, 0x4D),
    sidebar_active_border: Color32::from_rgb(0x60, 0xA5, 0xFA),
    sidebar_active_text: Color32::WHITE,
    sidebar_text: Color32::from_rgb(0xCE, 0xD8, 0xE8),
    sidebar_section: Color32::from_rgb(0x90, 0xA3, 0xBF),

    page_bg: Color32::from_rgb(0x14, 0x17, 0x1F),
    card_bg: Color32::from_rgb(0x1E, 0x24, 0x32),
    card_hover_bg: Color32::from_rgb(0x26, 0x2F, 0x42),
    card_border: Color32::from_rgb(0x35, 0x40, 0x56),
    card_active_border: Color32::from_rgb(0x60, 0xA5, 0xFA),
    input_bg: Color32::from_rgb(0x12, 0x16, 0x1F),
    input_border: Color32::from_rgb(0x3E, 0x4B, 0x63),

    text_primary: Color32::from_rgb(0xF8, 0xFA, 0xFC),
    text_secondary: Color32::from_rgb(0xDC, 0xE4, 0xF0),
    text_muted: Color32::from_rgb(0xAB, 0xB8, 0xCE),

    console_outer_bg: Color32::from_rgb(0x1E, 0x24, 0x32),
    console_inner_bg: Color32::from_rgb(0x0F, 0x13, 0x1C),
    console_border: Color32::from_rgb(0x35, 0x40, 0x56),
    console_text: Color32::from_rgb(0x86, 0xEF, 0xAC),

    primary_bg: Color32::from_rgb(0x3B, 0x82, 0xF6),
    primary_fg: Color32::WHITE,
    success_bg: Color32::from_rgb(0x16, 0xA3, 0x4A),
    success_fg: Color32::WHITE,
    warning_bg: Color32::from_rgb(0xD9, 0x77, 0x06),
    warning_fg: Color32::WHITE,
    danger_bg: Color32::from_rgb(0xDC, 0x26, 0x26),
    danger_fg: Color32::WHITE,
    secondary_bg: Color32::from_rgb(0x28, 0x31, 0x44),
    secondary_border: Color32::from_rgb(0x41, 0x4F, 0x6B),
    secondary_fg: Color32::from_rgb(0xF1, 0xF5, 0xF9),
    accent_cyan: Color32::from_rgb(0x60, 0xA5, 0xFA),

    badge_green_bg: Color32::from_rgb(0x13, 0x35, 0x27),
    badge_green_fg: Color32::from_rgb(0x4A, 0xDE, 0x80),
    badge_red_bg: Color32::from_rgb(0x3D, 0x1A, 0x1F),
    badge_red_fg: Color32::from_rgb(0xFC, 0xA5, 0xA5),
    badge_amber_bg: Color32::from_rgb(0x3B, 0x2B, 0x12),
    badge_amber_fg: Color32::from_rgb(0xFD, 0xBA, 0x74),
    badge_blue_bg: Color32::from_rgb(0x1A, 0x30, 0x52),
    badge_blue_fg: Color32::from_rgb(0x93, 0xC5, 0xFD),
};

pub const LIGHT_PALETTE: ThemePalette = ThemePalette {
    is_dark: false,

    glass_highlight: Color32::from_rgba_premultiplied(255, 255, 255, 240),
    glass_shadow: Color32::from_rgba_premultiplied(15, 23, 42, 14),
    bg_grad_tl: Color32::from_rgb(0xFA, 0xFA, 0xFB),
    bg_grad_tr: Color32::from_rgb(0xF4, 0xF6, 0xFA),
    bg_grad_bl: Color32::from_rgb(0xF8, 0xF8, 0xFA),
    bg_grad_br: Color32::from_rgb(0xF3, 0xF4, 0xF8),
    section_divider: Color32::from_rgb(0xE4, 0xE4, 0xE7),

    top_bar_bg: Color32::from_rgb(0xFF, 0xFF, 0xFF),
    top_bar_border: Color32::from_rgb(0xE4, 0xE4, 0xE7),
    top_bar_text: Color32::from_rgb(0x09, 0x09, 0x0B),
    top_bar_pill_bg: Color32::from_rgb(0xF4, 0xF4, 0xF5),
    top_bar_pill_border: Color32::from_rgb(0xE4, 0xE4, 0xE7),
    top_bar_pill_fg: Color32::from_rgb(0x27, 0x27, 0x2A),

    sidebar_bg: Color32::from_rgb(0xFB, 0xFB, 0xFC),
    sidebar_footer_bg: Color32::from_rgb(0xF6, 0xF6, 0xF8),
    sidebar_border: Color32::from_rgb(0xE4, 0xE4, 0xE7),
    sidebar_active_bg: Color32::from_rgb(0xEF, 0xF6, 0xFF),
    sidebar_active_border: Color32::from_rgb(0x25, 0x63, 0xEB),
    sidebar_active_text: Color32::from_rgb(0x1D, 0x4E, 0xD8),
    sidebar_text: Color32::from_rgb(0x52, 0x52, 0x5B),
    sidebar_section: Color32::from_rgb(0x8E, 0x8E, 0x98),

    page_bg: Color32::from_rgb(0xF7, 0xF7, 0xF9),
    card_bg: Color32::WHITE,
    card_hover_bg: Color32::from_rgb(0xFA, 0xFA, 0xFC),
    card_border: Color32::from_rgb(0xE4, 0xE4, 0xE7),
    card_active_border: Color32::from_rgb(0x25, 0x63, 0xEB),
    input_bg: Color32::WHITE,
    input_border: Color32::from_rgb(0xD4, 0xD4, 0xD8),

    text_primary: Color32::from_rgb(0x09, 0x09, 0x0B),
    text_secondary: Color32::from_rgb(0x3F, 0x3F, 0x46),
    text_muted: Color32::from_rgb(0x71, 0x71, 0x7A),

    console_outer_bg: Color32::WHITE,
    console_inner_bg: Color32::from_rgb(0x11, 0x12, 0x17),
    console_border: Color32::from_rgb(0xE4, 0xE4, 0xE7),
    console_text: Color32::from_rgb(0x86, 0xEF, 0xAC),

    primary_bg: Color32::from_rgb(0x18, 0x18, 0x1B),
    primary_fg: Color32::WHITE,
    success_bg: Color32::from_rgb(0x05, 0x96, 0x69),
    success_fg: Color32::WHITE,
    warning_bg: Color32::from_rgb(0xD9, 0x77, 0x06),
    warning_fg: Color32::WHITE,
    danger_bg: Color32::from_rgb(0xDC, 0x26, 0x26),
    danger_fg: Color32::WHITE,
    secondary_bg: Color32::WHITE,
    secondary_border: Color32::from_rgb(0xD4, 0xD4, 0xD8),
    secondary_fg: Color32::from_rgb(0x18, 0x18, 0x1B),
    accent_cyan: Color32::from_rgb(0x25, 0x63, 0xEB),

    badge_green_bg: Color32::from_rgb(0xEC, 0xFD, 0xF5),
    badge_green_fg: Color32::from_rgb(0x04, 0x78, 0x57),
    badge_red_bg: Color32::from_rgb(0xFE, 0xF2, 0xF2),
    badge_red_fg: Color32::from_rgb(0xB9, 0x1C, 0x1C),
    badge_amber_bg: Color32::from_rgb(0xFF, 0xFB, 0xEB),
    badge_amber_fg: Color32::from_rgb(0xB4, 0x53, 0x09),
    badge_blue_bg: Color32::from_rgb(0xEF, 0xF6, 0xFF),
    badge_blue_fg: Color32::from_rgb(0x1D, 0x4E, 0xD8),
};

pub fn palette_for(mode: AppThemeMode) -> ThemePalette {
    match mode {
        AppThemeMode::Dark => DARK_PALETTE,
        AppThemeMode::Light => LIGHT_PALETTE,
    }
}

/// Đồng bộ toàn bộ `egui::Style` và `egui::Visuals` theo phong cách **Modern Minimalist**.
pub fn apply_egui_theme(ctx: &egui::Context, p: ThemePalette) {
    let mut style: Style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 9.0);
    style.spacing.button_padding = egui::vec2(14.0, 7.0);
    style.spacing.interact_size.y = 32.0;
    style.spacing.scroll.bar_width = 7.0;

    style.text_styles.insert(TextStyle::Heading, FontId::new(21.0, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Body, FontId::new(13.0, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Button, FontId::new(12.5, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Small, FontId::new(11.5, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Monospace, FontId::new(12.0, FontFamily::Monospace));

    let mut vis = if p.is_dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    vis.panel_fill = p.page_bg;
    vis.window_fill = p.card_bg;
    vis.window_stroke = Stroke::new(1.0_f32, p.card_border);
    vis.window_corner_radius = CornerRadius::same(14);
    vis.window_shadow = Shadow {
        offset: [0, 12],
        blur: 32,
        spread: 0,
        color: p.glass_shadow,
    };
    vis.popup_shadow = Shadow {
        offset: [0, 6],
        blur: 18,
        spread: 0,
        color: p.glass_shadow,
    };
    vis.extreme_bg_color = p.input_bg;
    vis.faint_bg_color = p.card_hover_bg;
    vis.selection.bg_fill = p.primary_bg;
    vis.selection.stroke = Stroke::new(1.0_f32, p.primary_fg);

    vis.widgets.noninteractive.bg_fill = p.card_bg;
    vis.widgets.noninteractive.weak_bg_fill = p.card_bg;
    vis.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.card_border);
    vis.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    vis.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    vis.widgets.inactive.bg_fill = p.secondary_bg;
    vis.widgets.inactive.weak_bg_fill = p.input_bg;
    vis.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.input_border);
    vis.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    vis.widgets.inactive.corner_radius = CornerRadius::same(8);

    vis.widgets.hovered.bg_fill = p.card_hover_bg;
    vis.widgets.hovered.weak_bg_fill = p.card_hover_bg;
    vis.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.card_active_border);
    vis.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    vis.widgets.hovered.corner_radius = CornerRadius::same(8);

    vis.widgets.active.bg_fill = p.primary_bg;
    vis.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.primary_bg);
    vis.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.primary_fg);
    vis.widgets.active.corner_radius = CornerRadius::same(8);

    style.visuals = vis;
    ctx.set_style(style);
}

pub fn hex_to_color(hex: &str, fallback: Color32) -> Color32 {
    let s = hex.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&s[0..2], 16),
            u8::from_str_radix(&s[2..4], 16),
            u8::from_str_radix(&s[4..6], 16),
        ) {
            return Color32::from_rgb(r, g, b);
        }
    }
    fallback
}
