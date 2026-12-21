//! The "home model": the Thuis panel's rules, applied in Rust, as ready-to-draw sections.
//! Port of thuis-app.js (devices, label, isLight, lightsOn, roomOf, _sec_huis, SNEL, ROBOT …).
//! The QML only draws these sections; it holds no house logic.

use super::config::js_regex;
use super::lang::{self, tr};
use regex::Regex;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

const BAD: &[&str] = &["unavailable", "unknown", "none", ""];

// ------------------------------------------------------------------ registry

#[derive(Debug, Clone, Default)]
pub struct Area {
    pub area_id: String,
    pub name: String,
    pub icon: String,
    pub floor_id: String,
}

#[derive(Debug, Clone, Default)]
pub struct Ent {
    pub area_id: Option<String>,
    pub device_id: Option<String>,
    pub platform: String,
    pub hidden: bool,
    pub category: bool,
}

#[derive(Debug, Default)]
pub struct Registry {
    pub areas: Vec<Area>,
    pub floors: Vec<(String, String, i64)>,
    pub ents: HashMap<String, Ent>,
    pub dev_area: HashMap<String, String>,
    pub user_id: String,
    pub time_zone: String,
}

impl Registry {
    pub fn load(areas: &Value, floors: &Value, devices: &Value, entities: &Value) -> Self {
        let s = |v: &Value, k: &str| v[k].as_str().unwrap_or("").to_string();
        let areas = areas
            .as_array()
            .into_iter()
            .flatten()
            .map(|a| Area {
                area_id: s(a, "area_id"),
                name: s(a, "name"),
                icon: s(a, "icon"),
                floor_id: s(a, "floor_id"),
            })
            .collect();
        let floors = floors
            .as_array()
            .into_iter()
            .flatten()
            .map(|f| {
                (
                    s(f, "floor_id"),
                    s(f, "name"),
                    f["level"].as_i64().unwrap_or(0),
                )
            })
            .collect();
        let dev_area = devices
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|d| Some((s(d, "id"), d["area_id"].as_str()?.to_string())))
            .collect();
        let ents = entities
            .as_array()
            .into_iter()
            .flatten()
            .filter(|e| e["disabled_by"].is_null())
            .map(|e| {
                (
                    s(e, "entity_id"),
                    Ent {
                        area_id: e["area_id"].as_str().map(String::from),
                        device_id: e["device_id"].as_str().map(String::from),
                        platform: s(e, "platform"),
                        hidden: !e["hidden_by"].is_null() || e["hidden"].as_bool() == Some(true),
                        category: !e["entity_category"].is_null(),
                    },
                )
            })
            .collect();
        Registry {
            areas,
            floors,
            ents,
            dev_area,
            ..Default::default()
        }
    }

    pub fn area_of(&self, id: &str) -> Option<&str> {
        let e = self.ents.get(id)?;
        e.area_id.as_deref().or_else(|| {
            e.device_id
                .as_ref()
                .and_then(|d| self.dev_area.get(d))
                .map(|s| s.as_str())
        })
    }
}

// ------------------------------------------------------------------ helpers

#[cfg(test)]
fn nf(v: f64, d: usize) -> String {
    nf_in("nl", v, d)
}

/// A number like the language writes it: nl-BE "1.234,5", en "1,234.5".
fn nf_in(lang: &str, v: f64, d: usize) -> String {
    let (thousands, decimal) = if lang == "en" { (',', '.') } else { ('.', ',') };
    if !v.is_finite() {
        return "–".into();
    }
    let s = format!("{:.*}", d, v);
    let (int, frac) = match s.split_once('.') {
        Some((i, f)) => (i.to_string(), Some(f.to_string())),
        None => (s, None),
    };
    // thousands separator "." like nl-BE
    let neg = int.starts_with('-');
    let digits: Vec<char> = int.trim_start_matches('-').chars().collect();
    let mut out = String::new();
    for (i, c) in digits.iter().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(thousands);
        }
        out.push(*c);
    }
    let mut r = if neg { format!("-{out}") } else { out };
    if let Some(f) = frac {
        r.push(decimal);
        r.push_str(&f);
    }
    r
}

#[cfg(test)]
pub fn watts(w: f64) -> String {
    watts_in("nl", w)
}

fn watts_in(lang: &str, w: f64) -> String {
    if w.abs() >= 1000.0 {
        format!("{} kW", nf_in(lang, w / 1000.0, 1))
    } else {
        format!("{} W", nf_in(lang, (w / 10.0).round() * 10.0, 0))
    }
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

fn strs(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default()
}

// ------------------------------------------------------------------ model

pub struct Home<'a> {
    pub cfg: &'a Value,
    pub reg: &'a Registry,
    pub st: &'a HashMap<String, Value>,
    lightlike: Option<Regex>,
    exclude: Option<Regex>,
    kaon: Option<Regex>,
    int_re: Option<Regex>,
    relay_parts: HashSet<String>,
    lang: &'static str,
}

pub type Sections = BTreeMap<&'static str, Value>;

impl<'a> Home<'a> {
    pub fn new(cfg: &'a Value, reg: &'a Registry, st: &'a HashMap<String, Value>) -> Self {
        let words = strs(&cfg["INT_WORDS"])
            .iter()
            .map(|w| regex::escape(w))
            .collect::<Vec<_>>()
            .join("|");
        let int_re = if words.is_empty() {
            None
        } else {
            Regex::new(&format!(r"\s+(?:{words})(\s|$)")).ok()
        };
        let relay_parts = cfg["RELAY_LIGHTS"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|r| {
                let mut v = vec![r["relay"].as_str().unwrap_or("").to_string()];
                v.extend(strs(&r["lights"]));
                v
            })
            .collect();
        Home {
            cfg,
            reg,
            st,
            lightlike: js_regex(&cfg["LIGHTLIKE"]),
            exclude: js_regex(&cfg["EXCLUDE_RE"]),
            kaon: js_regex(&cfg["KAON_RE"]),
            int_re,
            relay_parts,
            lang: lang::of(cfg),
        }
    }

    fn s(&self, id: &str) -> Option<&Value> {
        self.st.get(id)
    }
    fn state(&self, id: &str) -> &str {
        self.s(id)
            .and_then(|s| s["state"].as_str())
            .unwrap_or("unavailable")
    }
    fn num(&self, id: &str) -> f64 {
        self.state(id).parse::<f64>().unwrap_or(f64::NAN)
    }
    fn e(&self, k: &str) -> &str {
        self.cfg["E"][k].as_str().unwrap_or("")
    }
    fn nf(&self, v: f64, d: usize) -> String {
        nf_in(self.lang, v, d)
    }
    fn watts(&self, w: f64) -> String {
        watts_in(self.lang, w)
    }
    /// The text in the house config's language.
    fn t(&self, key: &str) -> &'static str {
        tr(self.lang, key)
    }
    fn tn(&self, key: &str, n: impl std::fmt::Display) -> String {
        tr(self.lang, key).replace("{n}", &n.to_string())
    }
    /// A configured entity that exists in HA (the tiles of the Thuis design show only these).
    fn has(&self, k: &str) -> bool {
        let id = self.e(k);
        !id.is_empty() && self.s(id).is_some()
    }
    fn in_list(&self, key: &str, id: &str) -> bool {
        self.cfg[key]
            .as_array()
            .map(|a| a.iter().any(|x| x == id))
            .unwrap_or(false)
    }
    fn friendly(&self, id: &str) -> String {
        self.s(id)
            .and_then(|s| s["attributes"]["friendly_name"].as_str())
            .unwrap_or(id)
            .to_string()
    }

    pub fn area_name(&self, area: &str) -> String {
        if let Some(n) = self.cfg["AREA_NL"][area].as_str() {
            return n.into();
        }
        self.reg
            .areas
            .iter()
            .find(|a| a.area_id == area)
            .map(|a| a.name.clone())
            .unwrap_or_else(|| area.into())
    }

    fn is_kaon(&self, id: &str) -> bool {
        self.kaon
            .as_ref()
            .map(|r| r.is_match(&self.friendly(id)))
            .unwrap_or(false)
    }

    pub fn is_light(&self, id: &str) -> bool {
        let d = id.split('.').next().unwrap_or("");
        if d == "light" || self.in_list("LIGHT_SWITCHES", id) || self.relay_parts.contains(id) {
            return true;
        }
        if d != "switch" {
            return false;
        }
        let icon = self
            .s(id)
            .and_then(|s| s["attributes"]["icon"].as_str())
            .unwrap_or("");
        let text = format!("{id} {} {icon}", self.friendly(id));
        self.lightlike
            .as_ref()
            .map(|r| r.is_match(&text))
            .unwrap_or(false)
    }

    pub fn label(&self, id: &str) -> String {
        if let Some(l) = self.cfg["LABELS"][id].as_str() {
            return l.into();
        }
        let mut n = self.friendly(id);
        if let Some(r) = &self.kaon {
            n = r.replace(&n, "").trim().to_string();
        }
        if let Some(r) = &self.int_re {
            let cut = r.replace_all(&n, "$1").to_string();
            if !cut.trim().is_empty() {
                n = cut;
            }
        }
        if let Some(area) = self.reg.area_of(id) {
            let names = [
                self.area_name(area),
                self.reg
                    .areas
                    .iter()
                    .find(|a| a.area_id == area)
                    .map(|a| a.name.clone())
                    .unwrap_or_default(),
            ];
            for w in names.iter().filter(|w| !w.is_empty()) {
                let e = regex::escape(w);
                for pat in [format!(r"(?i)^{e}\s+"), format!(r"(?i)\s+{e}(\s|$)")] {
                    if let Ok(re) = Regex::new(&pat) {
                        let cut = re.replace(&n, "$1").to_string();
                        if !cut.trim().is_empty() {
                            n = cut;
                        }
                    }
                }
            }
        }
        for rule in self.cfg["LABEL_RULES"].as_array().into_iter().flatten() {
            if let (Some(re), Some(to)) = (js_regex(&rule[0]), rule[1].as_str()) {
                n = re.replace(&n, to).to_string();
            }
        }
        cap(n.trim())
    }

    fn state_text(&self, id: &str) -> String {
        let Some(s) = self.s(id) else {
            return "–".into();
        };
        let d = id.split('.').next().unwrap_or("");
        let st = s["state"].as_str().unwrap_or("");
        let a = &s["attributes"];
        if st == "unavailable" {
            return self.t("unavailable").into();
        }
        if d == "light" && st == "on" {
            if let Some(b) = a["brightness"].as_f64() {
                return format!("{}%", (b / 2.55).round());
            }
        }
        // state -> text key, per domain
        let m: &[&str] = match d {
            "cover" => &["open", "closed", "opening", "closing", "stopped"],
            "media_player" => &["playing", "paused", "idle", "off", "on", "standby"],
            "vacuum" => &["docked", "cleaning", "returning", "idle", "paused", "error"],
            _ => &["on", "off"],
        };
        if d == "media_player" && st == "playing" {
            if let Some(t) = a["media_title"].as_str() {
                return self.tn("playing_title", t);
            }
        }
        if m.contains(&st) {
            self.t(st).to_string()
        } else {
            st.to_string()
        }
    }

    fn is_on(&self, id: &str) -> bool {
        matches!(self.state(id), "on" | "open" | "playing" | "cleaning")
    }

    fn icon_for(&self, id: &str) -> String {
        let Some(s) = self.s(id) else {
            return "mdi:circle-outline".into();
        };
        if let Some(i) = s["attributes"]["icon"].as_str() {
            return i.into();
        }
        let d = id.split('.').next().unwrap_or("");
        let on = self.is_on(id);
        if d == "light" || self.is_light(id) {
            return if on {
                "mdi:lightbulb"
            } else {
                "mdi:lightbulb-outline"
            }
            .into();
        }
        if d == "cover" {
            let garage = s["attributes"]["device_class"] == "garage";
            return match (garage, on) {
                (true, true) => "mdi:garage-open-variant",
                (true, false) => "mdi:garage-variant",
                (false, true) => "mdi:window-shutter-open",
                (false, false) => "mdi:window-shutter",
            }
            .into();
        }
        if d == "media_player" && s["attributes"]["device_class"] == "tv" {
            return if self.state(id) == "off" {
                "mdi:television-off"
            } else {
                "mdi:television"
            }
            .into();
        }
        match d {
            "switch" => {
                if on {
                    "mdi:power-plug"
                } else {
                    "mdi:power-plug-off-outline"
                }
            }
            "fan" => "mdi:fan",
            "media_player" => "mdi:speaker",
            "humidifier" => "mdi:air-humidifier",
            "vacuum" => "mdi:robot-vacuum",
            "climate" => "mdi:radiator",
            "remote" => "mdi:remote-tv",
            _ => "mdi:circle-outline",
        }
        .into()
    }

    /// Relay light (Thuis relayLight): the bulb when reachable, else the relay.
    fn relay_light(&self, r: &Value) -> Option<Value> {
        let relay = r["relay"].as_str().unwrap_or("");
        let relay_state = self.state(relay);
        let bulb = strs(&r["lights"])
            .into_iter()
            .find(|b| !matches!(self.state(b), "unavailable" | "unknown"));
        let name = r["name"].as_str().unwrap_or("").to_string();
        if let Some(b) = bulb {
            if relay_state != "off" {
                return Some(self.device_entry(&b, Some(name)));
            }
        }
        if relay.is_empty() || relay_state == "unavailable" {
            return None;
        }
        let on = relay_state == "on";
        Some(
            json!({"entity": relay, "name": name, "icon": if on {"mdi:lightbulb"} else {"mdi:lightbulb-outline"},
            "on": on, "text": if on {self.t("on")} else {self.t("off")}, "light": true, "domain": "switch"}),
        )
    }

    fn device_entry(&self, id: &str, name: Option<String>) -> Value {
        let d = id.split('.').next().unwrap_or("");
        let mut v = json!({
            "entity": id, "name": name.unwrap_or_else(|| self.label(id)), "icon": self.icon_for(id),
            "on": self.is_on(id), "text": self.state_text(id), "light": self.is_light(id), "domain": d,
        });
        if d == "light" && self.is_on(id) {
            if let Some(b) = self
                .s(id)
                .and_then(|s| s["attributes"]["brightness"].as_f64())
            {
                v["brightness"] = json!((b / 2.55).round());
            }
        }
        if self.in_list("ALWAYS_ON", id)
            || self.cfg["PANEL"]["neverOff"]
                .as_array()
                .map(|a| a.iter().any(|x| x == id))
                .unwrap_or(false)
        {
            v["locked"] = json!(true);
        }
        v
    }

    fn ent_ids_in(&self, area: &str) -> Vec<String> {
        let mut ids: Vec<String> = self
            .reg
            .ents
            .keys()
            .filter(|id| self.reg.area_of(id) == Some(area))
            .cloned()
            .collect();
        ids.sort();
        ids
    }

    /// Thuis `devices(area)`: sorted, lights first, main light on top.
    pub fn devices(&self, area: &str) -> Vec<Value> {
        let domains = strs(&self.cfg["ROOM_DOMAINS"]);
        let platforms = strs(&self.cfg["EXCLUDE_PLATFORMS"]);
        let mut list = Vec::new();
        for id in self.ent_ids_in(area) {
            let e = &self.reg.ents[&id];
            let dom = id.split('.').next().unwrap_or("");
            if !domains.iter().any(|d| d == dom) || e.category || e.hidden {
                continue;
            }
            if platforms.contains(&e.platform)
                || self
                    .exclude
                    .as_ref()
                    .map(|r| r.is_match(&id))
                    .unwrap_or(false)
                || self.in_list("HIDE_ENTITIES", &id)
                || self.relay_parts.contains(&id)
            {
                continue;
            }
            if self.s(&id).is_none() || self.state(&id) == "unavailable" || self.is_kaon(&id) {
                continue;
            }
            list.push(self.device_entry(&id, None));
        }
        if let Some(extra) = self.cfg["EXTRA_IN_ROOM"].as_object() {
            for (id, areas) in extra {
                if areas
                    .as_array()
                    .map(|a| a.iter().any(|x| x == area))
                    .unwrap_or(false)
                    && self.s(id).is_some()
                    && self.state(id) != "unavailable"
                    && !list.iter().any(|v| v["entity"] == id.as_str())
                {
                    list.push(self.device_entry(id, None));
                }
            }
        }
        for r in self.cfg["RELAY_LIGHTS"].as_array().into_iter().flatten() {
            if r["area"] == area {
                if let Some(v) = self.relay_light(r) {
                    list.push(v);
                }
            }
        }
        let rank = |v: &Value| -> i32 {
            if v["light"] == true {
                let n = v["name"].as_str().unwrap_or("").to_lowercase();
                if n.starts_with("hoofdlicht") || n.starts_with("plafond") {
                    -1
                } else {
                    0
                }
            } else {
                match v["domain"].as_str().unwrap_or("") {
                    "light" => 0,
                    "switch" => 1,
                    "fan" => 2,
                    "cover" => 3,
                    "humidifier" => 4,
                    "vacuum" => 5,
                    "media_player" => 6,
                    _ => 7,
                }
            }
        };
        list.sort_by(|a, b| {
            rank(a)
                .cmp(&rank(b))
                .then(a["name"].as_str().cmp(&b["name"].as_str()))
        });
        list
    }

    fn power_lights_on(&self, area: &str, ignore: &[String]) -> usize {
        self.cfg["POWER_LIGHTS"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|p| p["area"] == area)
            .filter(|p| {
                let s = p["sensor"].as_str().unwrap_or("");
                !ignore.iter().any(|i| i == s) && self.num(s) > p["min"].as_f64().unwrap_or(1.0)
            })
            .count()
    }

    pub fn lights_on(&self, area: &str, ignore: &[String]) -> usize {
        self.devices(area)
            .iter()
            .filter(|v| {
                v["light"] == true
                    && v["on"] == true
                    && !self.in_list("ALWAYS_ON", v["entity"].as_str().unwrap_or(""))
                    && !ignore.iter().any(|i| v["entity"] == i.as_str())
            })
            .count()
            + self.power_lights_on(area, ignore)
    }

    /// Thuis `rooms()`: areas without HIDE_AREAS, in AREA_NL order.
    pub fn rooms(&self) -> Vec<&Area> {
        let order: Vec<&String> = self.cfg["AREA_NL"]
            .as_object()
            .map(|o| o.keys().collect())
            .unwrap_or_default();
        let mut v: Vec<&Area> = self
            .reg
            .areas
            .iter()
            .filter(|a| !self.in_list("HIDE_AREAS", &a.area_id))
            .collect();
        let pos = |a: &Area| order.iter().position(|k| **k == a.area_id).unwrap_or(99);
        v.sort_by_key(|a| pos(a));
        v
    }

    fn room_temp(&self, area: &str) -> Option<String> {
        let id = self.cfg["ROOM_TEMP"][area].as_str()?;
        let t = self.num(id);
        t.is_finite().then(|| format!("{}°", self.nf(t, 1)))
    }

    fn climates(&self, area: &str) -> Vec<String> {
        let mut v: Vec<String> = self
            .ent_ids_in(area)
            .into_iter()
            .filter(|id| {
                id.starts_with("climate.")
                    && !self.reg.ents[id].hidden
                    && !self.reg.ents[id].category
                    && self.state(id) != "unavailable"
            })
            .collect();
        v.sort_by_key(|id| self.is_airco(id));
        v
    }

    fn is_airco(&self, id: &str) -> bool {
        self.s(id)
            .map(|s| {
                s["attributes"]["hvac_modes"]
                    .as_array()
                    .map(|m| m.iter().any(|x| x == "cool"))
                    .unwrap_or(false)
            })
            .unwrap_or(false)
    }

    fn climate_entry(&self, id: &str, name: String) -> Value {
        let a = self
            .s(id)
            .map(|s| s["attributes"].clone())
            .unwrap_or(Value::Null);
        let st = self.state(id);
        let air = self.is_airco(id);
        let cur = a["current_temperature"].as_f64();
        let nu = cur
            .map(|c| self.tn("now_deg", self.nf(c, 1)))
            .unwrap_or_default();
        let text = if st == "off" {
            if nu.is_empty() {
                self.t("off").to_string()
            } else {
                format!("{}, {nu}", self.t("off"))
            }
        } else if air {
            let m = match st {
                "cool" => self.t("cools"),
                "heat" => self.t("heats"),
                "heat_cool" | "auto" => self.t("auto"),
                "dry" => self.t("dries"),
                "fan_only" => self.t("fans"),
                x => x,
            };
            let doel = a["temperature"]
                .as_f64()
                .map(|t| self.tn("to_deg", self.nf(t, 1)))
                .unwrap_or_default();
            format!(
                "{m}{doel}{}",
                if nu.is_empty() {
                    String::new()
                } else {
                    format!(", {nu}")
                }
            )
        } else {
            let base = if nu.is_empty() {
                self.t("on").to_string()
            } else {
                cap(&nu)
            };
            format!(
                "{base}{}",
                if a["hvac_action"] == "heating" {
                    self.t("heating_suffix")
                } else {
                    ""
                }
            )
        };
        json!({
            "entity": id, "name": name, "airco": air, "state": st, "text": text,
            "icon": if air { "mdi:air-conditioner" } else { "mdi:radiator" },
            "heating": a["hvac_action"] == "heating", "cooling": a["hvac_action"] == "cooling",
            "current": cur, "target": a["temperature"].as_f64(),
            "target_text": a["temperature"].as_f64().map(|t| format!("{}°", self.nf(t, 1))),
            "step": a["target_temp_step"].as_f64().unwrap_or(0.5),
            "min": a["min_temp"].as_f64().unwrap_or(5.0), "max": a["max_temp"].as_f64().unwrap_or(30.0),
            "modes": a["hvac_modes"].clone(),
        })
    }

    fn climate_list(&self, area: &str) -> Vec<Value> {
        let ids = self.climates(area);
        let radiators = ids.iter().filter(|i| !self.is_airco(i)).count();
        ids.iter()
            .map(|id| {
                let name = if self.is_airco(id) {
                    self.t("airco").into()
                } else if radiators > 1 {
                    self.label(id)
                } else {
                    self.t("radiator").into()
                };
                self.climate_entry(id, name)
            })
            .collect()
    }

    // ---------------------------------------------------------- people

    fn first_name(p: &Value) -> String {
        let n = p["attributes"]["friendly_name"]
            .as_str()
            .map(String::from)
            .unwrap_or_else(|| {
                p["entity_id"]
                    .as_str()
                    .unwrap_or("")
                    .split('.')
                    .nth(1)
                    .unwrap_or("")
                    .to_string()
            });
        n.split([' ', '_']).next().unwrap_or("").to_string()
    }

    fn tracker_for(&self, p: &Value) -> Option<String> {
        let first = Self::first_name(p).to_lowercase();
        for rp in [
            format!("sensor.{first}_room"),
            format!("sensor.{first}_horloge_room"),
        ] {
            if let Some(s) = self.s(&rp) {
                if !s["attributes"]["room_presence"].is_null()
                    && !BAD.contains(&s["state"].as_str().unwrap_or(""))
                {
                    return Some(rp);
                }
            }
        }
        let id = format!("sensor.{first}_ble_tracker");
        self.s(&id).is_some().then_some(id)
    }

    pub fn room_of(&self, p: &Value) -> Option<String> {
        if p["state"] != "home" {
            return None;
        }
        let t = self.tracker_for(p)?;
        let v = self.state(&t).to_lowercase();
        self.reg
            .areas
            .iter()
            .find(|a| a.name.to_lowercase() == v || a.area_id == v)
            .map(|a| a.area_id.clone())
    }

    fn place_of(&self, p: &Value) -> String {
        match p["state"].as_str().unwrap_or("") {
            "home" => self
                .room_of(p)
                .map(|r| self.area_name(&r))
                .unwrap_or_else(|| self.t("at_home").into()),
            "not_home" => self.t("not_home").into(),
            z => self
                .s(&format!("zone.{z}"))
                .and_then(|s| s["attributes"]["friendly_name"].as_str())
                .map(String::from)
                .unwrap_or_else(|| cap(z)),
        }
    }

    fn persons(&self) -> Vec<&Value> {
        let mut v: Vec<&Value> = self
            .st
            .iter()
            .filter(|(k, _)| k.starts_with("person."))
            .map(|(_, v)| v)
            .collect();
        v.sort_by_key(|p| p["entity_id"].as_str().unwrap_or("").to_string());
        v
    }

    pub fn me(&self) -> Option<&Value> {
        self.persons().into_iter().find(|p| {
            !self.reg.user_id.is_empty() && p["attributes"]["user_id"] == self.reg.user_id.as_str()
        })
    }

    // ---------------------------------------------------------- sections

    pub fn header(&self) -> Value {
        let me = self.me();
        let w = self.e("weather");
        let wst = self.state(w);
        let wcfg = &self.cfg["WEATHER"][wst];
        let out = self.num(self.e("outside"));
        let hum = self.s(w).and_then(|s| s["attributes"]["humidity"].as_f64());
        json!({
            "name": me.map(Self::first_name).unwrap_or_default(),
            "outside": if out.is_finite() { format!("{}°", self.nf(out, 1)) } else { String::new() },
            "weather": wcfg[0].as_str().unwrap_or(wst),
            "weather_icon": wcfg[1].as_str().unwrap_or("mdi:weather-cloudy"),
            "humidity": hum.map(|h| self.tn("humidity", self.nf(h, 0))),
            "weather_temp": self.s(w).and_then(|s| s["attributes"]["temperature"].as_f64()).map(|t| format!("{}°", self.nf(t, 1))),
            "persons": self.persons().iter().map(|p| json!({
                "name": Self::first_name(p), "place": self.place_of(p), "home": p["state"] == "home",
                "me": me.map(|m| m["entity_id"] == p["entity_id"]).unwrap_or(false),
            })).collect::<Vec<_>>(),
        })
    }

    pub fn facts(&self) -> Value {
        let ignore = strs(&self.cfg["HOUSE_IGNORE"]);
        let lights: usize = self
            .rooms()
            .iter()
            .map(|a| self.lights_on(&a.area_id, &ignore))
            .sum();
        let garage = self.garage();
        let grid = self.num(self.e("grid"));
        let pct = self.num(self.e("oilPct"));
        let door_open = self.state(self.e("door")) == "on";
        // A tile shows only when its entity is set up and exists (lights always).
        let mut out = vec![
            json!({"value": lights.to_string(), "label": if lights == 1 {self.t("light_on")} else {self.t("lights_on")}, "icon": "mdi:lightbulb-group", "alert": false, "nav": "kamers"}),
        ];
        if self.has("garage") || self.has("garageStatus") {
            out.push(json!({"value": garage["text"], "label": self.t("garage"), "icon": garage["icon"], "alert": garage["open"], "nav": "veiligheid"}));
        }
        if self.has("grid") {
            out.push(json!({"value": if grid.is_finite() { self.watts(grid.abs()) } else { "–".into() }, "label": if grid < 0.0 {self.t("to_grid")} else {self.t("from_grid")}, "icon": "mdi:transmission-tower", "alert": false, "nav": "energie"}));
        }
        if self.has("oilPct") {
            out.push(json!({"value": if pct.is_finite() { format!("{}%", self.nf(pct, 0)) } else { "–".into() }, "label": self.t("oil"), "icon": "mdi:oil", "alert": pct < 15.0, "nav": "klimaat"}));
        }
        if self.has("door") {
            out.push(json!({"value": if door_open {self.t("open")} else {self.t("closed")}, "label": self.t("front_door"), "icon": if door_open {"mdi:door-open"} else {"mdi:door-closed"}, "alert": door_open, "nav": "veiligheid"}));
        }
        Value::Array(out)
    }

    fn garage(&self) -> Value {
        let gs = self.state(self.e("garageStatus"));
        if let Some(g) = self.cfg["GARAGE_STATES"][gs].as_array() {
            return json!({"text": g[0], "icon": g[1], "open": gs != "dicht", "entity": self.e("garage")});
        }
        let open = !matches!(self.state(self.e("garage")), "closed" | "unavailable");
        json!({"text": if open {self.t("open")} else {self.t("closed")}, "icon": if open {"mdi:garage-open-variant"} else {"mdi:garage-variant"}, "open": open, "entity": self.e("garage")})
    }

    /// "Je bent in": the room of the token's user (tracker), as Thuis.
    pub fn room(&self) -> Value {
        let Some(me) = self.me() else {
            return json!({"kind": "none", "title": self.t("no_person")});
        };
        if me["state"] != "home" {
            return json!({"kind": "away", "title": self.t("away"), "place": self.place_of(me)});
        }
        let Some(area) = self.room_of(me) else {
            return json!({"kind": "home", "title": self.t("home"), "place": self.t("room_unknown")});
        };
        self.room_card(&area)
    }

    fn room_card(&self, area: &str) -> Value {
        let a = self.reg.areas.iter().find(|a| a.area_id == area);
        let devices = self.devices(area);
        // Everything you can tap in the room (as the room page): lights first, then the other devices.
        const TAPPABLE: &[&str] = &[
            "light",
            "switch",
            "fan",
            "cover",
            "humidifier",
            "media_player",
            "vacuum",
            "input_boolean",
        ];
        let mut chips: Vec<Value> = devices
            .iter()
            .filter(|d| {
                d["locked"].is_null() && TAPPABLE.contains(&d["domain"].as_str().unwrap_or(""))
            })
            .cloned()
            .collect();
        chips.sort_by_key(|d| d["light"] != true); // stable: keeps the room page order within each group
        chips.truncate(12);
        let climate = self
            .climate_list(area)
            .into_iter()
            .find(|c| c["airco"] == false && c["state"] != "off");
        json!({
            "kind": "room", "title": self.t("you_are_in"), "area_id": area, "name": self.area_name(area),
            "icon": a.map(|a| a.icon.clone()).filter(|i| !i.is_empty()).unwrap_or_else(|| "mdi:door".into()),
            "temp": self.room_temp(area), "lights_on": self.lights_on(area, &[]), "chips": chips, "climate": climate,
        })
    }

    pub fn snel(&self) -> Value {
        let list: Vec<Value> = self.cfg["SNEL"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|b| {
                let Some(als) = b["als"].as_str() else { return true };
                let on = self.is_on(als);
                (b["toon"] == "aan") == on
            })
            .map(|b| {
                let doel = b["doel"].as_object();
                let count = doel
                    .map(|d| d.iter().filter(|(id, want)| want.as_i64() == Some(0) && self.is_on(id)).count())
                    .unwrap_or(0);
                let sub = if b["telt"] == true {
                    match count {
                        0 => self.t("all_off").to_string(),
                        1 => self.t("one_device_on").to_string(),
                        n => self.tn("devices_on", n),
                    }
                } else {
                    b["sub"].as_str().unwrap_or("").to_string()
                };
                json!({"script": b["s"], "name": b["n"], "icon": b["ic"], "sub": sub, "active": b["telt"] == true && count > 0})
            })
            .collect();
        Value::Array(list)
    }

    pub fn robot(&self) -> Value {
        let r = &self.cfg["ROBOT"];
        let Some(id) = r["id"].as_str() else {
            return Value::Null;
        };
        let Some(s) = self.s(id) else {
            return Value::Null;
        };
        let st = s["state"].as_str().unwrap_or("");
        let status_key = s["attributes"]["status"].as_str().unwrap_or(st);
        let status = r["status"][status_key]
            .as_str()
            .or_else(|| r["status"][st].as_str())
            .map(String::from)
            .unwrap_or_else(|| cap(status_key));
        let battery = r["battery"]
            .as_str()
            .map(|b| self.num(b))
            .filter(|b| b.is_finite());
        let mode = r["mode"]
            .as_str()
            .map(|m| self.state(m).to_lowercase())
            .unwrap_or_default();
        let keuze = if mode == "sweeping" || (mode.contains("sweep") && !mode.contains("mop")) {
            "zuigen"
        } else {
            "dweilen"
        };
        json!({
            "entity": id, "name": r["naam"], "status": status,
            "battery": battery.map(|b| self.tn("battery_pct", self.nf(b, 0))),
            "busy": matches!(st, "cleaning" | "returning"),
            "mode": keuze,
            "modes": r["modes"].as_array().map(|m| m.iter().map(|x| json!({"key": x[0], "name": x[1], "icon": x[2]})).collect::<Vec<_>>()),
            "rooms": r["rooms"].as_array().map(|m| m.iter().map(|x| json!({"key": x[0], "name": x[1], "icon": x[3]})).collect::<Vec<_>>()),
        })
    }

    pub fn energy(&self) -> Value {
        let pv = self.num(self.e("pv"));
        let home = self.num(self.e("homeLoad"));
        let grid = self.num(self.e("grid"));
        let batt = self.num(self.e("batt"));
        let w = |v: f64| {
            if v.is_finite() {
                self.watts(v)
            } else {
                "–".into()
            }
        };
        let all = [
            (
                "pv",
                json!({"value": w(pv), "label": self.t("solar"), "icon": "mdi:solar-power-variant"}),
            ),
            (
                "homeLoad",
                json!({"value": w(home), "label": self.t("house"), "icon": "mdi:home-lightning-bolt-outline"}),
            ),
            (
                "grid",
                json!({"value": w(grid.abs()), "label": if grid < 0.0 {self.t("to_grid_short")} else {self.t("grid")}, "icon": "mdi:transmission-tower"}),
            ),
            (
                "batt",
                json!({"value": if batt.is_finite() { format!("{}%", self.nf(batt, 0)) } else { "–".into() }, "label": self.t("battery"), "icon": "mdi:home-battery-outline"}),
            ),
        ];
        // Always four, in this order (the Energie page places them); "set": false hides one.
        let mut out: Vec<Value> = all
            .into_iter()
            .map(|(k, mut v)| {
                v["set"] = json!(self.has(k));
                v
            })
            .collect();
        // The battery's power in or out (E.battPower: positive = charging), as a second line.
        if self.has("battPower") {
            let p = self.num(self.e("battPower"));
            out[3]["sub"] = json!(if !p.is_finite() {
                String::new()
            } else if p > 20.0 {
                self.tn("charging", self.watts(p))
            } else if p < -20.0 {
                self.tn("discharging", self.watts(-p))
            } else {
                self.t("batt_idle").to_string()
            });
        }
        Value::Array(out)
    }

    pub fn floors(&self) -> Value {
        let mut out = Vec::new();
        let floors: Vec<(String, String)> = match self.cfg["FLOORS"].as_array() {
            Some(f) => f
                .iter()
                .map(|x| {
                    (
                        x[0].as_str().unwrap_or("").into(),
                        x[1].as_str().unwrap_or("").into(),
                    )
                })
                .collect(),
            None => self
                .reg
                .floors
                .iter()
                .map(|(id, n, _)| (id.clone(), n.clone()))
                .collect(),
        };
        let rooms = self.rooms();
        for (fid, fname) in floors {
            let areas: Vec<Value> = rooms
                .iter()
                .filter(|a| a.floor_id == fid)
                .map(|a| {
                    json!({
                        "area_id": a.area_id, "name": self.area_name(&a.area_id),
                        "icon": if a.icon.is_empty() { "mdi:door".to_string() } else { a.icon.clone() },
                        "temp": self.room_temp(&a.area_id), "lights_on": self.lights_on(&a.area_id, &[]),
                        "devices": self.devices(&a.area_id), "climates": self.climate_list(&a.area_id),
                    })
                })
                .collect();
            if !areas.is_empty() {
                out.push(json!({"floor_id": fid, "name": fname, "areas": areas}));
            }
        }
        Value::Array(out)
    }

    pub fn klimaat(&self) -> Value {
        let mut rooms = Vec::new();
        for a in self.rooms() {
            let list = self.climate_list(&a.area_id);
            if !list.is_empty() {
                rooms.push(json!({"area_id": a.area_id, "name": self.area_name(&a.area_id), "temp": self.room_temp(&a.area_id), "climates": list}));
            }
        }
        let zones: Vec<Value> = self.cfg["E"]["zones"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|z| {
                let id = z[0].as_str()?;
                self.s(id)?;
                Some(self.climate_entry(id, z[1].as_str().unwrap_or(id).to_string()))
            })
            .collect();
        let b = &self.cfg["BOILER"];
        let t = |k: &str| {
            b[k].as_str()
                .map(|id| self.num(id))
                .filter(|v| v.is_finite())
                .map(|v| format!("{}°", self.nf(v, 0)))
        };
        let oil = |k: &str| self.num(self.e(k));
        json!({
            "rooms": rooms, "zones": zones,
            "boiler_set": b.as_object().is_some_and(|o| !o.is_empty()),
            "oil_set": self.has("oilPct"),
            "boiler": {"burner": b["burner"].as_str().map(|id| self.state(id) == "on").unwrap_or(false),
                "boiler": t("boilerTemp"), "flow": t("flowTemp"), "hot_water": t("hwTemp"), "outside": t("outside")},
            "oil": {"pct": oil("oilPct").is_finite().then(|| format!("{}%", self.nf(oil("oilPct"), 0))),
                "days": oil("oilDays").is_finite().then(|| self.tn("days", self.nf(oil("oilDays"), 0))),
                "level": oil("oilLevel").is_finite().then(|| format!("{} L", self.nf(oil("oilLevel"), 0)))},
        })
    }

    pub fn veiligheid(&self) -> Value {
        // E.doors = [[entity, name], …]; without it the door keys of the Thuis panel.
        let list: Vec<(String, String)> = match self.cfg["E"]["doors"].as_array() {
            Some(d) => d
                .iter()
                .filter_map(|x| {
                    Some((
                        x[0].as_str()?.to_string(),
                        x[1].as_str().unwrap_or("").to_string(),
                    ))
                })
                .collect(),
            None => [
                ("door", "Voordeur"),
                ("basementDoor", "Kelderdeur"),
                ("babyDoor", "Logeerkamer"),
                ("officeDoor", "Bureau"),
                ("serverDoor", "Serverkast"),
            ]
            .iter()
            .map(|(k, n)| (self.e(k).to_string(), n.to_string()))
            .collect(),
        };
        let doors: Vec<Value> = list
            .iter()
            .filter_map(|(id, n)| {
                let s = self.s(id)?;
                let st = s["state"].as_str().unwrap_or("");
                Some(
                    json!({"name": n, "entity": id, "open": st == "on", "ok": !BAD.contains(&st),
                        "text": match st { "on" => self.t("open"), "off" => self.t("closed"), _ => self.t("unknown") },
                        "icon": if st == "on" { "mdi:door-open" } else { "mdi:door-closed" }}),
                )
            })
            .collect();
        let light = self.e("doorLight");
        json!({
            "doors": doors, "garage": (self.has("garage") || self.has("garageStatus")).then(|| self.garage()),
            "door_light": if self.s(light).is_some() { json!({"entity": light, "on": self.is_on(light), "name": self.t("door_light")}) } else { Value::Null },
        })
    }

    pub fn all(&self) -> Sections {
        let mut m = Sections::new();
        m.insert("lang", json!(self.lang));
        m.insert("header", self.header());
        m.insert("facts", self.facts());
        m.insert("room", self.room());
        m.insert("snel", self.snel());
        m.insert("robot", self.robot());
        m.insert("energy", self.energy());
        m.insert("floors", self.floors());
        m.insert("klimaat", self.klimaat());
        m.insert("veiligheid", self.veiligheid());
        m
    }
}

/// Days in Dutch for forecast/agenda labels.
pub fn day_name(cfg: &Value, weekday_from_sunday: u32) -> String {
    cfg["DAYS"][weekday_from_sunday as usize]
        .as_str()
        .map(cap)
        .unwrap_or_default()
}
pub fn month_short(cfg: &Value, month0: u32) -> String {
    cfg["MONTHS"][month0 as usize]
        .as_str()
        .map(|m| m.chars().take(3).collect())
        .unwrap_or_default()
}

#[allow(dead_code)]
pub fn to_map(v: Value) -> Map<String, Value> {
    v.as_object().cloned().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::thuis::config::evaluate;

    fn st(id: &str, s: &str, attrs: Value) -> (String, Value) {
        (
            id.to_string(),
            json!({"entity_id": id, "state": s, "attributes": attrs}),
        )
    }

    fn fixture() -> (Value, Registry, HashMap<String, Value>) {
        let cfg = evaluate(include_str!("../../tests/fixtures/thuis-sample.js")).unwrap();
        let areas = json!([
            {"area_id": "living_room", "name": "Living", "icon": "mdi:sofa", "floor_id": "main_floor"},
            {"area_id": "kitchen", "name": "Kitchen", "icon": "mdi:chef-hat", "floor_id": "main_floor"},
            {"area_id": "bedroom", "name": "Slaapkamer", "icon": "mdi:bed", "floor_id": "upstairs"},
            {"area_id": "car", "name": "Car", "icon": "", "floor_id": null},
        ]);
        let floors = json!([{"floor_id": "main_floor", "name": "Downstairs", "level": 0}, {"floor_id": "upstairs", "name": "Upstairs", "level": 1}]);
        let devices = json!([{"id": "d1", "area_id": "kitchen"}]);
        let ents = json!([
            {"entity_id": "switch.sample_251", "device_id": "d1", "platform": "zha"},
            {"entity_id": "switch.sample_led_strip", "device_id": "d1", "platform": "zha"},
            {"entity_id": "light.living", "area_id": "living_room", "platform": "zha"},
            {"entity_id": "switch.sample_kaon", "area_id": "living_room", "platform": "shelly"},
            {"entity_id": "switch.tv_plug", "area_id": "living_room", "platform": "shelly", "entity_category": "config"},
            {"entity_id": "switch.sample_229", "area_id": "bedroom", "platform": "shelly"},
            {"entity_id": "switch.bed_relay", "area_id": "bedroom", "platform": "shelly"},
            {"entity_id": "light.bed_spot", "area_id": "bedroom", "platform": "tuya"},
            {"entity_id": "climate.slaapkamer_rad", "area_id": "bedroom", "platform": "matter"},
            {"entity_id": "climate.slaapkamer_ac", "area_id": "bedroom", "platform": "melcloud"},
            {"entity_id": "switch.disabled", "area_id": "bedroom", "platform": "x", "disabled_by": "user"},
        ]);
        let mut reg = Registry::load(&areas, &floors, &devices, &ents);
        reg.user_id = "u1".into();
        let states: HashMap<String, Value> = [
            st("switch.sample_251", "on", json!({"friendly_name": "Light Ceiling Keuken Zigbee"})),
            st("switch.sample_led_strip", "on", json!({"friendly_name": "Led"})),
            st("light.living", "on", json!({"friendly_name": "Light Group Living Zigbee", "brightness": 128})),
            st("switch.sample_kaon", "on", json!({"friendly_name": "KAON Kast Shelly"})),
            st("switch.tv_plug", "on", json!({"friendly_name": "Plug TV"})),
            st("switch.sample_229", "off", json!({"friendly_name": "Light Ceiling Slaapkamer Shelly"})),
            st("switch.bed_relay", "on", json!({"friendly_name": "Switch Bed"})),
            st("light.bed_spot", "unavailable", json!({"friendly_name": "Bulb"})),
            st("sensor.spiegel_power", "12.5", json!({})),
            st("climate.slaapkamer_rad", "heat", json!({"friendly_name": "Thermostat Slaapkamer Matter", "current_temperature": 19.5, "temperature": 20.0, "hvac_action": "heating", "hvac_modes": ["heat", "off"]})),
            st("climate.slaapkamer_ac", "off", json!({"friendly_name": "AC Slaapkamer", "hvac_modes": ["off", "cool", "heat"]})),
            st("sensor.slaapkamer_temperature", "19.46", json!({})),
            st("person.alex", "home", json!({"friendly_name": "Alex Peeters", "user_id": "u1"})),
            st("person.sam", "not_home", json!({"friendly_name": "Sam", "user_id": "u2"})),
            st("sensor.alex_room", "Slaapkamer", json!({"room_presence": true})),
            st("sensor.grid_power", "-1234", json!({})),
            st("sensor.oil_pct", "27.4", json!({})),
            st("binary_sensor.sample_180", "off", json!({})),
            st("sensor.garage_status", "dicht", json!({})),
            st("weather.home", "fog", json!({"temperature": 1.0, "humidity": 98})),
            st("sensor.outside_temperature", "0.96", json!({})),
            st("switch.tv", "off", json!({})),
            st("switch.sample_257", "on", json!({})),
            st("vacuum.robo", "docked", json!({"friendly_name": "Robo"})),
            st("sensor.robo_battery", "100", json!({})),
            st("select.robo_mode", "sweeping", json!({})),
        ]
        .into_iter()
        .collect();
        (cfg, reg, states)
    }

    /// The house config of the PaperHass Dashboard integration (made by its builder), in English.
    #[test]
    fn dashboard_config_in_english() {
        let (_, reg, mut st) = fixture();
        let cfg = evaluate(include_str!("../../tests/fixtures/dashboard-sample.js")).unwrap();
        assert_eq!(cfg["LANG"], "en");
        st.extend([
            st_("binary_sensor.front", "on"),
            st_("binary_sensor.back", "off"),
            st_("script.all_off", "off"),
            st_("sensor.battery_level", "64"),
            st_("sensor.battery_power", "-850"),
        ]);
        let h = Home::new(&cfg, &reg, &st);
        let all = h.all();
        assert_eq!(all["lang"], "en");
        // only the tiles that are set up: lights, grid, front door (no garage, no oil)
        let labels: Vec<&str> = all["facts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["label"].as_str().unwrap())
            .collect();
        assert_eq!(labels, ["lights on", "To the grid", "Front door"]);
        assert_eq!(all["facts"][2]["value"], "Open");
        assert_eq!(all["facts"][1]["value"], "1.2 kW"); // English number format
        assert_eq!(nf_in("en", 1234.5, 1), "1,234.5");
        // doors from E.doors, in that order, with their names
        let doors = &all["veiligheid"]["doors"];
        assert_eq!(doors[0]["name"], "Front door");
        assert_eq!(doors[1]["name"], "Back door");
        assert_eq!(doors[1]["text"], "Closed");
        assert!(all["veiligheid"]["garage"].is_null());
        // energy: four cards, only the grid is set up
        let set: Vec<bool> = all["energy"]
            .as_array()
            .unwrap()
            .iter()
            .map(|e| e["set"] == true)
            .collect();
        assert_eq!(set, [false, false, true, true]);
        assert_eq!(all["energy"][3]["value"], "64%");
        assert_eq!(all["energy"][3]["sub"], "discharging 850 W"); // battery power in or out
        assert_eq!(all["energy"][2]["label"], "To grid");
        assert_eq!(all["klimaat"]["boiler_set"], false);
        assert_eq!(all["klimaat"]["oil_set"], false);
        // robot, quick buttons and the room card in English
        assert_eq!(all["robot"]["name"], "Robo");
        assert_eq!(all["robot"]["status"], "Docked");
        assert_eq!(all["robot"]["battery"], "battery 100%");
        assert_eq!(all["robot"]["rooms"][0]["name"], "Whole house");
        assert_eq!(all["snel"][0]["name"], "All off");
        assert_eq!(all["snel"][0]["icon"], "mdi:power");
        assert_eq!(all["room"]["title"], "You are in");
        // the room card: every tappable device, lights first, not only lights
        let chips = all["room"]["chips"].as_array().unwrap();
        assert!(!chips.is_empty());
        let first_other = chips
            .iter()
            .position(|c| c["light"] != true)
            .unwrap_or(chips.len());
        assert!(
            chips[first_other..].iter().all(|c| c["light"] != true),
            "lights come first"
        );
        assert_eq!(all["header"]["weather"], "Fog");
        assert_eq!(all["header"]["humidity"], "98% humidity");
        // rooms come from the HA floors (FLOORS is null)
        assert_eq!(all["floors"][0]["name"], "Downstairs");
    }

    /// Writes the English sample of the desktop mock (`dev/render.py … --lang=en`) from the dashboard config.
    /// Run by hand: `cargo test write_english_mock -- --ignored`.
    #[test]
    #[ignore]
    fn write_english_mock() {
        use crate::ha::calendar::Event;
        use crate::thuis::feeds;
        use chrono::{TimeZone, Utc};
        let (_, mut reg, mut st) = fixture();
        let cfg = evaluate(include_str!("../../tests/fixtures/dashboard-sample.js")).unwrap();
        st.extend([
            st_("binary_sensor.front", "off"),
            st_("binary_sensor.back", "on"),
            st_("script.all_off", "off"),
            st_("sensor.battery_level", "64"),
            st_("sensor.battery_power", "1240"),
        ]);
        // more devices in the bedroom (the room card), one with a long name
        for (id, name, on) in [
            ("light.reading_lamp", "Reading lamp", "on"),
            ("light.wardrobe_led", "Wardrobe light", "off"),
            (
                "switch.electric_blanket",
                "Electric blanket on the left side of the bed",
                "off",
            ),
            ("fan.ceiling_fan", "Ceiling fan", "off"),
            ("cover.bedroom_blinds", "Blinds", "open"),
            ("media_player.bedroom_speaker", "Speaker", "off"),
        ] {
            reg.ents.insert(
                id.into(),
                Ent {
                    area_id: Some("bedroom".into()),
                    platform: "zha".into(),
                    ..Default::default()
                },
            );
            st.insert(
                id.into(),
                json!({"entity_id": id, "state": on, "attributes": {"friendly_name": name}}),
            );
        }
        let mut home = Value::Object(
            Home::new(&cfg, &reg, &st)
                .all()
                .into_iter()
                .map(|(k, v)| (k.to_string(), v))
                .collect(),
        );
        home["mode"] = json!("thuis");
        home["header"]["tz_offset"] = json!(60);
        let tz = feeds::tz("Europe/Brussels");
        let now = Utc.with_ymd_and_hms(2026, 12, 7, 15, 30, 0).unwrap();
        let r = json!({"response": {"weather.home": {"forecast": [
            {"datetime": "2026-12-07T11:00:00+00:00", "condition": "fog", "temperature": 6.6, "templow": 4.6},
            {"datetime": "2026-12-08T11:00:00+00:00", "condition": "cloudy", "temperature": 5.2, "templow": 4.0},
            {"datetime": "2026-12-09T11:00:00+00:00", "condition": "rainy", "temperature": 7.1, "templow": 3.2},
            {"datetime": "2026-12-10T11:00:00+00:00", "condition": "partlycloudy", "temperature": 8.0, "templow": 2.5},
            {"datetime": "2026-12-11T11:00:00+00:00", "condition": "sunny", "temperature": 6.0, "templow": 0.5}
        ]}}});
        let ev = |s: &str, e: &str, t: &str| Event {
            calendar: "calendar.family".into(),
            summary: t.into(),
            start: s.into(),
            end: e.into(),
            all_day: s.len() == 10,
            location: String::new(),
            description: String::new(),
        };
        let events = vec![
            ev("2026-12-07", "2026-12-08", "Bins out"),
            ev(
                "2026-12-07T18:30:00+01:00",
                "2026-12-07T19:30:00+01:00",
                "Swimming",
            ),
            ev(
                "2026-12-08T09:00:00+01:00",
                "2026-12-08T10:00:00+01:00",
                "Dentist",
            ),
            ev(
                "2026-12-10T20:00:00+01:00",
                "2026-12-10T22:00:00+01:00",
                "Film night",
            ),
        ];
        let text = format!(
            ".pragma library\n// English sample of the Thuis home model, made by `cargo test write_english_mock -- --ignored`\n// from tests/fixtures/dashboard-sample.js (PaperHass Dashboard). Values are examples.\nvar home = {};\nvar forecast = {};\nvar agenda = {};\n",
            home, feeds::forecast(&cfg, &r, "weather.home", &tz, now), feeds::agenda(&cfg, &events, &tz, now, 8)
        );
        let p = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../dev/mock/net/asivery/AppLoad/home-sample-en.js"
        );
        std::fs::write(p, text).unwrap();
    }

    fn st_(id: &str, s: &str) -> (String, Value) {
        st(id, s, json!({}))
    }

    #[test]
    fn numbers_dutch() {
        assert_eq!(nf(1234.5, 1), "1.234,5");
        assert_eq!(nf(-0.96, 1), "-1,0");
        assert_eq!(watts(1234.0), "1,2 kW");
        assert_eq!(watts(456.0), "460 W");
    }

    #[test]
    fn labels_strip_room_and_integration() {
        let (cfg, reg, st) = fixture();
        let h = Home::new(&cfg, &reg, &st);
        assert_eq!(h.label("switch.sample_251"), "Plafondlicht"); // LABELS
        assert_eq!(h.label("climate.slaapkamer_rad"), "Thermostat"); // " Slaapkamer" (area) and " Matter" cut
        assert_eq!(h.label("switch.bed_relay"), "Switch Bed");
    }

    #[test]
    fn devices_follow_thuis_rules() {
        let (cfg, reg, st) = fixture();
        let h = Home::new(&cfg, &reg, &st);
        let kitchen = h.devices("kitchen");
        // led strip excluded by EXCLUDE_RE, area through the device
        assert_eq!(
            kitchen
                .iter()
                .map(|d| d["entity"].as_str().unwrap())
                .collect::<Vec<_>>(),
            vec!["switch.sample_251"]
        );
        let living = h.devices("living_room");
        // KAON switch and config entity hidden; EXTRA_IN_ROOM robot not present (no state)
        assert_eq!(living.len(), 1);
        assert_eq!(living[0]["brightness"], 50.0);
        let bed = h.devices("bedroom");
        // relay light: bulb unavailable -> relay shown with the relay-light name; main light first
        let names: Vec<_> = bed.iter().map(|d| d["name"].as_str().unwrap()).collect();
        assert_eq!(names, vec!["Hoofdlicht", "Bed spot"]);
        assert_eq!(bed[1]["entity"], "switch.bed_relay");
        assert_eq!(bed[1]["on"], true);
    }

    #[test]
    fn lights_count_and_facts() {
        let (cfg, reg, st) = fixture();
        let h = Home::new(&cfg, &reg, &st);
        // kitchen 1 + living 1 + bedroom: relay light on (1) + power light (1)
        assert_eq!(h.lights_on("bedroom", &[]), 2);
        let f = h.facts();
        assert_eq!(f[0]["value"], "4");
        assert_eq!(f[1]["value"], "Dicht");
        assert_eq!(f[2]["value"], "1,2 kW");
        assert_eq!(f[2]["label"], "Naar het net");
        assert_eq!(f[3]["value"], "27%");
        assert_eq!(f[4]["value"], "Dicht");
    }

    #[test]
    fn room_card_uses_my_tracker() {
        let (cfg, reg, st) = fixture();
        let h = Home::new(&cfg, &reg, &st);
        let r = h.room();
        assert_eq!(r["kind"], "room");
        assert_eq!(r["name"], "Slaapkamer");
        assert_eq!(r["temp"], "19,5°");
        assert_eq!(r["climate"]["entity"], "climate.slaapkamer_rad");
        assert_eq!(r["climate"]["text"], "Nu 19,5°, verwarmt");
        let hd = h.header();
        assert_eq!(hd["name"], "Alex");
        assert_eq!(hd["weather"], "Mist");
        assert_eq!(hd["outside"], "1,0°");
        let places: Vec<_> = hd["persons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["place"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(places, vec!["Slaapkamer", "Weg"]);
    }

    #[test]
    fn snel_pairs_and_counts() {
        let (cfg, reg, st) = fixture();
        let h = Home::new(&cfg, &reg, &st);
        let s = h.snel();
        let names: Vec<_> = s
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["name"].as_str().unwrap())
            .collect();
        // TV is off: "TV-avond" shows, "Einde TV" not
        assert_eq!(names, vec!["Beneden uit", "TV-avond", "Goedenacht"]);
        assert_eq!(s[0]["sub"], "2 toestellen aan");
        assert_eq!(s[2]["sub"], "2 toestellen aan");
        assert_eq!(s[1]["sub"], "Keuken uit");
    }

    #[test]
    fn robot_and_floors() {
        let (cfg, reg, st) = fixture();
        let h = Home::new(&cfg, &reg, &st);
        let r = h.robot();
        assert_eq!(r["status"], "In de basis");
        assert_eq!(r["mode"], "zuigen");
        assert_eq!(r["battery"], "batterij 100%");
        let f = h.floors();
        assert_eq!(f[0]["name"], "Gelijkvloers");
        assert_eq!(f[0]["areas"][0]["name"], "Woonkamer"); // AREA_NL order and name
        assert_eq!(f[1]["areas"][0]["climates"].as_array().unwrap().len(), 2);
        assert!(f.to_string().find("car").is_none()); // HIDE_AREAS
    }
}
