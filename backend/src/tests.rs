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
    let (tcp, _) = listener.accept().await.unwrap();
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
            other => panic!("unexpected {other}"),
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
        &json!({"dashboard": "tablet", "calendars": ["calendar.family"], "writable": []}),
    );
    wait_for(&mut front_rx, B_SETTINGS, |v| {
        v["calendars"][0] == "calendar.family" && v["writable"].as_array().unwrap().is_empty()
    })
    .await;
    let saved = std::fs::read_to_string(&cfg).unwrap();
    assert!(saved.contains("calendar.family"));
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
