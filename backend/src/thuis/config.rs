//! The Thuis panel config, read from Home Assistant.
//!
//! The Thuis panel (`thuis_app` integration) keeps its house config as JS constants at the top of
//! `/thuis_app/thuis-app.js`. We download that file, cut out the "house config" block and run it in
//! boa (a JS engine in Rust: no network, no DOM, no file access), then read the constants as JSON.
//! So the tablet and the Thuis panel always use the same labels, scripts and entities.

use anyhow::{anyhow, bail, Context, Result};
use boa_engine::{Context as JsContext, Source};
use regex::{Regex, RegexBuilder};
use serde_json::Value;
use std::path::Path;
use std::time::Duration;

pub const PANEL_PATH: &str = "/thuis_app/thuis-app.js";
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
        .ok_or_else(|| anyhow!("Thuis panel: 'house config' block not found"))?;
    let end = src[start..]
        .find(BLOCK_END)
        .map(|e| start + e)
        .ok_or_else(|| anyhow!("Thuis panel: 'helpers' marker not found"))?;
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
        .eval(Source::from_bytes(script.as_bytes()))
        .map_err(|e| anyhow!("Thuis config script failed: {e}"))?;
    let text = out
        .to_string(&mut ctx)
        .map_err(|e| anyhow!("Thuis config: {e}"))?
        .to_std_string_escaped();
    let v: Value = serde_json::from_str(&text).context("Thuis config is not JSON")?;
    if v["E"].is_null() || v["LABELS"].is_null() {
        bail!("Thuis config is missing E or LABELS");
    }
    Ok(v)
}

/// Download the panel file from HA (blocking; call in spawn_blocking). The token is sent along:
/// the PaperHass Dashboard integration needs it, the Thuis panel's static file ignores it.
pub fn download(base_url: &str, token: &str) -> Result<String> {
    let url = format!("{}{}", base_url.trim_end_matches('/'), PANEL_PATH);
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

/// Download + evaluate, with a cache file for offline starts.
pub fn load(base_url: &str, token: &str, cache: &Path) -> Result<Value> {
    match download(base_url, token).and_then(|src| evaluate(&src)) {
        Ok(v) => {
            if let Some(d) = cache.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = std::fs::write(cache, serde_json::to_vec(&v)?);
            Ok(v)
        }
        Err(e) => {
            eprintln!("[thuis] {e:#}; trying cache {}", cache.display());
            let text = std::fs::read_to_string(cache).map_err(|_| e)?;
            Ok(serde_json::from_str(&text)?)
        }
    }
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

    pub(crate) const SAMPLE: &str = include_str!("../../tests/fixtures/thuis-sample.js");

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
    fn missing_markers_fail() {
        assert!(evaluate("const A = 1;").is_err());
    }

    #[test]
    fn endless_loop_is_stopped() {
        let src = format!("{BLOCK_START}\nwhile (true) {{}}\n{BLOCK_END}\n");
        assert!(evaluate(&src).is_err());
    }

    /// Runs only on a machine that has the real panel file next to the repo (never committed).
    #[test]
    fn real_panel_if_present() {
        let p = concat!(env!("CARGO_MANIFEST_DIR"), "/../../thuis/thuis-app.js");
        let Ok(src) = std::fs::read_to_string(p) else {
            return;
        };
        let v = evaluate(&src).unwrap();
        assert!(v["LABELS"].as_object().unwrap().len() > 30);
        assert!(v["SNEL"].as_array().unwrap().len() >= 5);
        assert!(v["ROBOT"]["naam"].as_str().is_some_and(|n| !n.is_empty()));
    }
}
