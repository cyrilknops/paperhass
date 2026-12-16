//! Compact entity state store. Only the fields the tablet needs go to the frontend.

use serde::Serialize;
use serde_json::{Map, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Attributes copied to the frontend (when present).
const KEEP_ATTRS: &[&str] = &[
    "brightness",
    "current_temperature",
    "temperature",
    "target_temp_step",
    "min_temp",
    "max_temp",
    "hvac_action",
    "hvac_modes",
    "device_class",
    "current_position",
    "supported_features",
    "supported_color_modes",
    "message",
    "start_time",
    "end_time",
    "all_day",
    "humidity",
    "media_title",
    "media_artist",
];

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Compact {
    /// state
    pub s: String,
    /// friendly name
    pub n: String,
    /// unit of measurement
    #[serde(skip_serializing_if = "String::is_empty")]
    pub u: String,
    /// selected attributes
    #[serde(skip_serializing_if = "Map::is_empty")]
    pub a: Map<String, Value>,
    /// last_changed (ISO)
    #[serde(skip_serializing_if = "String::is_empty")]
    pub c: String,
}

impl Compact {
    pub fn from_state(v: &Value) -> Option<(String, Compact)> {
        let id = v["entity_id"].as_str()?.to_string();
        let attrs = v["attributes"].as_object();
        let get = |k: &str| {
            attrs
                .and_then(|a| a.get(k))
                .and_then(|x| x.as_str())
                .unwrap_or("")
                .to_string()
        };
        let mut a = Map::new();
        if let Some(attrs) = attrs {
            for k in KEEP_ATTRS {
                if let Some(x) = attrs.get(*k) {
                    if !x.is_null() {
                        a.insert((*k).to_string(), x.clone());
                    }
                }
            }
        }
        Some((
            id,
            Compact {
                s: v["state"].as_str().unwrap_or("unknown").to_string(),
                n: get("friendly_name"),
                u: get("unit_of_measurement"),
                a,
                c: v["last_changed"].as_str().unwrap_or("").to_string(),
            },
        ))
    }
}

#[derive(Default)]
pub struct StateStore {
    pub all: BTreeMap<String, Compact>,
    pub dirty: bool,
    /// Full states (all attributes), for the Thuis home model.
    pub raw: HashMap<String, Value>,
    /// Any entity changed since the last home model.
    pub raw_dirty: bool,
}

impl StateStore {
    pub fn load(&mut self, states: &Value) {
        self.all.clear();
        self.raw.clear();
        if let Some(list) = states.as_array() {
            for s in list {
                if let Some(id) = s["entity_id"].as_str() {
                    self.raw.insert(id.to_string(), s.clone());
                }
                if let Some((id, c)) = Compact::from_state(s) {
                    self.all.insert(id, c);
                }
            }
        }
        self.dirty = true;
        self.raw_dirty = true;
    }

    /// Apply a `state_changed` event. Returns true when a watched entity changed.
    pub fn apply_event(&mut self, event: &Value, watched: &HashSet<String>) -> bool {
        if event["event_type"] != "state_changed" {
            return false;
        }
        let data = &event["data"];
        let Some(id) = data["entity_id"].as_str() else {
            return false;
        };
        let new_state = &data["new_state"];
        let raw_changed = if new_state.is_null() {
            self.raw.remove(id).is_some()
        } else {
            let prev = self.raw.get(id);
            let differs = prev
                .map(|p| {
                    p["state"] != new_state["state"] || p["attributes"] != new_state["attributes"]
                })
                .unwrap_or(true);
            self.raw.insert(id.to_string(), new_state.clone());
            differs
        };
        self.raw_dirty |= raw_changed;
        let changed = if new_state.is_null() {
            self.all.remove(id).is_some()
        } else if let Some((id, c)) = Compact::from_state(new_state) {
            let differs = self.all.get(&id) != Some(&c);
            self.all.insert(id, c);
            differs
        } else {
            false
        };
        let relevant = changed && (watched.contains(id) || id.starts_with("calendar."));
        if relevant {
            self.dirty = true;
        }
        relevant
    }

    pub fn state_of(&self, id: &str) -> Option<&str> {
        self.all.get(id).map(|c| c.s.as_str())
    }

    /// Snapshot of watched entities plus all calendars.
    pub fn snapshot(&self, watched: &HashSet<String>) -> BTreeMap<&str, &Compact> {
        self.all
            .iter()
            .filter(|(k, _)| watched.contains(k.as_str()) || k.starts_with("calendar."))
            .map(|(k, v)| (k.as_str(), v))
            .collect()
    }

    pub fn calendars(&self) -> Vec<(&str, &Compact)> {
        self.all
            .iter()
            .filter(|(k, _)| k.starts_with("calendar."))
            .map(|(k, v)| (k.as_str(), v))
            .collect()
    }
}

/// calendar supported_features bit for CREATE_EVENT.
pub const CALENDAR_CREATE_EVENT: u64 = 1;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn st(id: &str, s: &str) -> Value {
        json!({"entity_id": id, "state": s, "attributes": {"friendly_name": "X", "brightness": 128, "icon": "mdi:x"}, "last_changed": "t"})
    }

    #[test]
    fn compacts_attributes() {
        let (id, c) = Compact::from_state(&st("light.a", "on")).unwrap();
        assert_eq!(id, "light.a");
        assert_eq!(c.a.get("brightness"), Some(&json!(128)));
        assert!(c.a.get("icon").is_none());
    }

    #[test]
    fn events_mark_dirty_only_for_watched() {
        let mut s = StateStore::default();
        s.load(&json!([st("light.a", "off"), st("sensor.b", "1")]));
        s.dirty = false;
        let watched: HashSet<String> = ["light.a".to_string()].into();
        let ev = |id: &str, v: &str| json!({"event_type": "state_changed", "data": {"entity_id": id, "new_state": st(id, v)}});
        assert!(!s.apply_event(&ev("sensor.b", "2"), &watched));
        assert!(!s.dirty);
        assert_eq!(s.state_of("sensor.b"), Some("2"));
        assert!(s.apply_event(&ev("light.a", "on"), &watched));
        assert!(s.dirty);
        // same state again is not a change
        s.dirty = false;
        assert!(!s.apply_event(&ev("light.a", "on"), &watched));
        // removal
        let rm = json!({"event_type": "state_changed", "data": {"entity_id": "light.a", "new_state": null}});
        assert!(s.apply_event(&rm, &watched));
        assert!(s.state_of("light.a").is_none());
    }

    #[test]
    fn snapshot_filters() {
        let mut s = StateStore::default();
        s.load(&json!([
            st("light.a", "off"),
            st("sensor.b", "1"),
            st("calendar.c", "off")
        ]));
        let watched: HashSet<String> = ["light.a".to_string()].into();
        let keys: Vec<_> = s.snapshot(&watched).keys().copied().collect();
        assert_eq!(keys, vec!["calendar.c", "light.a"]);
    }
}
