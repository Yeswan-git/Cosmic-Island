use cosmic::cosmic_config::{self, cosmic_config_derive::CosmicConfigEntry, CosmicConfigEntry};
use cosmic::iced::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemePalette {
    pub use_custom: bool,
    pub accent: Color,
    pub background: Color,
    pub foreground: Color,
    pub opacity: f32,
}

#[derive(Debug, Clone, Copy)]
pub struct ColorPreset {
    pub name: &'static str,
    pub accent_hex: &'static str,
    pub background_hex: &'static str,
    pub text_hex: &'static str,
    pub bg_opacity: f32,
}

pub const COLOR_PRESETS: [ColorPreset; 6] = [
    ColorPreset {
        name: "COSMIC Sky",
        accent_hex: "#38BDF8",
        background_hex: "#101319",
        text_hex: "#F8FAFC",
        bg_opacity: 0.78,
    },
    ColorPreset {
        name: "Pop Teal",
        accent_hex: "#48B9C7",
        background_hex: "#141A21",
        text_hex: "#F4F7FA",
        bg_opacity: 0.80,
    },
    ColorPreset {
        name: "Emerald Pine",
        accent_hex: "#34D399",
        background_hex: "#0E1714",
        text_hex: "#ECFDF5",
        bg_opacity: 0.78,
    },
    ColorPreset {
        name: "Sunset Amber",
        accent_hex: "#F59E0B",
        background_hex: "#1B1410",
        text_hex: "#FFFBEB",
        bg_opacity: 0.80,
    },
    ColorPreset {
        name: "Violet Dusk",
        accent_hex: "#A78BFA",
        background_hex: "#14111E",
        text_hex: "#F5F3FF",
        bg_opacity: 0.78,
    },
    ColorPreset {
        name: "Rose Frost",
        accent_hex: "#FB7185",
        background_hex: "#1B1115",
        text_hex: "#FFF1F2",
        bg_opacity: 0.76,
    },
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, CosmicConfigEntry)]
#[version = 1]
pub struct IslandConfig {
    pub use_custom_colors: bool,
    pub accent_hex: String,
    pub background_hex: String,
    pub text_hex: String,
    pub bg_opacity: f32,
    pub show_pill_clock: bool,
    pub show_pill_media: bool,
    pub show_pill_timer: bool,
    pub show_pill_reminders: bool,
    pub show_pill_battery: bool,
    pub show_mod_calendar: bool,
    pub show_mod_media: bool,
    pub show_mod_clock_tools: bool,
    pub show_mod_notes: bool,
    pub show_mod_sysmon: bool,
}

impl Default for IslandConfig {
    fn default() -> Self {
        Self {
            use_custom_colors: false,
            accent_hex: "#38BDF8".to_string(),
            background_hex: "#101319".to_string(),
            text_hex: "#F8FAFC".to_string(),
            bg_opacity: 0.78,
            show_pill_clock: true,
            show_pill_media: true,
            show_pill_timer: true,
            show_pill_reminders: true,
            show_pill_battery: true,
            show_mod_calendar: true,
            show_mod_media: true,
            show_mod_clock_tools: true,
            show_mod_notes: true,
            show_mod_sysmon: true,
        }
    }
}

impl IslandConfig {
    pub fn load(app_id: &str) -> (Option<cosmic_config::Config>, Self) {
        let handler = cosmic_config::Config::new(app_id, Self::VERSION).ok();
        let mut config = handler
            .as_ref()
            .map(|h| match Self::get_entry(h) {
                Ok(entry) => entry,
                Err((_errs, partial)) => partial,
            })
            .unwrap_or_default();
        config.sanitize();
        (handler, config)
    }

    pub fn save(&self, handler: &Option<cosmic_config::Config>) {
        if let Some(ref cfg) = handler {
            if let Err(err) = self.write_entry(cfg) {
                tracing::warn!(?err, "failed to persist IslandConfig");
            }
        }
    }

    pub fn sanitize(&mut self) {
        if normalize_hex(&self.accent_hex).is_none() {
            self.accent_hex = "#38BDF8".to_string();
        }
        if normalize_hex(&self.background_hex).is_none() {
            self.background_hex = "#101319".to_string();
        }
        if normalize_hex(&self.text_hex).is_none() {
            self.text_hex = "#F8FAFC".to_string();
        }
        self.bg_opacity = if self.bg_opacity.is_finite() {
            self.bg_opacity.clamp(0.35, 0.98)
        } else {
            0.78
        };
    }

    pub fn apply_preset(&mut self, index: usize) {
        if let Some(preset) = COLOR_PRESETS.get(index) {
            self.use_custom_colors = true;
            self.accent_hex = preset.accent_hex.to_string();
            self.background_hex = preset.background_hex.to_string();
            self.text_hex = preset.text_hex.to_string();
            self.bg_opacity = preset.bg_opacity;
        }
    }

    pub fn palette(&self) -> ThemePalette {
        ThemePalette {
            use_custom: self.use_custom_colors,
            accent: parse_hex_color(&self.accent_hex)
                .unwrap_or_else(|| Color::from_rgb(0.22, 0.74, 0.97)),
            background: parse_hex_color(&self.background_hex)
                .unwrap_or_else(|| Color::from_rgb(0.06, 0.07, 0.10)),
            foreground: parse_hex_color(&self.text_hex).unwrap_or(Color::WHITE),
            opacity: self.bg_opacity.clamp(0.35, 0.98),
        }
    }

    pub fn has_any_popup_module(&self) -> bool {
        self.show_mod_calendar
            || self.show_mod_media
            || self.show_mod_clock_tools
            || self.show_mod_notes
            || self.show_mod_sysmon
    }

    pub fn media_enabled(&self) -> bool {
        self.show_pill_media || self.show_mod_media
    }

    pub fn power_enabled(&self) -> bool {
        self.show_pill_battery || self.show_mod_calendar
    }

    pub fn network_enabled(&self) -> bool {
        self.show_mod_calendar
    }

    pub fn clock_enabled(&self) -> bool {
        self.show_pill_clock
            || self.show_pill_reminders
            || self.show_mod_calendar
            || self.show_mod_clock_tools
    }

    pub fn timer_tools_enabled(&self) -> bool {
        self.show_pill_timer || self.show_mod_clock_tools
    }
}

pub fn normalize_hex(input: &str) -> Option<String> {
    let stripped = input.trim().trim_start_matches('#');
    if stripped.len() != 6 || !stripped.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(format!("#{}", stripped.to_ascii_uppercase()))
}

pub fn parse_hex_color(input: &str) -> Option<Color> {
    let normalized = normalize_hex(input)?;
    let r = u8::from_str_radix(&normalized[1..3], 16).ok()?;
    let g = u8::from_str_radix(&normalized[3..5], 16).ok()?;
    let b = u8::from_str_radix(&normalized[5..7], 16).ok()?;
    Some(Color::from_rgb(
        r as f32 / 255.0,
        g as f32 / 255.0,
        b as f32 / 255.0,
    ))
}
