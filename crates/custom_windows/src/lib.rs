//! custom_windows: The crate that defines the UI of the overlay.
//!
//! This crate is responsible for defining the UI of the overlay. It contains the `Window` trait,
//! which every window must implement, and the `regist_windows` function, which assembles and
//! returns a collection of all active UI windows.
use egui::Context;
use serde::{Deserialize, Serialize};
use source_sdk::Engine;

/// Shared state accessible to all windows.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SharedState {
    #[serde(skip)]
    pub is_overlay_focused: bool,
    pub snow: snow_settings::SnowSettings,
}

/// Trait that every window must implement.
#[allow(dead_code)]
pub trait Window {
    /// The name of the window, used for the title.
    fn name(&self) -> &'static str;

    /// Shows or hides the window.
    fn toggle(&mut self);

    /// Returns whether the window is open.
    fn is_open(&self) -> bool;

    /// Determines if the window should be rendered in the current frame.
    /// This is checked before calling `draw()`.
    fn is_should_render(&self, _shared_state: &SharedState, _engine: &Engine) -> bool { true }

    /// The drawing logic of the window.
    fn draw(&mut self, ctx: &egui::Context, shared_state: &mut SharedState, engine: &Engine);

    /// Raw input signal processing, optional.
    /// # Returns
    /// * `true` - if the input should be passed to the game.
    /// * `false` - if the input should be "eaten" (blocked).
    fn on_raw_input(&mut self, _umsg: u32, _wparam: u16) -> bool { true }
}


/// Assembles and returns a collection of all active UI windows.
///
/// This function is the designated discovery point for UI components. The core
/// application calls it to populate the `UiManager`'s window list.
pub fn regist_windows() -> Vec<Box<dyn Window + Send>> {
    vec![
        Box::new(OverlayText),
        Box::new(SnowEffect::default()),
        Box::new(snow_settings::SnowWindow),
    ]
}


// ---------------------- \\
//      YOUR WINDOWS      \\
// ---------------------- \\
mod snow_settings;

#[derive(Default)]
pub struct SnowEffect;
impl Window for SnowEffect {
    fn name(&self) -> &'static str { "snow" }
    fn toggle(&mut self) {}
    fn is_open(&self) -> bool { true }
    fn is_should_render(&self, shared_state: &SharedState, engine: &Engine) -> bool {
        let client = engine.client();
        let sett = &shared_state.snow;
        sett.active && (!sett.menu_only || !client.is_in_game() || client.is_paused())
    }

    fn draw(&mut self, ctx: &Context, shared_state: &mut SharedState, _engine: &Engine) {
        let sett = &shared_state.snow;
        egui_snow::Snow::new("demo_snow")
            .color(sett.color)
            .density(sett.density)
            .size(sett.size_min..=sett.size_max)
            .speed(sett.speed_min..=sett.speed_max)
            .wind(egui::Vec2::new(sett.wind_x, sett.wind_y))
            .show(ctx);
    }
}

pub struct OverlayText;
impl Window for OverlayText {
    fn name(&self) -> &'static str { "Overlay Text" }
    fn toggle(&mut self) {}
    fn is_open(&self) -> bool { true }

    fn draw(&mut self, ctx: &Context, shared_state: &mut SharedState, _engine: &Engine) {
        let screen_rect = ctx.screen_rect();
        let painter = ctx.debug_painter();

        if shared_state.is_overlay_focused {
            let text = "Focus Captured; Press F3 to toggle";
            let font_id = egui::FontId::proportional(24.0);
            let text_color = egui::Color32::WHITE;
            let shadow_color = egui::Color32::BLACK;
            let pos = egui::pos2(screen_rect.center().x, screen_rect.bottom() - 50.0);
            let anchor = egui::Align2::CENTER_BOTTOM;

            // Shadow
            painter.text(
                pos + egui::vec2(2.0, 2.0),
                anchor,
                text,
                font_id.clone(),
                shadow_color,
            );

            // Foreground text
            painter.text(pos, anchor, text, font_id, text_color);
        }
    }
}
