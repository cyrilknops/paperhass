use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const DEFAULT_PATH: &str = "/home/root/.config/paperhass/config.toml";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Config {
    /// Base URL, e.g. "https://ha.example.com"
    pub url: String,
    /// Long-lived access token. Never logged.
    pub token: String,
    /// Lovelace url_path. Empty or "lovelace" = default dashboard.
    #[serde(default)]
    pub dashboard: String,
    /// Calendars shown in the agenda. Empty = all calendar.* entities.
    #[serde(default)]
    pub calendars: Vec<String>,
    /// Calendars that the add-event form may write to.
    #[serde(default)]
    pub writable: Vec<String>,
    /// Minimum time between two screen updates, in milliseconds.
    #[serde(default = "default_throttle")]
    pub throttle_ms: u64,
    /// Turn the UI on the portrait screen: 0 (portrait), 90 or 270 (landscape).
    #[serde(default = "default_rotation")]
    pub rotation: u32,
    /// First day of the week in the month view: 1 = Monday (default), 0 = Sunday.
    #[serde(default = "default_week_start")]
    pub week_start: u32,
    /// House config for the Dashboard design: "" = auto (custom panel first), "panel" or "dashboard".
    #[serde(default)]
    pub house_config: String,
    /// Optional: the URL path of your own panel file with the same "house config" block
    /// (e.g. "/my_panel/panel.js"). Empty: only the PaperHass Dashboard integration.
    #[serde(default)]
    pub panel_path: String,
}

fn default_week_start() -> u32 {
    1
}

fn default_rotation() -> u32 {
    90
}

fn default_throttle() -> u64 {
    2000
}

impl std::fmt::Display for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "url={} dashboard={:?} token=<{} chars>",
            self.url,
            self.dashboard,
            self.token.len()
        )
    }
}

pub fn path() -> PathBuf {
    std::env::var_os("PAPERHASS_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(DEFAULT_PATH))
}

impl Config {
    pub fn parse(text: &str) -> Result<Self> {
        let c: Config = toml::from_str(text).context("config.toml is not valid")?;
        c.validate()?;
        Ok(c)
    }

    pub fn validate(&self) -> Result<()> {
        if !(self.url.starts_with("https://") || self.url.starts_with("http://")) {
            bail!("url must start with https:// or http://");
        }
        if self.token.trim().is_empty() {
            bail!("token is empty");
        }
        Ok(())
    }

    pub fn load(p: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(p).with_context(|| format!("cannot read {}", p.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if let Ok(m) = std::fs::metadata(p) {
                if m.permissions().mode() & 0o077 != 0 {
                    eprintln!(
                        "[config] warning: {} is readable by others; run chmod 600",
                        p.display()
                    );
                }
            }
        }
        Self::parse(&text)
    }

    pub fn save(&self, p: &Path) -> Result<()> {
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = p.with_extension("toml.tmp");
        std::fs::write(&tmp, toml::to_string_pretty(self)?)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))?;
        }
        std::fs::rename(&tmp, p)?;
        Ok(())
    }

    /// WebSocket URL derived from `url`.
    pub fn ws_url(&self) -> String {
        let base = self.url.trim_end_matches('/');
        let base = if let Some(rest) = base.strip_prefix("https://") {
            format!("wss://{rest}")
        } else if let Some(rest) = base.strip_prefix("http://") {
            format!("ws://{rest}")
        } else {
            base.to_string()
        };
        format!("{base}/api/websocket")
    }

    /// `url_path` for `lovelace/config`, or None for the default dashboard.
    pub fn dashboard_path(&self) -> Option<&str> {
        match self.dashboard.trim() {
            "" | "lovelace" => None,
            p => Some(p),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
url = "https://ha.example.com/"
token = "abc"
dashboard = "tablet"
calendars = ["calendar.family"]
"#;

    #[test]
    fn parses_and_defaults() {
        let c = Config::parse(SAMPLE).unwrap();
        assert_eq!(c.ws_url(), "wss://ha.example.com/api/websocket");
        assert_eq!(c.dashboard_path(), Some("tablet"));
        assert!(c.writable.is_empty());
        assert_eq!(c.throttle_ms, 2000);
        assert_eq!(c.week_start, 1); // Monday when not set
    }

    #[test]
    fn http_and_default_dashboard() {
        let c = Config::parse("url='http://10.0.0.2:8123'\ntoken='t'").unwrap();
        assert_eq!(c.ws_url(), "ws://10.0.0.2:8123/api/websocket");
        assert_eq!(c.dashboard_path(), None);
    }

    #[test]
    fn rejects_bad_values() {
        assert!(Config::parse("url='ha.local'\ntoken='t'").is_err());
        assert!(Config::parse("url='https://x'\ntoken=' '").is_err());
    }

    #[test]
    fn display_hides_token() {
        let c = Config::parse(SAMPLE).unwrap();
        assert!(!format!("{c}").contains("abc"));
    }

    #[test]
    fn save_round_trip() {
        let dir = std::env::temp_dir().join(format!("paperhass-test-{}", std::process::id()));
        let p = dir.join("config.toml");
        let c = Config::parse(SAMPLE).unwrap();
        c.save(&p).unwrap();
        assert_eq!(Config::load(&p).unwrap(), c);
        std::fs::remove_dir_all(dir).ok();
    }
}
