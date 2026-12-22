//! End-to-end test: fake Home Assistant WebSocket server + fake AppLoad frontend.

use crate::app::App;
use crate::ipc::{self, IpcMessage};

/// Fake frontend that sends exactly like AppLoad (header + payload packet, even when empty).
struct AppLoadFront(i32);
impl AppLoadFront {
    fn send(&self, t: u32, s: &str) {
        ipc::appload_send(self.0, t, s.as_bytes());
    }
    fn send_json(&self, t: u32, v: &Value) {
        self.send(t, &v.to_string());
    }
}
use crate::protocol::*;
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use tokio_tungstenite::tungstenite::Message;

fn state(id: &str, s: &str) -> Value {
    json!({"entity_id": id, "state": s, "attributes": {"friendly_name": id}, "last_changed": "2026-12-07T10:00:00+00:00"})
}

/// Fake HA. Reports every call_service to `calls`. Sends one state_changed after the first toggle.
async fn fake_ha(listener: TcpListener, calls: mpsc::UnboundedSender<Value>) {
    fake_ha_with(listener, calls, None, None).await
}

/// Accept connections all the time: plain HTTP GETs for the house config files (like HA's static
/// path) are answered here; the first other connection is the WebSocket API and is returned.
async fn accept_ws(
    listener: TcpListener,
    panel: Option<&'static str>,
    own: Option<&'static str>,
) -> tokio::net::TcpStream {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let (ws_tx, mut ws_rx) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        loop {
            let Ok((mut tcp, _)) = listener.accept().await else {
                return;
            };
            let mut buf = [0u8; 64];
            let n = tcp.peek(&mut buf).await.unwrap_or(0);
            let file = if buf[..n].starts_with(b"GET /my_panel/") {
                Some(panel)
            } else if buf[..n].starts_with(b"GET /paperhass_dashboard/") {
                Some(own)
            } else {
                None
            };
            if let Some(file) = file {
                let mut req = vec![0u8; 4096];
                let _ = tcp.read(&mut req).await;
                let resp = match file {
                    Some(body) => format!("HTTP/1.1 200 OK\r\nContent-Type: text/javascript\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}", body.len(), body),
                    None => "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n".to_string(),
                };
                let _ = tcp.write_all(resp.as_bytes()).await;
            } else if ws_tx.send(tcp).is_err() {
                return;
            }
        }
    });
    ws_rx.recv().await.unwrap()
}

/// Registry and other answers for the Dashboard mode.
fn house_answer(m: &Value) -> Option<Value> {
    Some(match m["type"].as_str()? {
        "auth/current_user" => json!({"id": "u1", "name": "Alex"}),
        "get_config" => json!({"time_zone": "Europe/Brussels"}),
        "config/area_registry/list" => json!([
            {"area_id": "kitchen", "name": "Keuken", "icon": "mdi:chef-hat", "floor_id": "main_floor"},
            {"area_id": "bedroom", "name": "Slaapkamer", "icon": "mdi:bed", "floor_id": "upstairs"}]),
        "config/floor_registry/list" => {
            json!([{"floor_id": "main_floor", "name": "Downstairs", "level": 0}])
        }
        "config/device_registry/list" => json!([]),
        "config/entity_registry/list" => json!([
            {"entity_id": "light.kitchen", "area_id": "kitchen", "platform": "zha"},
            {"entity_id": "switch.sample_251", "area_id": "kitchen", "platform": "zha"}]),
        _ => return None,
    })
}

async fn fake_ha_with(
    listener: TcpListener,
    calls: mpsc::UnboundedSender<Value>,
    panel: Option<&'static str>,
    own: Option<&'static str>,
) {
    let tcp = accept_ws(listener, panel, own).await;
    let ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
    let (mut tx, mut rx) = ws.split();
    let send = |v: Value| Message::Text(v.to_string());
    tx.send(send(
        json!({"type": "auth_required", "ha_version": "2026.12.0"}),
    ))
    .await
    .unwrap();
    let auth: Value = match rx.next().await.unwrap().unwrap() {
        Message::Text(t) => serde_json::from_str(&t).unwrap(),
        _ => panic!(),
    };
    assert_eq!(auth["access_token"], "secret");
    tx.send(send(json!({"type": "auth_ok", "ha_version": "2026.12.0"})))
        .await
        .unwrap();
    let mut sub_id = 0;
    let fixture: Value =
        serde_json::from_str(include_str!("../tests/fixtures/lovelace_masonry.json")).unwrap();
    while let Some(Ok(Message::Text(t))) = rx.next().await {
        let m: Value = serde_json::from_str(&t).unwrap();
        if std::env::var("PAPERHASS_DEBUG").is_ok() {
            eprintln!("[fake] {} {}", m["type"], m["service"]);
        }
        let id = m["id"].as_u64().unwrap();
        let ok = |r: Value| json!({"id": id, "type": "result", "success": true, "result": r});
        match m["type"].as_str().unwrap() {
            "subscribe_events" => {
                sub_id = id;
                tx.send(send(ok(Value::Null))).await.unwrap();
            }
            "get_states" => tx
                .send(send(ok(json!([
                    state("light.kitchen", "off"),
                    state("light.living", "on"),
                    state("calendar.family", "off")
                ]))))
                .await
                .unwrap(),
            "lovelace/config" => {
                assert_eq!(m["url_path"], "tablet");
                tx.send(send(ok(fixture.clone()))).await.unwrap();
            }
            "call_service" => {
                calls.send(m.clone()).unwrap();
                tx.send(send(ok(json!({"context": {}})))).await.unwrap();
                if m["service"] != "toggle" {
                    continue;
                }
                tx.send(send(json!({"id": sub_id, "type": "event", "event": {
                    "event_type": "state_changed",
                    "data": {"entity_id": "light.kitchen", "new_state": state("light.kitchen", "on")}
                }})))
                .await
                .unwrap();
            }
            "ping" => tx
                .send(send(json!({"id": id, "type": "pong"})))
                .await
                .unwrap(),
            _ => match house_answer(&m) {
                Some(r) => tx.send(send(ok(r))).await.unwrap(),
                None => panic!("unexpected {}", m["type"]),
            },
        }
    }
}

async fn wait_for(
    rx: &mut mpsc::UnboundedReceiver<IpcMessage>,
    ty: u32,
    pred: impl Fn(&Value) -> bool,
) -> Value {
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let m = rx.recv().await.expect("channel open");
            if m.msg_type == ty {
                let v: Value = serde_json::from_str(&m.contents).unwrap();
                if pred(&v) {
                    return v;
                }
            }
        }
    })
    .await
    .unwrap_or_else(|_| panic!("timeout waiting for message {ty}"))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn full_flow() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (calls_tx, mut calls_rx) = mpsc::unbounded_channel();
    tokio::spawn(fake_ha(listener, calls_tx));

    let dir = std::env::temp_dir().join(format!("paperhass-e2e-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = dir.join("config.toml");
    std::fs::write(
        &cfg,
        format!("url = \"http://127.0.0.1:{port}\"\ntoken = \"secret\"\ndashboard = \"tablet\"\nthrottle_ms = 100\nwritable = [\"calendar.family\"]\n"),
    )
    .unwrap();

    let (a, b) = ipc::socketpair();
    let (backend_tx, backend_rx) = ipc::start(a);
    let (_front_tx, mut front_rx) = ipc::start(b);
    let front = AppLoadFront(b);
    tokio::spawn(App::new(cfg.clone(), backend_tx).run(backend_rx));

    front.send(F_HELLO, "");
    let layout = wait_for(&mut front_rx, B_LAYOUT, |_| true).await;
    assert_eq!(layout["views"][0]["cards"][0]["type"], "entities");
    let states = wait_for(&mut front_rx, B_STATES, |_| true).await;
    assert_eq!(states["light.kitchen"]["s"], "off");
    assert!(states.get("light.living").is_some());
    wait_for(&mut front_rx, B_STATUS, |v| v["state"] == "connected").await;

    // tap -> service call -> state event -> throttled snapshot
    front.send_json(F_TOGGLE, &json!({"entity_id": "light.kitchen"}));
    let call = tokio::time::timeout(Duration::from_secs(5), calls_rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(call["domain"], "homeassistant");
    assert_eq!(call["service"], "toggle");
    assert_eq!(call["target"]["entity_id"], "light.kitchen");
    wait_for(&mut front_rx, B_STATES, |v| v["light.kitchen"]["s"] == "on").await;

    // blocked service
    front.send_json(
        F_CALL,
        &json!({"domain": "homeassistant", "service": "restart"}),
    );
    let err = wait_for(&mut front_rx, B_ERROR, |_| true).await;
    assert!(err["message"].as_str().unwrap().contains("not allowed"));

    // calendar create validation (not writable)
    front.send_json(F_CAL_CREATE, &json!({"calendar": "calendar.work", "summary": "x", "start": "2026-12-08", "end": "2026-12-09", "all_day": true}));
    let r = wait_for(&mut front_rx, B_CAL_RESULT, |_| true).await;
    assert_eq!(r["ok"], false);

    // settings save writes the file
    front.send_json(
        F_SAVE_SETTINGS,
        &json!({"dashboard": "tablet", "calendars": ["calendar.family"], "writable": [], "week_start": 0}),
    );
    wait_for(&mut front_rx, B_SETTINGS, |v| {
        v["calendars"][0] == "calendar.family"
            && v["writable"].as_array().unwrap().is_empty()
            && v["week_start"] == 0
    })
    .await;
    let saved = std::fs::read_to_string(&cfg).unwrap();
    assert!(saved.contains("calendar.family"));
    assert!(saved.contains("week_start = 0"));
    assert!(saved.contains("secret")); // token kept

    std::fs::remove_dir_all(dir).ok();
}

#[tokio::test]
async fn missing_config_reports_status() {
    let (a, b) = ipc::socketpair();
    let (backend_tx, backend_rx) = ipc::start(a);
    let (_front_tx, mut front_rx) = ipc::start(b);
    let front = AppLoadFront(b);
    tokio::spawn(App::new("/nonexistent/paperhass.toml".into(), backend_tx).run(backend_rx));
    front.send(F_HELLO, "");
    let s = wait_for(&mut front_rx, B_STATUS, |v| v["state"] == "no_config").await;
    assert!(s["message"].as_str().unwrap().contains("cannot read"));
}

/// Dashboard mode end to end: the backend downloads a custom panel file from the fake HA, runs its config,
/// reads the registries and sends the home model; a state change updates only the changed sections.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn design_mode_flow() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (calls_tx, mut calls_rx) = mpsc::unbounded_channel();
    tokio::spawn(fake_ha_with(
        listener,
        calls_tx,
        Some(include_str!("../tests/fixtures/panel-sample.js")),
        None,
    ));

    let dir = std::env::temp_dir().join(format!("paperhass-design-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = dir.join("config.toml");
    std::fs::write(&cfg, format!("url = \"http://127.0.0.1:{port}\"\ntoken = \"secret\"\ndashboard = \"tablet\"\npanel_path = \"/my_panel/panel.js\"\nthrottle_ms = 100\n")).unwrap();

    let (a, b) = ipc::socketpair();
    let (backend_tx, backend_rx) = ipc::start(a);
    let (_front_tx, mut front_rx) = ipc::start(b);
    let front = AppLoadFront(b);
    tokio::spawn(App::new(cfg.clone(), backend_tx).run(backend_rx));
    front.send(F_HELLO, "");

    wait_for(&mut front_rx, B_HOME, |v| {
        v["section"] == "mode" && v["data"] == "design"
    })
    .await;
    let floors = wait_for(&mut front_rx, B_HOME, |v| v["section"] == "floors").await;
    let kitchen = &floors["data"][0]["areas"][0];
    assert_eq!(kitchen["name"], "Keuken");
    assert_eq!(kitchen["icon"], "mdi:chef-hat");
    assert_eq!(kitchen["devices"].as_array().unwrap().len(), 1); // switch.sample_251 has no state
    let facts = wait_for(&mut front_rx, B_HOME, |v| v["section"] == "facts").await;
    assert_eq!(facts["data"][0]["value"], "0");
    assert!(
        dir.join("house-panel.json").exists(),
        "config cached for offline start"
    );

    // toggle -> state_changed -> new facts section with 1 lamp on
    front.send_json(F_TOGGLE, &json!({"entity_id": "light.kitchen"}));
    let mut saw_toggle = false;
    while let Ok(Some(c)) = tokio::time::timeout(Duration::from_secs(5), calls_rx.recv()).await {
        if c["service"] == "toggle" {
            saw_toggle = true;
            break;
        }
    }
    assert!(saw_toggle);
    let facts = wait_for(&mut front_rx, B_HOME, |v| {
        v["section"] == "facts" && v["data"][0]["value"] == "1"
    })
    .await;
    assert_eq!(facts["data"][0]["label"], "lamp aan");
    std::fs::remove_dir_all(dir).ok();
}

/// A custom panel and PaperHass Dashboard both in HA: the custom panel by default, the choice in Settings
/// switches at once and is saved.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn two_house_configs() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let (calls_tx, _calls_rx) = mpsc::unbounded_channel();
    tokio::spawn(fake_ha_with(
        listener,
        calls_tx,
        Some(include_str!("../tests/fixtures/panel-sample.js")),
        Some(include_str!("../tests/fixtures/dashboard-sample.js")),
    ));
    let dir = std::env::temp_dir().join(format!("paperhass-two-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let cfg = dir.join("config.toml");
    std::fs::write(&cfg, format!("url = \"http://127.0.0.1:{port}\"\ntoken = \"secret\"\ndashboard = \"tablet\"\npanel_path = \"/my_panel/panel.js\"\nthrottle_ms = 100\n")).unwrap();

    let (a, b) = ipc::socketpair();
    let (backend_tx, backend_rx) = ipc::start(a);
    let (_front_tx, mut front_rx) = ipc::start(b);
    let front = AppLoadFront(b);
    tokio::spawn(App::new(cfg.clone(), backend_tx).run(backend_rx));
    front.send(F_HELLO, "");

    let s = wait_for(&mut front_rx, B_SETTINGS, |v| {
        v["house_config_used"] == "panel"
    })
    .await;
    assert_eq!(s["house_configs"], json!(["panel", "dashboard"]));
    assert_eq!(s["house_config"], "");

    front.send_json(
        F_SAVE_SETTINGS,
        &json!({"dashboard": "tablet", "calendars": [], "writable": [], "house_config": "dashboard"}),
    );
    let s = wait_for(&mut front_rx, B_SETTINGS, |v| {
        v["house_config_used"] == "dashboard"
    })
    .await;
    assert_eq!(s["house_config"], "dashboard");
    assert!(std::fs::read_to_string(&cfg)
        .unwrap()
        .contains("house_config = \"dashboard\""));
    assert!(dir.join("house.json").exists(), "own cache per source");
    std::fs::remove_dir_all(dir).ok();
}
