//! Texts of the Thuis design in English and Dutch. The language is `LANG` in the house config
//! (`en` or `nl`); without it Dutch, as the Thuis panel.

use serde_json::Value;

/// `en` or `nl` from the house config.
pub fn of(cfg: &Value) -> &'static str {
    match cfg["LANG"].as_str() {
        Some(l) if l.starts_with("en") => "en",
        _ => "nl",
    }
}

/// The text for `key`; `{n}` is replaced by the caller where the text has one.
pub fn tr(lang: &str, key: &str) -> &'static str {
    let row = TEXTS.iter().find(|r| r.0 == key);
    match (row, lang) {
        (Some(r), "en") => r.1,
        (Some(r), _) => r.2,
        (None, _) => "",
    }
}

/// key, English, Dutch
const TEXTS: &[(&str, &str, &str)] = &[
    ("unavailable", "Unavailable", "Niet bereikbaar"),
    ("on", "On", "Aan"),
    ("off", "Off", "Uit"),
    ("open", "Open", "Open"),
    ("closed", "Closed", "Dicht"),
    ("opening", "Opening", "Gaat open"),
    ("closing", "Closing", "Gaat dicht"),
    ("stopped", "Stopped", "Gestopt"),
    ("unknown", "Unknown", "Onbekend"),
    ("playing", "Playing", "Speelt"),
    ("playing_title", "Playing {n}", "Speelt {n}"),
    ("paused", "Paused", "Gepauzeerd"),
    ("idle", "Idle", "Klaar"),
    ("standby", "Standby", "Stand-by"),
    ("docked", "Docked", "In het station"),
    ("cleaning", "Cleaning", "Is aan het poetsen"),
    ("returning", "Going back", "Gaat terug"),
    ("error", "Error", "Fout"),
    ("humidity", "{n}% humidity", "{n}% vochtig"),
    ("light_on", "light on", "lamp aan"),
    ("lights_on", "lights on", "lampen aan"),
    ("garage", "Garage door", "Garagepoort"),
    ("to_grid", "To the grid", "Naar het net"),
    ("from_grid", "From the grid", "Van het net"),
    ("oil", "Heating oil", "Mazout"),
    ("front_door", "Front door", "Voordeur"),
    (
        "no_person",
        "No person linked to this user",
        "Geen persoon gekoppeld aan deze gebruiker",
    ),
    ("away", "You are away", "Je bent weg"),
    ("home", "You are home", "Je bent thuis"),
    ("room_unknown", "Room unknown", "Kamer onbekend"),
    ("you_are_in", "You are in", "Je bent in"),
    ("all_off", "All off", "Alles uit"),
    ("one_device_on", "1 device on", "1 toestel aan"),
    ("devices_on", "{n} devices on", "{n} toestellen aan"),
    ("battery_pct", "battery {n}%", "batterij {n}%"),
    ("solar", "Solar", "Zon"),
    ("house", "House", "Huis"),
    ("to_grid_short", "To grid", "Naar net"),
    ("grid", "Grid", "Net"),
    ("battery", "Battery", "Batterij"),
    ("days", "{n} days", "{n} dagen"),
    ("door_light", "Door light", "Voordeur licht"),
    ("today", "Today", "Vandaag"),
    ("tomorrow", "Tomorrow", "Morgen"),
    ("all_day", "All day", "Hele dag"),
    ("now_deg", "now {n}°", "nu {n}°"),
    ("to_deg", " to {n}°", " naar {n}°"),
    ("cools", "Cooling", "Koelt"),
    ("heats", "Heating", "Verwarmt"),
    ("auto", "Automatic", "Automatisch"),
    ("dries", "Drying", "Droogt"),
    ("fans", "Fan", "Ventileert"),
    ("heating_suffix", ", heating", ", verwarmt"),
    ("airco", "Air conditioner", "Airco"),
    ("radiator", "Radiator", "Radiator"),
    ("at_home", "Home", "Thuis"),
    ("not_home", "Away", "Weg"),
    ("charging", "charging {n}", "laadt {n}"),
    ("discharging", "discharging {n}", "ontlaadt {n}"),
    ("batt_idle", "idle", "rust"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn language_and_texts() {
        assert_eq!(of(&json!({})), "nl");
        assert_eq!(of(&json!({"LANG": "en"})), "en");
        assert_eq!(tr("en", "all_off"), "All off");
        assert_eq!(tr("nl", "all_off"), "Alles uit");
        assert_eq!(tr("en", "nope"), "");
        for r in TEXTS {
            assert!(
                !r.1.is_empty() && !r.2.is_empty(),
                "{} has an empty text",
                r.0
            );
            assert_eq!(
                r.1.contains("{n}"),
                r.2.contains("{n}"),
                "{}: {{n}} in one language only",
                r.0
            );
        }
    }
}
