//! Calendar requests: `calendar.get_events` and `calendar.create_event`.

use super::services::call_service;
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Event {
    pub calendar: String,
    pub summary: String,
    pub start: String,
    pub end: String,
    pub all_day: bool,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub location: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
}

pub fn get_events_command(calendars: &[String], start: &str, end: &str) -> Value {
    call_service(
        "calendar",
        "get_events",
        json!({"start_date_time": start, "end_date_time": end}),
        json!({"entity_id": calendars}),
        true,
    )
}

/// Parse the `response` of `calendar.get_events`. Events are sorted by start.
pub fn parse_events(result: &Value) -> Vec<Event> {
    let mut out = Vec::new();
    let resp = result.get("response").unwrap_or(result);
    if let Some(map) = resp.as_object() {
        for (cal, body) in map {
            for e in body["events"].as_array().into_iter().flatten() {
                let start = e["start"].as_str().unwrap_or("").to_string();
                let end = e["end"].as_str().unwrap_or("").to_string();
                out.push(Event {
                    calendar: cal.clone(),
                    summary: e["summary"].as_str().unwrap_or("(no title)").to_string(),
                    // all-day events use a date without time: "2026-12-07"
                    all_day: start.len() == 10,
                    start,
                    end,
                    location: e["location"].as_str().unwrap_or("").to_string(),
                    description: e["description"].as_str().unwrap_or("").to_string(),
                });
            }
        }
    }
    out.sort_by(|a, b| a.start.cmp(&b.start).then(a.summary.cmp(&b.summary)));
    out
}

#[derive(Debug, Deserialize)]
pub struct NewEvent {
    pub calendar: String,
    pub summary: String,
    /// ISO date ("2026-12-07") when all_day, else ISO date-time with offset.
    pub start: String,
    pub end: String,
    #[serde(default)]
    pub all_day: bool,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub location: String,
}

pub fn create_event_command(e: &NewEvent, writable: &[String]) -> Result<Value> {
    if !writable.iter().any(|w| w == &e.calendar) {
        bail!("{} is not in the writable list", e.calendar);
    }
    if e.summary.trim().is_empty() {
        bail!("title is empty");
    }
    if e.end <= e.start && !e.all_day {
        bail!("end must be after start");
    }
    let mut data = if e.all_day {
        json!({"summary": e.summary.trim(), "start_date": &e.start[..10.min(e.start.len())], "end_date": &e.end[..10.min(e.end.len())]})
    } else {
        json!({"summary": e.summary.trim(), "start_date_time": e.start, "end_date_time": e.end})
    };
    if !e.description.trim().is_empty() {
        data["description"] = json!(e.description.trim());
    }
    if !e.location.trim().is_empty() {
        data["location"] = json!(e.location.trim());
    }
    Ok(call_service(
        "calendar",
        "create_event",
        data,
        json!({"entity_id": e.calendar}),
        false,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_sorts() {
        let r = json!({"response": {
            "calendar.work": {"events": [{"start": "2026-12-07T10:00:00+01:00", "end": "2026-12-07T11:00:00+01:00", "summary": "Standup"}]},
            "calendar.family": {"events": [
                {"start": "2026-12-07", "end": "2026-12-08", "summary": "Birthday"},
                {"start": "2026-12-07T18:00:00+01:00", "end": "2026-12-07T19:00:00+01:00", "summary": "Dinner", "location": "Home"}
            ]}
        }});
        let ev = parse_events(&r);
        assert_eq!(
            ev.iter().map(|e| e.summary.as_str()).collect::<Vec<_>>(),
            vec!["Birthday", "Standup", "Dinner"]
        );
        assert!(ev[0].all_day);
        assert!(!ev[1].all_day);
        assert_eq!(ev[2].location, "Home");
    }

    #[test]
    fn create_validation() {
        let w = vec!["calendar.family".to_string()];
        let mut e = NewEvent {
            calendar: "calendar.family".into(),
            summary: "Dentist".into(),
            start: "2026-12-08T09:00:00+01:00".into(),
            end: "2026-12-08T09:30:00+01:00".into(),
            all_day: false,
            description: "".into(),
            location: "".into(),
        };
        let c = create_event_command(&e, &w).unwrap();
        assert_eq!(
            c["service_data"]["start_date_time"],
            "2026-12-08T09:00:00+01:00"
        );
        assert!(c["service_data"].get("description").is_none());

        e.all_day = true;
        e.start = "2026-12-08".into();
        e.end = "2026-12-09".into();
        let c = create_event_command(&e, &w).unwrap();
        assert_eq!(c["service_data"]["start_date"], "2026-12-08");

        e.calendar = "calendar.work".into();
        assert!(create_event_command(&e, &w).is_err());
        e.calendar = "calendar.family".into();
        e.summary = " ".into();
        assert!(create_event_command(&e, &w).is_err());
    }

    #[test]
    fn get_events_shape() {
        let c = get_events_command(&["calendar.a".into()], "s", "e");
        assert_eq!(c["return_response"], true);
        assert_eq!(c["target"]["entity_id"][0], "calendar.a");
    }
}
