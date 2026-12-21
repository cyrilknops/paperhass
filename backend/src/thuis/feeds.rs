//! Weather forecast and agenda, formatted like the Thuis panel (Dutch, local time of HA).

use super::lang::{self, tr};
use super::model::{day_name, month_short};
use crate::ha::calendar::Event;
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;
use serde_json::{json, Value};

pub fn tz(name: &str) -> Tz {
    name.parse().unwrap_or(chrono_tz::Europe::Brussels)
}

/// Minutes east of UTC now, for the QML clock (the tablet's own clock runs in UTC).
pub fn offset_minutes(tz: &Tz, now: DateTime<Utc>) -> i32 {
    use chrono::Offset;
    tz.offset_from_utc_datetime(&now.naive_utc())
        .fix()
        .local_minus_utc()
        / 60
}

/// Start of today (local) and +days, as RFC 3339 for calendar.get_events.
pub fn agenda_range(tz: &Tz, now: DateTime<Utc>, days: i64) -> (String, String) {
    let local = now.with_timezone(tz).date_naive();
    let start = tz
        .from_local_datetime(&local.and_hms_opt(0, 0, 0).unwrap())
        .earliest()
        .unwrap();
    (
        (start).to_rfc3339(),
        (start + Duration::days(days)).to_rfc3339(),
    )
}

fn round_deg(v: &Value) -> String {
    v.as_f64()
        .map(|t| format!("{}°", t.round() as i64))
        .unwrap_or_else(|| "–".into())
}

/// `weather.get_forecasts` response → 5 day tiles.
pub fn forecast(cfg: &Value, result: &Value, weather: &str, tz: &Tz, now: DateTime<Utc>) -> Value {
    let list = &result["response"][weather]["forecast"];
    let today = now.with_timezone(tz).date_naive();
    let days: Vec<Value> = list
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|f| {
            let dt = DateTime::parse_from_rfc3339(f["datetime"].as_str()?).ok()?.with_timezone(tz).date_naive();
            (dt >= today).then_some((dt, f))
        })
        .take(5)
        .map(|(d, f)| {
            let cond = f["condition"].as_str().unwrap_or("");
            let label = if d == today { tr(lang::of(cfg), "today").to_string() } else { day_name(cfg, d.weekday().num_days_from_sunday()).chars().take(2).collect() };
            json!({"day": label, "icon": cfg["WEATHER"][cond][1].as_str().unwrap_or("mdi:weather-cloudy"),
                "text": cfg["WEATHER"][cond][0].as_str().unwrap_or(cond), "max": round_deg(&f["temperature"]), "min": round_deg(&f["templow"])})
        })
        .collect();
    Value::Array(days)
}

fn local_date(s: &str, tz: &Tz) -> Option<NaiveDate> {
    if s.len() == 10 {
        return NaiveDate::parse_from_str(s, "%Y-%m-%d").ok();
    }
    Some(
        DateTime::parse_from_rfc3339(s)
            .ok()?
            .with_timezone(tz)
            .date_naive(),
    )
}

fn hm(s: &str, tz: &Tz) -> String {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(tz).format("%H:%M").to_string())
        .unwrap_or_default()
}

/// Events → days with events (Thuis agenda column): "Vandaag", "Woensdag 9 dec", …
pub fn agenda(cfg: &Value, events: &[Event], tz: &Tz, now: DateTime<Utc>, days: i64) -> Value {
    let today = now.with_timezone(tz).date_naive();
    let cals = cfg["E"]["calendars"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let meta = |id: &str| -> (String, String) {
        cals.iter()
            .find(|c| c[0] == id)
            .map(|c| {
                (
                    c[1].as_str().unwrap_or("").to_string(),
                    c[2].as_str().unwrap_or("").to_string(),
                )
            })
            .unwrap_or_else(|| {
                (
                    id.trim_start_matches("calendar.").to_string(),
                    String::new(),
                )
            })
    };
    let mut out = Vec::new();
    for i in 0..days {
        let day = today + Duration::days(i);
        let mut list: Vec<(bool, String, Value)> = Vec::new();
        for e in events {
            let (Some(s), Some(en)) = (local_date(&e.start, tz), local_date(&e.end, tz)) else {
                continue;
            };
            // all-day end is exclusive; timed events that end at 00:00 belong to the day before
            let last = if e.all_day || (en > s && hm(&e.end, tz) == "00:00") {
                en - Duration::days(1)
            } else {
                en
            };
            if day < s || day > last {
                continue;
            }
            let time = if e.all_day {
                tr(lang::of(cfg), "all_day").to_string()
            } else {
                format!(
                    "{}–{}",
                    if s < day {
                        "…".into()
                    } else {
                        hm(&e.start, tz)
                    },
                    if last > day {
                        "…".into()
                    } else {
                        hm(&e.end, tz)
                    }
                )
            };
            let (name, style) = meta(&e.calendar);
            list.push((!e.all_day, time.clone(), json!({"time": time, "summary": e.summary, "calendar": name, "style": style, "location": e.location})));
        }
        if list.is_empty() {
            continue;
        }
        list.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        let label = match i {
            0 => tr(lang::of(cfg), "today").to_string(),
            1 => tr(lang::of(cfg), "tomorrow").to_string(),
            _ => format!(
                "{} {} {}",
                day_name(cfg, day.weekday().num_days_from_sunday()),
                day.day(),
                month_short(cfg, day.month0())
            ),
        };
        out.push(
            json!({"label": label, "events": list.into_iter().map(|x| x.2).collect::<Vec<_>>()}),
        );
    }
    Value::Array(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::thuis::config::evaluate;

    fn cfg() -> Value {
        evaluate(include_str!("../../tests/fixtures/thuis-sample.js")).unwrap()
    }
    fn now() -> DateTime<Utc> {
        // Monday 7 Dec 2026, 16:30 in Brussels
        Utc.with_ymd_and_hms(2026, 12, 7, 15, 30, 0).unwrap()
    }
    fn ev(cal: &str, s: &str, e: &str, t: &str) -> Event {
        Event {
            calendar: cal.into(),
            summary: t.into(),
            start: s.into(),
            end: e.into(),
            all_day: s.len() == 10,
            location: String::new(),
            description: String::new(),
        }
    }

    #[test]
    fn offset_and_range() {
        let tz = tz("Europe/Brussels");
        assert_eq!(offset_minutes(&tz, now()), 60);
        let (s, e) = agenda_range(&tz, now(), 8);
        assert_eq!(s, "2026-12-07T00:00:00+01:00");
        assert_eq!(e, "2026-12-15T00:00:00+01:00");
    }

    #[test]
    fn english_from_the_dashboard_config() {
        let cfg = evaluate(include_str!("../../tests/fixtures/dashboard-sample.js")).unwrap();
        let tz = tz("Europe/Brussels");
        let r = json!({"response": {"weather.home": {"forecast": [
            {"datetime": "2026-12-07T11:00:00+00:00", "condition": "fog", "temperature": 6.6, "templow": 4.6},
            {"datetime": "2026-12-08T11:00:00+00:00", "condition": "cloudy", "temperature": 5.2, "templow": 4.0}
        ]}}});
        let f = forecast(&cfg, &r, "weather.home", &tz, now());
        assert_eq!(f[0]["day"], "Today");
        assert_eq!(f[0]["text"], "Fog");
        assert_eq!(f[1]["day"], "Tu");
        let events = vec![
            ev("calendar.family", "2026-12-07", "2026-12-08", "Bins"),
            ev(
                "calendar.family",
                "2026-12-08T09:00:00+01:00",
                "2026-12-08T10:00:00+01:00",
                "Dentist",
            ),
            ev(
                "calendar.family",
                "2026-12-09T09:00:00+01:00",
                "2026-12-09T10:00:00+01:00",
                "Football",
            ),
        ];
        let a = agenda(&cfg, &events, &tz, now(), 8);
        assert_eq!(a[0]["label"], "Today");
        assert_eq!(a[0]["events"][0]["time"], "All day");
        assert_eq!(a[0]["events"][0]["calendar"], "Family");
        assert_eq!(a[1]["label"], "Tomorrow");
        assert_eq!(a[2]["label"], "Wednesday 9 Dec");
    }

    #[test]
    fn forecast_tiles() {
        let r = json!({"response": {"weather.home": {"forecast": [
            {"datetime": "2026-12-06T11:00:00+00:00", "condition": "fog", "temperature": 3.0, "templow": 1.0},
            {"datetime": "2026-12-07T11:00:00+00:00", "condition": "fog", "temperature": 6.6, "templow": 4.6},
            {"datetime": "2026-12-08T11:00:00+00:00", "condition": "cloudy", "temperature": 5.2, "templow": 4.0}
        ]}}});
        let f = forecast(&cfg(), &r, "weather.home", &tz("Europe/Brussels"), now());
        assert_eq!(f.as_array().unwrap().len(), 2);
        assert_eq!(f[0]["day"], "Vandaag");
        assert_eq!(f[0]["max"], "7°");
        assert_eq!(f[0]["icon"], "mdi:weather-fog");
        assert_eq!(f[1]["day"], "Di");
    }

    #[test]
    fn agenda_days() {
        let events = vec![
            ev("calendar.afval", "2026-12-07", "2026-12-08", "Glas"),
            ev(
                "calendar.sample_245",
                "2026-12-07T08:00:00+01:00",
                "2026-12-07T08:30:00+01:00",
                "Boodschappen",
            ),
            ev(
                "calendar.sample_245",
                "2026-12-09T14:00:00+01:00",
                "2026-12-09T15:00:00+01:00",
                "Fietsenmaker",
            ),
            ev(
                "calendar.sample_245",
                "2026-12-10T22:00:00+01:00",
                "2026-12-11T00:00:00+01:00",
                "Film",
            ),
        ];
        let a = agenda(&cfg(), &events, &tz("Europe/Brussels"), now(), 8);
        assert_eq!(a[0]["label"], "Vandaag");
        assert_eq!(a[0]["events"][0]["time"], "Hele dag");
        assert_eq!(a[0]["events"][0]["calendar"], "Afval");
        assert_eq!(a[0]["events"][1]["time"], "08:00–08:30");
        assert_eq!(a[1]["label"], "Woensdag 9 dec");
        assert_eq!(a[2]["events"][0]["time"], "22:00–00:00");
        assert_eq!(a.as_array().unwrap().len(), 3);
    }
}
