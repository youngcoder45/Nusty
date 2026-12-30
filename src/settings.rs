//! User settings. Stored separately from notes in `settings.json`.

use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::model::{NoteType, TodoStyle};
use crate::storage;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ThemePref {
    Light,
    Dark,
    #[default]
    System,
}

impl ThemePref {
    pub const ALL: [ThemePref; 3] = [ThemePref::Light, ThemePref::Dark, ThemePref::System];

    pub fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "System",
        }
    }

    pub fn resolve_dark(self) -> bool {
        match self {
            Self::Light => false,
            Self::Dark => true,
            Self::System => system_prefers_dark(),
        }
    }
}

fn system_prefers_dark() -> bool {
    if let Ok(theme) = std::env::var("GTK_THEME")
        && theme.to_lowercase().contains("dark")
    {
        return true;
    }
    // The app's original look is dark; keep that when the system is unknown.
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "kebab-case")]
pub enum GlobalMenuMode {
    /// Show File / View / Tools inside the app window.
    #[default]
    InWindow,
    /// Export the menu to the desktop panel (KDE Plasma Global Menu on X11).
    /// Falls back to the in-window menu when the desktop does not accept it.
    SystemPanel,
}

impl GlobalMenuMode {
    pub const ALL: [GlobalMenuMode; 2] = [GlobalMenuMode::InWindow, GlobalMenuMode::SystemPanel];

    pub fn label(self) -> &'static str {
        match self {
            Self::InWindow => "In window",
            Self::SystemPanel => "System panel (KDE Global Menu)",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    // Appearance
    pub theme: ThemePref,
    pub accent: String,
    pub font_size: f32,
    pub line_spacing: f32,
    pub editor_width: f32,
    pub sidebar_width: f32,
    // Editor / notes
    pub sidebar_open: bool,
    pub autosave_ms: u64,
    pub default_note_type: NoteType,
    pub default_todo_style: TodoStyle,
    pub show_word_count: bool,
    pub show_status: bool,
    pub confirm_delete: bool,
    // Menu / toolbar
    pub show_toolbar: bool,
    pub global_menu: GlobalMenuMode,
    // Files
    pub vault_path: String,
    pub date_format: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: ThemePref::System,
            accent: "#2DD4BF".to_string(),
            font_size: 15.0,
            line_spacing: 1.45,
            editor_width: 780.0,
            sidebar_width: 260.0,
            sidebar_open: true,
            autosave_ms: 500,
            default_note_type: NoteType::Document,
            default_todo_style: TodoStyle::Dots,
            show_word_count: true,
            show_status: true,
            confirm_delete: true,
            show_toolbar: false,
            global_menu: GlobalMenuMode::InWindow,
            vault_path: String::new(),
            date_format: "%Y-%m-%d".to_string(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let path = Self::path();
        match fs::read_to_string(&path) {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = Self::path();
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| format!("Failed to serialize settings: {e}"))?;
        storage::atomic_write(&path, &json)
    }

    pub fn path() -> PathBuf {
        storage::data_dir().join("settings.json")
    }

    pub fn vault_dir(&self) -> PathBuf {
        let custom = self.vault_path.trim();
        if custom.is_empty() {
            storage::data_dir().join("vault")
        } else {
            PathBuf::from(shellexpand_home(custom))
        }
    }

    pub fn accent_color(&self) -> eframe::egui::Color32 {
        parse_hex_color(&self.accent).unwrap_or(eframe::egui::Color32::from_rgb(10, 132, 255))
    }
}

/// Expand a leading `~` to the home folder.
pub fn shellexpand_home(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/")
        && let Some(home) = directories::BaseDirs::new().map(|d| d.home_dir().to_path_buf())
    {
        return home.join(rest).to_string_lossy().to_string();
    }
    path.to_string()
}

pub fn parse_hex_color(text: &str) -> Option<eframe::egui::Color32> {
    let hex = text.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(eframe::egui::Color32::from_rgb(r, g, b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_color_parses() {
        let c = parse_hex_color("#0A84FF").unwrap();
        assert_eq!((c.r(), c.g(), c.b()), (10, 132, 255));
        assert!(parse_hex_color("nope").is_none());
    }

    #[test]
    fn settings_round_trip() {
        let s = Settings {
            theme: ThemePref::Dark,
            font_size: 18.0,
            global_menu: GlobalMenuMode::SystemPanel,
            ..Default::default()
        };
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert_eq!(back.theme, ThemePref::Dark);
        assert_eq!(back.font_size, 18.0);
        assert_eq!(back.global_menu, GlobalMenuMode::SystemPanel);
    }
}
