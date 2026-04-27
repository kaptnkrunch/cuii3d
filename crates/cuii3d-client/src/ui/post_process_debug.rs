use cuii3d_render::PostProcessTuningConfig;
use imgui::Ui;
use std::sync::{Arc, Mutex};

pub struct PostProcessDebugWindow {
    pub show: bool,
    pub tuning_config: Arc<Mutex<PostProcessTuningConfig>>,
}

impl PostProcessDebugWindow {
    pub fn new(tuning_config: Arc<Mutex<PostProcessTuningConfig>>) -> Self {
        Self {
            show: false,
            tuning_config,
        }
    }

    pub fn render(&mut self, ui: &Ui) {
        if !self.show {
            return;
        }

        let mut open = self.show;
        ui.window("Post-Processing Debug")
            .opened(&mut open)
            .build(|| {
                 let mut config = self.tuning_config.lock().unwrap_or_else(|e| e.into_inner());

                ui.text("Bloom");
                ui.slider("Threshold", 0.0, 2.0, &mut config.bloom_threshold);
                ui.slider("Intensity", 0.0, 5.0, &mut config.bloom_intensity);
                ui.separator();

                ui.text("Composite");
                ui.slider("Exposure", 0.0, 2.0, &mut config.exposure);

                let mut current_curve = config.tonemap_curve as usize;
                let curves = ["None", "Aces", "Reinhard", "Filmic"];
                if ui.combo("Tonemap Curve", &mut current_curve, &curves, |s| {
                    std::borrow::Cow::Borrowed(s)
                }) {
                    config.tonemap_curve = match current_curve {
                        0 => cuii3d_render::TonemapCurve::None,
                        1 => cuii3d_render::TonemapCurve::Aces,
                        2 => cuii3d_render::TonemapCurve::Reinhard,
                        3 => cuii3d_render::TonemapCurve::Filmic,
                        _ => cuii3d_render::TonemapCurve::Aces,
                    };
                }
                ui.separator();

                ui.text("Vignette");
                ui.slider("Radius", 0.0, 1.0, &mut config.vignette_radius);
                ui.slider("Smoothness", 0.0, 1.0, &mut config.vignette_smoothness);
                ui.slider("Intensity", 0.0, 1.0, &mut config.vignette_intensity);
                ui.separator();

                ui.text("Presets");
                if ui.button("Indoor") {
                    *config = PostProcessTuningConfig::indoor_preset();
                }
                ui.same_line();
                if ui.button("Outdoor") {
                    *config = PostProcessTuningConfig::outdoor_preset();
                }
                ui.same_line();
                if ui.button("High Contrast") {
                    *config = PostProcessTuningConfig::high_contrast_preset();
                }
            });
        self.show = open;
    }
}
