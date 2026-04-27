//! ImGui theme implementation based on the chemical copper-oxide aesthetic.
//!
//! This theme implements the "High-Contrast Teal & Fire" palette with a 60/30/10
//! distribution: 60% Patina (Teal/Cyan), 30% Charcoal, 10% Copper (Orange).
//!
//! Rust guideline compliant 2026-02-21

use imgui::{Context, StyleColor};

pub const DEEP_TEAL: [f32; 4] = [0.0, 0.294, 0.286, 1.0];
pub const BRIGHT_CYAN: [f32; 4] = [0.0, 0.898, 1.0, 1.0];
pub const VIVID_ORANGE: [f32; 4] = [1.0, 0.271, 0.0, 1.0];
pub const RICH_CHARCOAL: [f32; 4] = [0.071, 0.071, 0.071, 1.0];
pub const PATINA_GREEN: [f32; 4] = [0.263, 0.702, 0.682, 1.0];
pub const DEEP_OXIDE: [f32; 4] = [0.184, 0.365, 0.384, 1.0];
pub const MUTED_TEAL: [f32; 4] = [0.0, 0.15, 0.14, 1.0];
pub const TEXT_COLOR: [f32; 4] = [0.7, 0.9, 1.0, 1.0];

/// Applies the copper-oxide theme to the ImGui context.
pub fn apply_theme(ctx: &mut Context) {
    let style = ctx.style_mut();

    // Aesthetic settings
    style.window_padding = [8.0, 8.0].into();
    style.frame_padding = [4.0, 4.0].into();
    style.cell_padding = [4.0, 2.0].into();
    style.item_spacing = [8.0, 4.0].into();
    style.window_rounding = 4.0;
    style.frame_rounding = 2.0;
    style.grab_rounding = 2.0;
    style.popup_rounding = 4.0;

    // Color Mapping
    style.colors[StyleColor::WindowBg as usize] = MUTED_TEAL;
    style.colors[StyleColor::TitleBg as usize] = RICH_CHARCOAL;
    style.colors[StyleColor::TitleBgActive as usize] = DEEP_TEAL;
    style.colors[StyleColor::TitleBgCollapsed as usize] = RICH_CHARCOAL;

    style.colors[StyleColor::FrameBg as usize] = RICH_CHARCOAL;
    style.colors[StyleColor::FrameBgHovered as usize] = DEEP_TEAL;
    style.colors[StyleColor::FrameBgActive as usize] = BRIGHT_CYAN;

    style.colors[StyleColor::Button as usize] = RICH_CHARCOAL;
    style.colors[StyleColor::ButtonHovered as usize] = DEEP_TEAL;
    style.colors[StyleColor::ButtonActive as usize] = VIVID_ORANGE;

    style.colors[StyleColor::Header as usize] = DEEP_TEAL;
    style.colors[StyleColor::HeaderHovered as usize] = BRIGHT_CYAN;
    style.colors[StyleColor::HeaderActive as usize] = VIVID_ORANGE;

    style.colors[StyleColor::PlotLines as usize] = BRIGHT_CYAN;

    style.colors[StyleColor::Text as usize] = TEXT_COLOR;
    style.colors[StyleColor::TextDisabled as usize] = [0.4, 0.5, 0.5, 1.0];
}
