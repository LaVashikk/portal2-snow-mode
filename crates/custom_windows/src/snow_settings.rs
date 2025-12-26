use egui::Color32;
use serde::{Deserialize, Serialize};
use source_sdk::Engine;

use crate::{SharedState, Window};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnowSettings {
    // Settings
    pub active: bool,
    pub color: Color32,
    pub density: usize,

    // Ranges are split into min/max for easier UI slider manipulation
    pub size_min: f32,
    pub size_max: f32,

    pub speed_min: f32,
    pub speed_max: f32,

    pub wind_x: f32,
    pub wind_y: f32,

    pub menu_only: bool,
}


impl Default for SnowSettings {
    fn default() -> Self {
        Self {
            active: true,
            color: Color32::from_white_alpha(200),
            density: 1300,
            size_min: 0.3,
            size_max: 1.0,
            speed_min: 40.0,
            speed_max: 120.0,
            wind_x: 0.0,
            wind_y: 0.0,
            menu_only: true
        }
    }
}

pub struct SnowWindow;
impl Window for SnowWindow {
    fn draw(&mut self, ctx: &egui::Context, shared_state: &mut crate::SharedState, _engine: &source_sdk::Engine) {
        let sett = &mut shared_state.snow;

        // Render the Settings Window
        egui::Window::new("Settings")
            .default_width(300.0)
            .show(ctx, |ui| {
                ui.heading("General");
                ui.checkbox(&mut sett.active, "Effect Active");
                ui.horizontal(|ui| {
                    ui.label("Color:");
                    ui.color_edit_button_srgba(&mut sett.color);
                });

                ui.separator();
                ui.heading("Particles");

                ui.label("Density (Count):");
                ui.add(egui::Slider::new(&mut sett.density, 0..=20000).logarithmic(true));

                ui.add_space(5.0);
                ui.label("Size Range (px):");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut sett.size_min)
                            .speed(0.1)
                            .range(0.1..=20.0)
                            .prefix("Min: "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut sett.size_max)
                            .speed(0.1)
                            .range(0.1..=20.0)
                            .prefix("Max: "),
                    );
                });
                // Ensure min does not exceed max
                if sett.size_min > sett.size_max {
                    sett.size_min = sett.size_max;
                }

                ui.separator();
                ui.heading("Physics");

                ui.label("Fall Speed Range (px/s):");
                ui.horizontal(|ui| {
                    ui.add(
                        egui::DragValue::new(&mut sett.speed_min)
                            .speed(1.0)
                            .range(0.0..=500.0)
                            .prefix("Min: "),
                    );
                    ui.add(
                        egui::DragValue::new(&mut sett.speed_max)
                            .speed(1.0)
                            .range(0.0..=500.0)
                            .prefix("Max: "),
                    );
                });
                if sett.speed_min > sett.speed_max {
                    sett.speed_min = sett.speed_max;
                }

                ui.label("Wind Vector:");
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut sett.wind_x, -200.0..=200.0).text("Horizontal"));
                });
                ui.horizontal(|ui| {
                    ui.add(egui::Slider::new(&mut sett.wind_y, -100.0..=100.0).text("Vertical"));
                });

                ui.separator();
                ui.heading("Rendering");
                ui.checkbox(&mut sett.menu_only, "Hide during gameplay");

                ui.add_space(10.0);
                if ui.button("Reset Defaults").clicked() {
                    *sett = SnowSettings::default();
                }
            });
    }

    fn name(&self) -> &'static str {
        "Snow Settings"
    }

    fn is_should_render(&self, shared_state: &SharedState, _engine: &Engine) -> bool {
        shared_state.is_overlay_focused
    }

    fn toggle(&mut self) {}

    fn is_open(&self) -> bool {
        true
    }
}
