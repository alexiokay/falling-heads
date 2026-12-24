use bevy::prelude::*;
use serde::{Deserialize, Serialize};

const GRAPHICS_SETTINGS_FILE: &str = "graphics-settings.json";
/// Fields missing from an older or newer save keep their defaults instead of
/// the whole file being rejected.
#[derive(Resource, Serialize, Deserialize, Clone, PartialEq)]
#[serde(default)]
pub struct GraphicsSettings {
    pub lighting: bool,
    pub dlss: bool,
    #[serde(default)]
    pub dlss_45_performance: bool,
    #[serde(default)]
    pub dlss_model_45: bool,
    #[serde(default)]
    pub dlss_balanced: bool,
    #[serde(default)]
    pub frame_generation: bool,
    pub ray_tracing: bool,
    pub shadows: bool,
    pub ambient_occlusion: bool,
    pub bloom: bool,
    pub fog: bool,
    pub weather_lighting: bool,
    pub local_lights: bool,
    pub anti_aliasing: bool,
    pub weather_particles: bool,
    pub distortion: bool,
    pub liquid_animation: bool,
    pub ascii_mode: bool,
    pub ascii_density: u8,
    pub neural_rendering: bool,
    pub neural_intensity: u8,
    pub neural_tone: u8,
    pub neural_structure: u8,
    pub neural_style: u8,
}
impl Default for GraphicsSettings {
    fn default() -> Self {
        Self {
            lighting: true,
            dlss: true,
            dlss_45_performance: false,
            dlss_model_45: true,
            dlss_balanced: false,
            frame_generation: false,
            ray_tracing: false,
            shadows: true,
            ambient_occlusion: true,
            bloom: true,
            fog: true,
            weather_lighting: true,
            local_lights: true,
            anti_aliasing: true,
            weather_particles: true,
            distortion: true,
            liquid_animation: true,
            ascii_mode: false,
            ascii_density: 1,
            neural_rendering: false,
            neural_intensity: 50,
            neural_tone: 25,
            neural_structure: 50,
            neural_style: 0,
        }
    }
}
impl GraphicsSettings {
    /// The player's saved settings; test runs use the defaults so they never
    /// depend on what the player picked (Lighting off would block ray tracing).
    pub fn load() -> Self {
        if !crate::resources::settings::persistence_enabled() {
            return Self::default();
        }
        crate::resources::settings::read_settings_file(GRAPHICS_SETTINGS_FILE)
            .and_then(|s| Self::from_json(&s))
            .unwrap_or_default()
    }
    pub fn save(&self) {
        if !crate::resources::settings::persistence_enabled() {
            return;
        }
        if let Ok(s) = serde_json::to_string_pretty(self) {
            crate::resources::settings::write_settings_file(GRAPHICS_SETTINGS_FILE, &s);
        }
    }
    fn from_json(s: &str) -> Option<Self> {
        let value: serde_json::Value = serde_json::from_str(s).ok()?;
        let mut settings: Self = serde_json::from_value(value.clone()).ok()?;
        // One supported SR model; retain the saved resolution preference.
        settings.dlss_model_45 = true;
        settings.ascii_density = settings.ascii_density.min(2);
        settings.neural_intensity = settings.neural_intensity.min(100);
        settings.neural_tone = settings.neural_tone.min(100);
        settings.neural_structure = settings.neural_structure.min(100);
        settings.neural_style = settings.neural_style.min(2);
        Some(settings)
    }
    pub fn quality_step(&self) -> u8 {
        if self.dlss_45_performance {
            2
        } else if self.dlss_balanced {
            1
        } else {
            0
        }
    }
    pub fn set_quality_step(&mut self, n: u8) {
        self.dlss_45_performance = n == 2;
        self.dlss_balanced = n == 1;
    }
    pub fn quality_name(&self) -> &'static str {
        match self.quality_step() {
            0 => "Quality",
            1 => "Balanced",
            _ => "Performance",
        }
    }
    /// Options that only act on lit surfaces: with Lighting off they change nothing.
    pub fn needs_lighting(n: usize) -> bool {
        matches!(n, 1 | 2 | 6 | 12)
    }
    /// True when option `n` currently has no effect because Lighting is off.
    pub fn inactive(&self, n: usize) -> bool {
        !self.lighting && Self::needs_lighting(n)
    }
    pub fn label(&self, n: usize) -> String {
        let percent = match n {
            NEURAL_INTENSITY => Some(self.neural_intensity),
            NEURAL_TONE => Some(self.neural_tone),
            NEURAL_STRUCTURE => Some(self.neural_structure),
            _ => None,
        };
        if let Some(level) = percent {
            return format!("{}: {}%", LABELS[n], level);
        }
        let value = match n {
            NEURAL_STYLE => ["A", "B", "C"][self.neural_style.min(2) as usize],
            ASCII_DENSITY => ["Coarse", "Medium", "Fine"][self.ascii_density.min(2) as usize],
            14 => {
                if self.dlss_45_performance {
                    "Performance"
                } else {
                    "Quality"
                }
            }
            15 => {
                if self.dlss_model_45 {
                    "4.5 (M)"
                } else {
                    "4 (K)"
                }
            }
            _ => {
                if self.value(n) {
                    "ON"
                } else {
                    "OFF"
                }
            }
        };
        if self.inactive(n) {
            format!("{}: {} (needs Lighting)", LABELS[n], value)
        } else {
            format!("{}: {}", LABELS[n], value)
        }
    }
    pub fn value(&self, n: usize) -> bool {
        match n {
            0 => self.lighting,
            1 => self.shadows,
            2 => self.ambient_occlusion,
            3 => self.bloom,
            4 => self.fog,
            5 => self.weather_lighting,
            6 => self.local_lights,
            7 => self.anti_aliasing,
            8 => self.weather_particles,
            9 => self.distortion,
            10 => self.liquid_animation,
            11 => self.dlss,
            12 => self.ray_tracing,
            13 => self.frame_generation,
            14 => self.dlss_45_performance,
            15 => self.dlss_model_45,
            NEURAL_MODE => self.neural_rendering,
            ASCII_MODE => self.ascii_mode,
            _ => panic!("Invalid graphics setting"),
        }
    }
    pub fn toggle(&mut self, n: usize) {
        if n == ASCII_DENSITY {
            self.ascii_density = (self.ascii_density + 1) % 3;
            return;
        }
        let percent = match n {
            NEURAL_INTENSITY => Some(&mut self.neural_intensity),
            NEURAL_TONE => Some(&mut self.neural_tone),
            NEURAL_STRUCTURE => Some(&mut self.neural_structure),
            _ => None,
        };
        if let Some(level) = percent {
            *level = if *level >= 100 {
                0
            } else {
                level.saturating_add(25).min(100)
            };
            return;
        }
        if n == NEURAL_STYLE {
            self.neural_style = (self.neural_style + 1) % 3;
            return;
        }
        let p = match n {
            NEURAL_MODE => &mut self.neural_rendering,
            0 => &mut self.lighting,
            1 => &mut self.shadows,
            2 => &mut self.ambient_occlusion,
            3 => &mut self.bloom,
            4 => &mut self.fog,
            5 => &mut self.weather_lighting,
            6 => &mut self.local_lights,
            7 => &mut self.anti_aliasing,
            8 => &mut self.weather_particles,
            9 => &mut self.distortion,
            10 => &mut self.liquid_animation,
            11 => &mut self.dlss,
            12 => &mut self.ray_tracing,
            13 => &mut self.frame_generation,
            14 => &mut self.dlss_45_performance,
            15 => &mut self.dlss_model_45,
            ASCII_MODE => &mut self.ascii_mode,
            _ => panic!("Invalid graphics setting"),
        };
        *p = !*p;
    }
}
pub const ASCII_MODE: usize = 16;
pub const ASCII_DENSITY: usize = 17;
pub const NEURAL_MODE: usize = 18;
pub const NEURAL_INTENSITY: usize = 19;
pub const NEURAL_TONE: usize = 20;
pub const NEURAL_STRUCTURE: usize = 21;
pub const NEURAL_STYLE: usize = 22;
pub const LABELS: [&str; 23] = [
    "Lighting",
    "Shadows",
    "Ambient occlusion",
    "Bloom",
    "Atmospheric haze",
    "Weather / moon lighting",
    "Torches / lava / glowstone",
    "Anti-aliasing (FXAA)",
    "Weather particles",
    "Teleport distortion",
    "Animated liquids",
    "DLSS upscaling",
    "Ray tracing (Solari)",
    "NVIDIA frame generation (2x)",
    "DLSS resolution (RT off)",
    "DLSS SR model (RT off)",
    "ASCII mode",
    "ASCII glyph density",
    "DLSS 5 Neural Rendering",
    "Neural intensity",
    "Local tone",
    "Local structure",
    "Neural style",
];

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn neural_appearance_survives_reload_and_old_saves_keep_the_effect_off() {
        let mut settings = GraphicsSettings::from_json(r#"{"ascii_mode":true}"#).unwrap();
        assert!(!settings.neural_rendering);
        for id in [
            NEURAL_MODE,
            NEURAL_INTENSITY,
            NEURAL_TONE,
            NEURAL_STRUCTURE,
            NEURAL_STYLE,
        ] {
            settings.toggle(id);
        }
        let saved =
            GraphicsSettings::from_json(&serde_json::to_string(&settings).unwrap()).unwrap();
        assert!(saved.neural_rendering && saved.ascii_mode);
        assert_eq!(
            (
                saved.neural_intensity,
                saved.neural_tone,
                saved.neural_structure,
                saved.neural_style
            ),
            (75, 50, 75, 1)
        );
        let out_of_range =
            GraphicsSettings::from_json(r#"{"neural_style":255,"neural_intensity":201}"#).unwrap();
        assert_eq!(
            (out_of_range.neural_style, out_of_range.neural_intensity),
            (2, 100)
        );
    }

    #[test]
    fn options_that_need_lighting_say_so_only_while_it_is_off() {
        let mut s = GraphicsSettings::default();
        s.lighting = false;
        assert!(s.label(1).ends_with("(needs Lighting)"));
        assert!(!s.label(3).contains("needs Lighting"));
        s.lighting = true;
        assert!(!s.label(1).contains("needs Lighting"));
    }
    #[test]
    fn all_slider_stops_roundtrip_without_affecting_ray_tracing() {
        for step in 0..3 {
            let mut s = GraphicsSettings::default();
            s.ray_tracing = true;
            s.set_quality_step(step);
            let loaded = GraphicsSettings::from_json(&serde_json::to_string(&s).unwrap()).unwrap();
            assert_eq!(loaded.quality_step(), step);
            assert!(loaded.ray_tracing);
            assert!(loaded.dlss_model_45);
        }
    }
    #[test]
    fn old_performance_setting_migrates_to_model_m_and_quality_is_independent() {
        let mut value = serde_json::to_value(GraphicsSettings::default()).unwrap();
        value.as_object_mut().unwrap().remove("dlss_model_45");
        value["dlss_45_performance"] = true.into();
        let mut settings = GraphicsSettings::from_json(&value.to_string()).unwrap();
        assert!(settings.dlss_model_45);
        settings.toggle(14);
        assert!(!settings.dlss_45_performance);
        assert!(settings.dlss_model_45);
        assert!(settings.label(14).ends_with("Quality"));
    }
    #[test]
    fn a_save_missing_any_field_keeps_the_other_choices() {
        let mut old = serde_json::to_value(GraphicsSettings {
            bloom: false,
            ..GraphicsSettings::default()
        })
        .unwrap();
        old.as_object_mut().unwrap().remove("shadows");
        old.as_object_mut().unwrap().remove("ascii_mode");
        let restored = GraphicsSettings::from_json(&old.to_string()).unwrap();
        assert!(!restored.ascii_mode);
        assert!(!restored.bloom, "saved choice kept");
        assert!(restored.shadows, "missing field uses its default");
    }
    #[test]
    fn settings_from_before_frame_generation_keep_user_preferences() {
        let mut old = serde_json::to_value(GraphicsSettings::default()).unwrap();
        old.as_object_mut().unwrap().remove("frame_generation");
        old.as_object_mut().unwrap().remove("dlss_45_performance");
        old["bloom"] = false.into();
        old["dlss"] = false.into();
        let restored: GraphicsSettings = serde_json::from_value(old).unwrap();
        assert!(!restored.frame_generation);
        assert!(!restored.dlss_45_performance);
        assert!(!restored.bloom);
        assert!(!restored.dlss);
        assert!(restored.shadows);
    }
    #[test]
    fn graphics_switches_roundtrip_and_are_independent() {
        let mut s = GraphicsSettings::default();
        s.ray_tracing = true;
        s.frame_generation = true;
        s.ascii_mode = true;
        s.dlss_45_performance = true;
        s.dlss_model_45 = true;
        for i in 0..=ASCII_MODE {
            s.toggle(i);
            assert!(!s.value(i));
        }
        let json = serde_json::to_string(&s).unwrap();
        let restored: GraphicsSettings = serde_json::from_str(&json).unwrap();
        for i in 0..=ASCII_MODE {
            assert!(!restored.value(i));
        }
        s.toggle(0);
        assert!(s.lighting);
        assert!(!s.shadows);
    }
}
