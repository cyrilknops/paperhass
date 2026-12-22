//! The house config, read from Home Assistant.
//!
//! The PaperHass Dashboard integration serves the house config as JS constants in
//! `/paperhass_dashboard/house.js`. We download that file, cut out the "house config" block and
//! run it in boa (a JS engine in Rust: no network, no DOM, no file access), then read the
//! constants as JSON. A custom panel file with the same block (`panel_path` in config.toml) works
//! too. So the tablet and Home Assistant always use the same labels, scripts and entities.

use anyhow::{anyhow, bail, Context, Result};
use boa_engine::{Context as JsContext, Source as JsSource};
use regex::{Regex, RegexBuilder};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

/// The PaperHass Dashboard integration's address (0.1.1+).
pub const OWN_PATH: &str = "/paperhass_dashboard/house.js";
/// The integration writes `const APP_VERSION = "paperhass-dashboard <version>"`.
const DASHBOARD_MARK: &str = "paperhass-dashboard";
const BLOCK_START: &str =
    "// ------------------------------------------------------------------ house config";
const BLOCK_END: &str =
    "// ------------------------------------------------------------------ helpers";
const MAX_SIZE: u64 = 8 * 1024 * 1024;

/// Constants we read. Regexes are exported as `{source, flags}`.
const KEYS: &[&str] = &[
    "APP_VERSION",
    "LANG",
    "AREA_NL",
    "FLOORS",
    "HIDE_AREAS",
    "ROOM_TEMP",
    "EXTRA_IN_ROOM",
    "HIDE_ENTITIES",
    "ALWAYS_ON",
    "HOUSE_IGNORE",
    "LIGHT_SWITCHES",
    "LABELS",
    "LABEL_RULES",
    "RELAY_LIGHTS",
    "POWER_LIGHTS",
    "BOILER",
    "E",
    "GARAGE_STATES",
    "EXCLUDE_RE",
    "EXCLUDE_PLATFORMS",
    "ROBOT",
    "ROOM_DOMAINS",
    "LIGHTLIKE",
    "SNEL",
    "VIEWS",
    "WEATHER",
    "DAYS",
    "MONTHS",
    "KAON_RE",
    "INT_WORDS",
    "PANEL",
];

/// Cut the config block out of the panel source.
pub fn extract_block(src: &str) -> Result<&str> {
    let start = src
        .find(BLOCK_START)
        .ok_or_else(|| anyhow!("house config: 'house config' block not found"))?;
    let end = src[start..]
        .find(BLOCK_END)
        .map(|e| start + e)
        .ok_or_else(|| anyhow!("house config: 'helpers' marker not found"))?;
    Ok(&src[start..end])
}

/// Run the block in boa and return the constants as JSON.
pub fn evaluate(src: &str) -> Result<Value> {
    let block = extract_block(src)?;
    let version = src
        .lines()
        .find(|l| l.starts_with("const APP_VERSION"))
        .map(|l| l.to_string())
        .unwrap_or_else(|| "const APP_VERSION = '';".into());
    let export = KEYS
        .iter()
        .map(|k| format!("{k}: (typeof {k} === 'undefined' ? null : __x({k}))"))
        .collect::<Vec<_>>()
        .join(",\n");
    let script = format!(
        "{version}\n{block}\n;\nfunction __x(v) {{ return JSON.parse(JSON.stringify(v, (k, x) => x instanceof RegExp ? {{ source: x.source, flags: x.flags }} : x)); }}\nJSON.stringify({{\n{export}\n}});"
    );
    let mut ctx = JsContext::default();
    ctx.runtime_limits_mut().set_loop_iteration_limit(1_000_000);
    ctx.runtime_limits_mut().set_recursion_limit(512);
    let out = ctx
        .eval(JsSource::from_bytes(script.as_bytes()))
        .map_err(|e| anyhow!("house config script failed: {e}"))?;
    let text = out
        .to_string(&mut ctx)
        .map_err(|e| anyhow!("house config: {e}"))?
        .to_std_string_escaped();
    let v: Value = serde_json::from_str(&text).context("house config is not JSON")?;
    if v["E"].is_null() || v["LABELS"].is_null() {
        bail!("house config is missing E or LABELS");
    }
    Ok(v)
}

/// Download a house config file from HA (blocking; call in spawn_blocking). The token is sent along:
/// the PaperHass Dashboard integration needs it, a static panel file ignores it.
pub fn download(base_url: &str, token: &str, path: &str) -> Result<String> {
    let url = format!("{}{}", base_url.trim_end_matches('/'), path);
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(20))
        .build();
    let resp = agent
        .get(&url)
        .set("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(|e| anyhow!("GET {url}: {e}"))?;
    let mut body = String::new();
    use std::io::Read;
    resp.into_reader()
        .take(MAX_SIZE)
        .read_to_string(&mut body)?;
    Ok(body)
}

/// Where a house config comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// A custom panel file (`panel_path` in config.toml).
    Panel,
    /// The PaperHass Dashboard integration.
    Dashboard,
}

impl Source {
    pub fn key(self) -> &'static str {
        match self {
            Source::Panel => "panel",
            Source::Dashboard => "dashboard",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Source::Panel => "Custom panel",
            Source::Dashboard => "PaperHass Dashboard",
        }
    }
    fn other(self) -> Source {
        match self {
            Source::Panel => Source::Dashboard,
            Source::Dashboard => Source::Panel,
        }
    }
}

/// The house config that is used, and what else HA has.
#[derive(Debug, Clone)]
pub struct Loaded {
    pub config: Value,
    pub used: Source,
    /// The configs HA serves now (empty when we run from the cache).
    pub available: Vec<Source>,
    /// A short text for the screen, e.g. when the chosen config is not there.
    pub note: Option<String>,
}

/// Is this file made by the PaperHass Dashboard integration?
pub fn is_dashboard(src: &str) -> bool {
    src.lines()
        .find(|l| l.starts_with("const APP_VERSION"))
        .is_some_and(|l| l.contains(DASHBOARD_MARK))
}

/// Sort the downloaded files. A file is told by its APP_VERSION, not by its address: a
/// `panel_path` can point to a file of the integration too.
pub fn sort(file: Option<String>, own: Option<String>) -> (Option<String>, Option<String>) {
    let (mut panel, mut dash) = (None, own);
    if let Some(src) = file {
        if is_dashboard(&src) {
            dash = dash.or(Some(src));
        } else {
            panel = Some(src);
        }
    }
    (panel, dash)
}

/// Pick the config: the chosen one if HA has it, else the other one (with a note).
/// `pref`: "" = auto (the custom panel first), "panel" or "dashboard".
pub fn choose(pref: &str, panel: bool, dash: bool) -> Option<(Source, Option<String>)> {
    let want = match pref {
        "dashboard" => Some(Source::Dashboard),
        "panel" => Some(Source::Panel),
        _ => None,
    };
    let has = |s: Source| match s {
        Source::Panel => panel,
        Source::Dashboard => dash,
    };
    match want {
        Some(w) if has(w) => Some((w, None)),
        Some(w) if has(w.other()) => Some((
            w.other(),
            Some(format!(
                "{} is not found in Home Assistant: PaperHass uses {}.",
                w.name(),
                w.other().name()
            )),
        )),
        Some(_) => None,
        None if panel => Some((Source::Panel, None)),
        None if dash => Some((Source::Dashboard, None)),
        None => None,
    }
}

fn cache_file(cache: &Path, s: Source) -> std::path::PathBuf {
    match s {
        Source::Panel => cache.with_file_name("house-panel.json"),
        Source::Dashboard => cache.to_path_buf(),
    }
}

/// Download both addresses + choose + evaluate, with a cache file per source for offline starts.
pub fn load(
    base_url: &str,
    token: &str,
    panel_path: &str,
    pref: &str,
    cache: &Path,
) -> Result<Loaded> {
    let get = |path: &str| match download(base_url, token, path) {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("[house] {e:#}");
            None
        }
    };
    let panel_path = panel_path.trim();
    let panel = if panel_path.is_empty() {
        None
    } else {
        get(panel_path)
    };
    let (panel, dash) = sort(panel, get(OWN_PATH));
    let mut available = vec![];
    if panel.is_some() {
        available.push(Source::Panel);
    }
    if dash.is_some() {
        available.push(Source::Dashboard);
    }
    if let Some((used, note)) = choose(pref, panel.is_some(), dash.is_some()) {
        let src = if used == Source::Panel { panel } else { dash };
        match evaluate(src.as_deref().unwrap_or_default()) {
            Ok(v) => {
                let file = cache_file(cache, used);
                if let Some(d) = file.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                let _ = std::fs::write(&file, serde_json::to_vec(&v)?);
                return Ok(Loaded {
                    config: v,
                    used,
                    available,
                    note,
                });
            }
            Err(e) => eprintln!("[house] {}: {e:#}", used.name()),
        }
    }
    // offline (or a broken file): the cache of the chosen source, else of the other one
    let first = choose(pref, true, true)
        .map(|(s, _)| s)
        .unwrap_or(Source::Dashboard);
    for s in [first, first.other()] {
        let file = cache_file(cache, s);
        if let Ok(text) = std::fs::read_to_string(&file) {
            eprintln!("[house] using cache {}", file.display());
            return Ok(Loaded {
                config: serde_json::from_str(&text)?,
                used: s,
                available: vec![],
                note: None,
            });
        }
    }
    bail!("no house config in Home Assistant (PaperHass Dashboard or custom panel) and no cache")
}

/// A JS regex exported as {source, flags} → Rust regex.
pub fn js_regex(v: &Value) -> Option<Regex> {
    let src = v["source"].as_str()?;
    let flags = v["flags"].as_str().unwrap_or("");
    RegexBuilder::new(src)
        .case_insensitive(flags.contains('i'))
        .build()
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) const SAMPLE: &str = include_str!("../../tests/fixtures/panel-sample.js");

    #[test]
    fn evaluates_sample_panel() {
        let v = evaluate(SAMPLE).unwrap();
        assert_eq!(v["APP_VERSION"], "2026.11.23");
        assert_eq!(v["LABELS"]["switch.sample_251"], "Plafondlicht");
        assert_eq!(v["E"]["weather"], "weather.home");
        assert_eq!(v["SNEL"][0]["s"], "script.beneden_uit");
        assert_eq!(v["SNEL"][2]["doel"]["switch.sample_257"], 0); // built with Object.fromEntries
        assert_eq!(v["LIGHTLIKE"]["flags"], "i");
        assert!(js_regex(&v["LIGHTLIKE"]).unwrap().is_match("Light Ceiling"));
        assert!(v["PANEL"].is_object());
        assert!(v["MISSING"].is_null());
    }

    #[test]
    fn tells_the_two_files_apart() {
        let dash = "const APP_VERSION = \"paperhass-dashboard 0.1.1\";\n";
        assert!(is_dashboard(dash));
        assert!(!is_dashboard(SAMPLE));
        // a panel_path that points to the integration's file is not a second config
        let (t, d) = sort(Some(dash.into()), None);
        assert!(t.is_none() && d.is_some());
        let (t, d) = sort(Some(dash.into()), Some(dash.into()));
        assert!(t.is_none() && d.is_some());
        // both installed
        let (t, d) = sort(Some(SAMPLE.into()), Some(dash.into()));
        assert!(t.is_some() && d.is_some());
    }

    #[test]
    fn choice_and_fallback() {
        assert_eq!(choose("", true, true), Some((Source::Panel, None)));
        assert_eq!(choose("", false, true), Some((Source::Dashboard, None)));
        assert_eq!(
            choose("dashboard", true, true),
            Some((Source::Dashboard, None))
        );
        assert_eq!(choose("panel", true, true), Some((Source::Panel, None)));
        let (s, note) = choose("dashboard", true, false).unwrap();
        assert_eq!(s, Source::Panel);
        assert_eq!(
            note.unwrap(),
            "PaperHass Dashboard is not found in Home Assistant: PaperHass uses Custom panel."
        );
        assert_eq!(choose("panel", false, false), None);
        assert_eq!(choose("", false, false), None);
    }

    #[test]
    fn missing_markers_fail() {
        assert!(evaluate("const A = 1;").is_err());
    }

    #[test]
    fn endless_loop_is_stopped() {
        let src = format!("{BLOCK_START}\nwhile (true) {{}}\n{BLOCK_END}\n");
        assert!(evaluate(&src).is_err());
    }

    /// Runs only when PAPERHASS_PANEL_FILE points to a real panel file (never committed).
    #[test]
    fn real_panel_if_present() {
        let Ok(p) = std::env::var("PAPERHASS_PANEL_FILE") else {
            return;
        };
        let Ok(src) = std::fs::read_to_string(p) else {
            return;
        };
        let v = evaluate(&src).unwrap();
        assert!(v["LABELS"].as_object().unwrap().len() > 30);
        assert!(v["SNEL"].as_array().unwrap().len() >= 5);
        assert!(v["ROBOT"]["naam"].as_str().is_some_and(|n| !n.is_empty()));
    }
}
