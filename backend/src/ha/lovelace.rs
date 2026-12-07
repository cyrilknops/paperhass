//! Convert a Lovelace dashboard config to a small tile model for the e-ink frontend.
//! Cards that the tablet does not know become `Unsupported` so the layout keeps its shape.

use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Layout {
    pub title: String,
    pub views: Vec<View>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct View {
    pub title: String,
    pub cards: Vec<Card>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Row {
    pub entity: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Action {
    Toggle,
    Call {
        domain: String,
        service: String,
        data: Value,
        target: Value,
    },
    None,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Card {
    Entities {
        title: Option<String>,
        rows: Vec<Row>,
    },
    Glance {
        title: Option<String>,
        rows: Vec<Row>,
        columns: u32,
    },
    Tile {
        entity: String,
        name: Option<String>,
    },
    Button {
        entity: Option<String>,
        name: Option<String>,
        action: Action,
    },
    Light {
        entity: String,
        name: Option<String>,
    },
    Sensor {
        entity: String,
        name: Option<String>,
    },
    Thermostat {
        entity: String,
        name: Option<String>,
    },
    Weather {
        entity: String,
        name: Option<String>,
    },
    Calendar {
        title: Option<String>,
        entities: Vec<String>,
    },
    Heading {
        text: String,
    },
    Markdown {
        title: Option<String>,
        text: String,
    },
    Stack {
        direction: String,
        title: Option<String>,
        cards: Vec<Card>,
    },
    Grid {
        columns: u32,
        title: Option<String>,
        cards: Vec<Card>,
    },
    Unsupported {
        card_type: String,
        title: Option<String>,
    },
}

#[derive(Debug, PartialEq)]
pub enum ConvertError {
    Strategy,
    NoViews,
}

impl std::fmt::Display for ConvertError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConvertError::Strategy => write!(f, "This dashboard is auto-generated (strategy). Take control of it in HA, or use a manual dashboard."),
            ConvertError::NoViews => write!(f, "The dashboard has no views."),
        }
    }
}

fn s(v: &Value, k: &str) -> Option<String> {
    v.get(k)
        .and_then(|x| x.as_str())
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
}

fn rows(v: &Value) -> Vec<Row> {
    v.get("entities")
        .and_then(|e| e.as_array())
        .map(|list| {
            list.iter()
                .filter_map(|e| match e {
                    Value::String(id) => Some(Row {
                        entity: id.clone(),
                        name: None,
                    }),
                    Value::Object(_) => s(e, "entity").map(|id| Row {
                        entity: id,
                        name: s(e, "name"),
                    }),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn action(entity: &Option<String>, tap: Option<&Value>) -> Action {
    let kind = tap
        .and_then(|t| s(t, "action"))
        .unwrap_or_else(|| "toggle".into());
    match kind.as_str() {
        "toggle" if entity.is_some() => Action::Toggle,
        "call-service" | "perform-action" => {
            let t = tap.unwrap();
            let full = s(t, "perform_action")
                .or_else(|| s(t, "service"))
                .unwrap_or_default();
            match full.split_once('.') {
                Some((d, sv)) => Action::Call {
                    domain: d.to_string(),
                    service: sv.to_string(),
                    data: t
                        .get("data")
                        .or_else(|| t.get("service_data"))
                        .cloned()
                        .unwrap_or(Value::Null),
                    target: t.get("target").cloned().unwrap_or(Value::Null),
                },
                None => Action::None,
            }
        }
        _ => Action::None,
    }
}

pub fn convert_card(c: &Value) -> Card {
    let t = s(c, "type").unwrap_or_else(|| "unknown".into());
    let title = s(c, "title");
    let entity = s(c, "entity");
    let name = s(c, "name");
    let children = |c: &Value| -> Vec<Card> {
        c.get("cards")
            .and_then(|x| x.as_array())
            .map(|l| l.iter().map(convert_card).collect())
            .unwrap_or_default()
    };
    match t.as_str() {
        "entities" => Card::Entities {
            title,
            rows: rows(c),
        },
        "glance" => Card::Glance {
            title,
            rows: rows(c),
            columns: c
                .get("columns")
                .and_then(|x| x.as_u64())
                .unwrap_or(4)
                .clamp(1, 6) as u32,
        },
        "tile" | "entity" if entity.is_some() => {
            let e = entity.unwrap();
            if t == "entity" {
                Card::Sensor { entity: e, name }
            } else {
                Card::Tile { entity: e, name }
            }
        }
        "button" => {
            let a = action(&entity, c.get("tap_action"));
            Card::Button {
                entity,
                name,
                action: a,
            }
        }
        "light" if entity.is_some() => Card::Light {
            entity: entity.unwrap(),
            name,
        },
        "sensor" | "gauge" if entity.is_some() => Card::Sensor {
            entity: entity.unwrap(),
            name,
        },
        "thermostat" | "humidifier" if entity.is_some() => Card::Thermostat {
            entity: entity.unwrap(),
            name,
        },
        "weather-forecast" if entity.is_some() => Card::Weather {
            entity: entity.unwrap(),
            name,
        },
        "calendar" => Card::Calendar {
            title,
            entities: c
                .get("entities")
                .and_then(|x| x.as_array())
                .map(|l| {
                    l.iter()
                        .filter_map(|e| e.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default(),
        },
        "heading" => Card::Heading {
            text: s(c, "heading").unwrap_or_default(),
        },
        "markdown" => {
            let text = s(c, "content").unwrap_or_default();
            if text.contains("{{") || text.contains("{%") {
                Card::Unsupported {
                    card_type: "markdown (template)".into(),
                    title,
                }
            } else {
                Card::Markdown { title, text }
            }
        }
        "vertical-stack" | "horizontal-stack" => Card::Stack {
            direction: if t == "vertical-stack" {
                "vertical".into()
            } else {
                "horizontal".into()
            },
            title,
            cards: children(c),
        },
        "grid" => Card::Grid {
            columns: c
                .get("columns")
                .and_then(|x| x.as_u64())
                .unwrap_or(3)
                .clamp(1, 6) as u32,
            title,
            cards: children(c),
        },
        // conditional: show the inner card always (the tablet does not evaluate conditions)
        "conditional" => c
            .get("card")
            .map(convert_card)
            .unwrap_or(Card::Unsupported {
                card_type: t,
                title,
            }),
        _ => Card::Unsupported {
            card_type: t,
            title: title.or(name),
        },
    }
}

fn convert_view(v: &Value, index: usize) -> View {
    let title = s(v, "title")
        .or_else(|| s(v, "path"))
        .unwrap_or_else(|| format!("View {}", index + 1));
    let mut cards: Vec<Card> = Vec::new();
    if let Some(list) = v.get("cards").and_then(|x| x.as_array()) {
        let take = if s(v, "type").as_deref() == Some("panel") {
            1
        } else {
            list.len()
        };
        cards.extend(list.iter().take(take).map(convert_card));
    }
    if let Some(sections) = v.get("sections").and_then(|x| x.as_array()) {
        for sec in sections {
            let inner: Vec<Card> = sec
                .get("cards")
                .and_then(|x| x.as_array())
                .map(|l| l.iter().map(convert_card).collect())
                .unwrap_or_default();
            if !inner.is_empty() {
                cards.push(Card::Stack {
                    direction: "vertical".into(),
                    title: s(sec, "title"),
                    cards: inner,
                });
            }
        }
    }
    View { title, cards }
}

pub fn convert(config: &Value) -> Result<Layout, ConvertError> {
    if config.get("strategy").is_some() {
        return Err(ConvertError::Strategy);
    }
    let views = config
        .get("views")
        .and_then(|x| x.as_array())
        .ok_or(ConvertError::NoViews)?;
    if views.is_empty() {
        return Err(ConvertError::NoViews);
    }
    // Views with their own strategy are skipped.
    let views: Vec<View> = views
        .iter()
        .filter(|v| v.get("strategy").is_none())
        .enumerate()
        .map(|(i, v)| convert_view(v, i))
        .collect();
    if views.is_empty() {
        return Err(ConvertError::Strategy);
    }
    Ok(Layout {
        title: s(config, "title").unwrap_or_else(|| "Home".into()),
        views,
    })
}

fn collect(card: &Card, out: &mut HashSet<String>) {
    match card {
        Card::Entities { rows, .. } | Card::Glance { rows, .. } => {
            out.extend(rows.iter().map(|r| r.entity.clone()))
        }
        Card::Tile { entity, .. }
        | Card::Light { entity, .. }
        | Card::Sensor { entity, .. }
        | Card::Thermostat { entity, .. }
        | Card::Weather { entity, .. } => {
            out.insert(entity.clone());
        }
        Card::Button {
            entity: Some(e), ..
        } => {
            out.insert(e.clone());
        }
        Card::Calendar { entities, .. } => out.extend(entities.iter().cloned()),
        Card::Stack { cards, .. } | Card::Grid { cards, .. } => {
            cards.iter().for_each(|c| collect(c, out))
        }
        _ => {}
    }
}

/// All entity ids referenced by the layout.
pub fn entities(layout: &Layout) -> HashSet<String> {
    let mut out = HashSet::new();
    for v in &layout.views {
        for c in &v.cards {
            collect(c, &mut out);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fixture(name: &str) -> Value {
        let p = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_str(&std::fs::read_to_string(p).unwrap()).unwrap()
    }

    #[test]
    fn masonry_fixture() {
        let l = convert(&fixture("lovelace_masonry.json")).unwrap();
        assert_eq!(l.title, "Tablet");
        assert_eq!(l.views.len(), 2);
        let v = &l.views[0];
        assert_eq!(v.title, "Home");
        assert!(
            matches!(&v.cards[0], Card::Entities { rows, .. } if rows.len() == 3 && rows[1].name.as_deref() == Some("Kitchen"))
        );
        assert!(matches!(&v.cards[1], Card::Light { .. }));
        assert!(
            matches!(&v.cards[2], Card::Button { action: Action::Call { domain, service, .. }, .. } if domain == "scene" && service == "turn_on")
        );
        assert!(
            matches!(&v.cards[3], Card::Unsupported { card_type, .. } if card_type == "custom:mushroom-chips-card")
        );
        assert!(
            matches!(&v.cards[4], Card::Stack { direction, cards, .. } if direction == "horizontal" && cards.len() == 2)
        );
        let ents = entities(&l);
        assert!(ents.contains("light.kitchen"));
        assert!(ents.contains("climate.living"));
        assert!(ents.contains("calendar.family"));
    }

    #[test]
    fn sections_fixture() {
        let l = convert(&fixture("lovelace_sections.json")).unwrap();
        let v = &l.views[0];
        assert_eq!(v.cards.len(), 2);
        match &v.cards[0] {
            Card::Stack { cards, .. } => {
                assert!(matches!(&cards[0], Card::Heading { text } if text == "Living"));
                assert!(matches!(&cards[1], Card::Tile { entity, .. } if entity == "light.living"));
            }
            c => panic!("unexpected {c:?}"),
        }
    }

    #[test]
    fn strategy_is_reported() {
        assert_eq!(
            convert(&json!({"strategy": {"type": "original-states"}})),
            Err(ConvertError::Strategy)
        );
        assert_eq!(convert(&json!({"views": []})), Err(ConvertError::NoViews));
    }

    #[test]
    fn markdown_templates_unsupported() {
        assert!(matches!(
            convert_card(&json!({"type":"markdown","content":"Hi {{ now() }}"})),
            Card::Unsupported { .. }
        ));
        assert!(matches!(
            convert_card(&json!({"type":"markdown","content":"Hi"})),
            Card::Markdown { .. }
        ));
    }

    #[test]
    fn button_defaults() {
        assert_eq!(
            convert_card(&json!({"type":"button","entity":"switch.a"})),
            Card::Button {
                entity: Some("switch.a".into()),
                name: None,
                action: Action::Toggle
            }
        );
        assert_eq!(
            convert_card(&json!({"type":"button","name":"x","tap_action":{"action":"navigate"}})),
            Card::Button {
                entity: None,
                name: Some("x".into()),
                action: Action::None
            }
        );
    }

    #[test]
    fn panel_view_takes_first_card() {
        let l = convert(&json!({"views":[{"type":"panel","cards":[{"type":"tile","entity":"a.b"},{"type":"tile","entity":"c.d"}]}]})).unwrap();
        assert_eq!(l.views[0].cards.len(), 1);
    }
}
