//! Persistent preferences: options, controls and the last help page viewed.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::bindings::Bindings;

/// Volumes run 0..=VOLUME_MAX.
pub const VOLUME_MAX: u8 = 10;
pub const WINDOW_SCALE_MAX: u8 = 4;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Help page shown when the help screen opens: 0 = controls, 1..=4 = heroes.
    pub help_page: usize,
    pub music_volume: u8,
    pub sfx_volume: u8,
    pub voice_volume: u8,
    pub screen_shake: bool,
    /// How long speech bubbles stay up.
    pub text_speed: TextSpeed,
    pub fullscreen: bool,
    /// Windowed size as a multiple of 640x360.
    pub window_scale: u8,
    pub controls: Bindings,
    /// The save slot Continue picks up (0-based).
    pub last_slot: Option<usize>,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings {
            help_page: 0,
            music_volume: 8,
            sfx_volume: 8,
            voice_volume: 8,
            screen_shake: true,
            text_speed: TextSpeed::Normal,
            fullscreen: false,
            window_scale: 2,
            controls: Bindings::default(),
            last_slot: None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextSpeed {
    Slow,
    #[default]
    Normal,
    Fast,
}

impl TextSpeed {
    pub const ALL: [TextSpeed; 3] = [TextSpeed::Slow, TextSpeed::Normal, TextSpeed::Fast];

    /// How long bubbles stay up, as a percentage of normal.
    pub fn hold_percent(self) -> i32 {
        match self {
            TextSpeed::Slow => 175,
            TextSpeed::Normal => 100,
            TextSpeed::Fast => 60,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            TextSpeed::Slow => "SLOW",
            TextSpeed::Normal => "NORMAL",
            TextSpeed::Fast => "FAST",
        }
    }
}

impl Settings {
    /// Read `path`; a missing or unreadable file gives the defaults, and out-of-range values
    /// or broken bindings are repaired.
    pub fn load(path: &Path) -> Settings {
        let mut s: Settings =
            std::fs::read_to_string(path).ok().and_then(|s| ron::from_str(&s).ok()).unwrap_or_default();
        s.sanitize();
        s
    }

    pub fn sanitize(&mut self) {
        for v in [&mut self.music_volume, &mut self.sfx_volume, &mut self.voice_volume] {
            *v = (*v).min(VOLUME_MAX);
        }
        self.window_scale = self.window_scale.clamp(1, WINDOW_SCALE_MAX);
        self.last_slot = self.last_slot.filter(|n| *n < crate::saves::SLOTS);
        self.controls.sanitize();
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()).map_err(|e| e.to_string())?;
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(path, text + "\n").map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Per-user settings file: `~/Library/Application Support/golds-gains/settings.ron` on macOS,
/// `%APPDATA%\golds-gains\settings.ron` on Windows, `$XDG_CONFIG_HOME` (or `~/.config`) elsewhere.
pub fn default_path() -> Option<PathBuf> {
    let env = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let base = if cfg!(target_os = "macos") {
        env("HOME").map(|h| h.join("Library").join("Application Support"))
    } else if cfg!(windows) {
        env("APPDATA")
    } else {
        env("XDG_CONFIG_HOME").or_else(|| env("HOME").map(|h| h.join(".config")))
    };
    base.map(|b| b.join("golds-gains").join("settings.ron"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_and_tolerates_bad_files() {
        let dir = std::env::current_exe().unwrap().with_file_name("gg-test-settings");
        let path = dir.join("nested").join("settings.ron");
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(Settings::load(&path), Settings::default(), "missing file");
        let mut controls = Bindings::default();
        controls.rebind(whey_view::glyph::DeviceKind::KeysB, crate::bindings::Bind::Jump, "Space").unwrap_err();
        controls.rebind(whey_view::glyph::DeviceKind::KeysB, crate::bindings::Bind::Jump, "End").unwrap();
        let mine = Settings {
            help_page: 3,
            music_volume: 0,
            sfx_volume: 10,
            voice_volume: 4,
            screen_shake: false,
            text_speed: TextSpeed::Slow,
            fullscreen: true,
            window_scale: 3,
            controls,
            last_slot: Some(2),
        };
        mine.save(&path).unwrap();
        assert_eq!(Settings::load(&path), mine);
        std::fs::write(&path, "not ron at all").unwrap();
        assert_eq!(Settings::load(&path), Settings::default(), "corrupt file");
        std::fs::write(&path, "()").unwrap();
        assert_eq!(Settings::load(&path), Settings::default(), "missing fields use defaults");
        std::fs::write(&path, "(help_page: 2)").unwrap();
        assert_eq!(Settings::load(&path), Settings { help_page: 2, ..Settings::default() }, "an old file");
        std::fs::write(&path, "(sfx_volume: 99, window_scale: 0, last_slot: Some(7), future_option: true)").unwrap();
        let s = Settings::load(&path);
        assert_eq!((s.sfx_volume, s.window_scale, s.last_slot), (VOLUME_MAX, 1, None), "out of range");
    }
}
