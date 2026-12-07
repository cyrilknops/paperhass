//! Build Home Assistant `call_service` commands.

use serde_json::{json, Value};

/// Domains that the tablet can act on with one tap.
pub fn tap_service(entity_id: &str, state: Option<&str>) -> Option<(&'static str, &'static str)> {
    let domain = entity_id.split('.').next()?;
    Some(match domain {
        "light" | "switch" | "fan" | "input_boolean" | "automation" | "siren" | "humidifier"
        | "media_player" => ("homeassistant", "toggle"),
        "cover" => ("cover", "toggle"),
        "scene" => ("scene", "turn_on"),
        "script" => ("script", "turn_on"),
        "button" => ("button", "press"),
        "input_button" => ("input_button", "press"),
        "lock" => match state {
            Some("locked") => ("lock", "unlock"),
            _ => ("lock", "lock"),
        },
        "valve" => ("valve", "toggle"),
        "vacuum" => ("vacuum", "start"),
        _ => return None,
    })
}

pub fn call_service(
    domain: &str,
    service: &str,
    data: Value,
    target: Value,
    return_response: bool,
) -> Value {
    let mut m = json!({
        "type": "call_service",
        "domain": domain,
        "service": service,
    });
    if !data.is_null() {
        m["service_data"] = data;
    }
    if !target.is_null() {
        m["target"] = target;
    }
    if return_response {
        m["return_response"] = json!(true);
    }
    m
}

pub fn toggle(entity_id: &str, state: Option<&str>) -> Option<Value> {
    let (domain, service) = tap_service(entity_id, state)?;
    Some(call_service(
        domain,
        service,
        Value::Null,
        json!({"entity_id": entity_id}),
        false,
    ))
}

/// Only these domains may be called from the frontend with a free `call` message.
/// This keeps a broken or changed QML file from calling e.g. `homeassistant.restart`.
pub fn call_allowed(domain: &str) -> bool {
    matches!(
        domain,
        "light"
            | "switch"
            | "fan"
            | "cover"
            | "climate"
            | "scene"
            | "script"
            | "button"
            | "input_button"
            | "input_boolean"
            | "input_number"
            | "input_select"
            | "lock"
            | "media_player"
            | "homeassistant"
            | "valve"
            | "vacuum"
            | "humidifier"
            | "water_heater"
            | "automation"
            | "notify"
            | "todo"
    )
}

pub fn homeassistant_service_allowed(service: &str) -> bool {
    matches!(service, "toggle" | "turn_on" | "turn_off")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tap_mapping() {
        assert_eq!(
            tap_service("light.kitchen", Some("on")),
            Some(("homeassistant", "toggle"))
        );
        assert_eq!(tap_service("scene.movie", None), Some(("scene", "turn_on")));
        assert_eq!(
            tap_service("lock.front", Some("locked")),
            Some(("lock", "unlock"))
        );
        assert_eq!(
            tap_service("lock.front", Some("unlocked")),
            Some(("lock", "lock"))
        );
        assert_eq!(tap_service("sensor.temp", None), None);
        assert_eq!(tap_service("bad", None), None);
    }

    #[test]
    fn toggle_command() {
        let c = toggle("switch.fan", None).unwrap();
        assert_eq!(c["domain"], "homeassistant");
        assert_eq!(c["target"]["entity_id"], "switch.fan");
        assert!(c.get("service_data").is_none());
    }

    #[test]
    fn allow_list() {
        assert!(call_allowed("light"));
        assert!(!call_allowed("hassio"));
        assert!(homeassistant_service_allowed("toggle"));
        assert!(!homeassistant_service_allowed("restart"));
    }
}
