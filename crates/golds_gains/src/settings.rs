//! Small persistent preferences (currently just the last help page viewed).

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Help page shown when the help screen opens: 0 = controls, 1..=4 = heroes.
    pub help_page: usize,
}

impl Settings {
    /// Read `path`; a missing or unreadable file gives the defaults.
    pub fn load(path: &Path) -> Settings {
        std::fs::read_to_string(path).ok().and_then(|s| ron::from_str(&s).ok()).unwrap_or_default()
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
        Settings { help_page: 3 }.save(&path).unwrap();
        assert_eq!(Settings::load(&path).help_page, 3);
        std::fs::write(&path, "not ron at all").unwrap();
        assert_eq!(Settings::load(&path), Settings::default(), "corrupt file");
        std::fs::write(&path, "()").unwrap();
        assert_eq!(Settings::load(&path), Settings::default(), "missing fields use defaults");
    }
}
