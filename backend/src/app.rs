//! Main backend loop: one HA connection, one frontend channel, throttled screen updates.

use crate::config::Config;
use crate::ha::calendar::{self, NewEvent};
use crate::ha::lovelace::{self, Layout};
use crate::ha::services;
use crate::ha::states::{StateStore, CALENDAR_CREATE_EVENT};
use crate::ha::ws::{HaClient, HaEvent};
use crate::ipc::{IpcMessage, IpcSender, MSG_SYSTEM_NEW_COORDINATOR, MSG_SYSTEM_TERMINATE};
use crate::protocol::*;
use serde_json::{json, Value};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::mpsc;

const BACKOFF: &[u64] = &[1, 2, 5, 10, 30];
const PING_EVERY: Duration = Duration::from_secs(30);
const TICK: Duration = Duration::from_millis(500);
/// Wall clock moved this much more than the monotonic clock: the device was asleep.
const RESUME_GAP: Duration = Duration::from_secs(5);

pub struct App {
    cfg: Option<Config>,
    cfg_error: Option<String>,
    cfg_path: PathBuf,
    ipc: IpcSender,
    ha_tx: mpsc::UnboundedSender<HaEvent>,
    ha_rx: mpsc::UnboundedReceiver<HaEvent>,
    client: Option<HaClient>,
    generation: u64,
    layout: Option<Layout>,
    layout_error: Option<String>,
    watched: HashSet<String>,
    store: StateStore,
    state: &'static str,
    message: String,
    last_update_ms: u64,
    backoff: usize,
    next_attempt: Instant,
    last_flush: Instant,
    last_ping: Instant,
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl App {
    pub fn new(cfg_path: PathBuf, ipc: IpcSender) -> Self {
        let (cfg, cfg_error) = match Config::load(&cfg_path) {
            Ok(c) => (Some(c), None),
            Err(e) => (None, Some(format!("{e:#}"))),
        };
        let (ha_tx, ha_rx) = mpsc::unbounded_channel();
        let now = Instant::now();
        App {
            cfg,
            cfg_error,
            cfg_path,
            ipc,
            ha_tx,
            ha_rx,
            client: None,
            generation: 0,
            layout: None,
            layout_error: None,
            watched: HashSet::new(),
            store: StateStore::default(),
            state: "connecting",
            message: String::new(),
            last_update_ms: 0,
            backoff: 0,
            next_attempt: now,
            last_flush: now - Duration::from_secs(3600),
            last_ping: now,
        }
    }

    pub async fn run(mut self, mut ipc_rx: mpsc::UnboundedReceiver<IpcMessage>) {
        if self.cfg.is_none() {
            self.set_status("no_config", self.cfg_error.clone().unwrap_or_default());
        }
        let mut tick = tokio::time::interval(TICK);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut mono = Instant::now();
        let mut wall = SystemTime::now();
        loop {
            if self.client.is_none() && self.cfg.is_some() && Instant::now() >= self.next_attempt {
                self.connect().await;
            }
            tokio::select! {
                m = ipc_rx.recv() => match m {
                    None => break,
                    Some(m) if m.msg_type == MSG_SYSTEM_TERMINATE => break,
                    Some(m) => self.on_ipc(m).await,
                },
                Some(e) = self.ha_rx.recv() => self.on_ha(e),
                _ = tick.tick() => {
                    let (m2, w2) = (Instant::now(), SystemTime::now());
                    let wall_d = w2.duration_since(wall).unwrap_or_default();
                    let mono_d = m2.duration_since(mono);
                    (mono, wall) = (m2, w2);
                    if wall_d > mono_d + RESUME_GAP {
                        eprintln!("[app] resume detected ({}s asleep), reconnecting", (wall_d - mono_d).as_secs());
                        self.drop_client("woke from sleep");
                        self.next_attempt = Instant::now();
                    }
                    self.on_tick().await;
                }
            }
        }
        if let Some(c) = &self.client {
            c.close();
        }
    }

    fn set_status(&mut self, state: &'static str, message: String) {
        self.state = state;
        self.message = message;
        self.send_status();
    }

    fn send_status(&self) {
        let ha_version = self
            .client
            .as_ref()
            .map(|c| c.ha_version.clone())
            .unwrap_or_default();
        let _ = self.ipc.send_json(
            B_STATUS,
            &json!({"state": self.state, "message": self.message, "last_update": self.last_update_ms, "ha_version": ha_version}),
        );
    }

    fn send_error(&self, msg: impl Into<String>) {
        let _ = self.ipc.send_json(B_ERROR, &json!({"message": msg.into()}));
    }

    fn drop_client(&mut self, reason: &str) {
        if let Some(c) = self.client.take() {
            c.close();
            self.set_status("disconnected", reason.to_string());
        }
    }

    async fn connect(&mut self) {
        let cfg = self.cfg.clone().expect("cfg");
        self.generation += 1;
        self.set_status("connecting", cfg.url.clone());
        match HaClient::connect(
            &cfg.ws_url(),
            &cfg.token,
            self.generation,
            self.ha_tx.clone(),
        )
        .await
        {
            Ok(client) => {
                self.client = Some(client);
                self.backoff = 0;
                self.last_ping = Instant::now();
                if let Err(e) = self.load_all().await {
                    self.drop_client("");
                    self.fail(format!("{e:#}"));
                }
            }
            Err(e) => self.fail(format!("{e:#}")),
        }
    }

    fn fail(&mut self, msg: String) {
        let wait = BACKOFF[self.backoff.min(BACKOFF.len() - 1)];
        self.backoff += 1;
        self.next_attempt = Instant::now() + Duration::from_secs(wait);
        eprintln!("[app] connection failed: {msg} (retry in {wait}s)");
        self.set_status("error", format!("{msg} — retry in {wait} s"));
    }

    async fn load_all(&mut self) -> anyhow::Result<()> {
        let client = self.client.clone().expect("client");
        let cfg = self.cfg.clone().expect("cfg");
        client
            .command(json!({"type": "subscribe_events", "event_type": "state_changed"}))
            .await?;
        let states = client.command(json!({"type": "get_states"})).await?;
        self.store.load(&states);

        let mut req = json!({"type": "lovelace/config"});
        if let Some(p) = cfg.dashboard_path() {
            req["url_path"] = json!(p);
        }
        match client.command(req).await {
            Ok(conf) => match lovelace::convert(&conf) {
                Ok(l) => {
                    self.watched = lovelace::entities(&l);
                    self.layout = Some(l);
                    self.layout_error = None;
                }
                Err(e) => self.layout_error = Some(e.to_string()),
            },
            Err(e) => {
                self.layout_error = Some(format!("Cannot load dashboard '{}': {e}", cfg.dashboard))
            }
        }
        self.send_layout();
        self.flush();
        self.set_status("connected", String::new());
        self.send_settings();
        Ok(())
    }

    fn send_layout(&self) {
        match (&self.layout, &self.layout_error) {
            (_, Some(err)) => self.send_error(err.clone()),
            (Some(l), None) => {
                let _ = self.ipc.send_json(B_LAYOUT, l);
            }
            _ => {}
        }
    }

    fn flush(&mut self) {
        let snap = self.store.snapshot(&self.watched);
        let _ = self.ipc.send_json(B_STATES, &snap);
        self.store.dirty = false;
        self.last_flush = Instant::now();
        self.last_update_ms = now_ms();
        self.send_status();
    }

    fn throttle(&self) -> Duration {
        Duration::from_millis(self.cfg.as_ref().map(|c| c.throttle_ms).unwrap_or(2000))
    }

    async fn on_tick(&mut self) {
        if self.store.dirty && self.last_flush.elapsed() >= self.throttle() {
            self.flush();
        }
        if let Some(c) = self.client.clone() {
            if self.last_ping.elapsed() >= PING_EVERY {
                self.last_ping = Instant::now();
                if let Err(e) = c.ping().await {
                    self.drop_client(&format!("ping failed: {e}"));
                    self.next_attempt = Instant::now();
                }
            }
        }
    }

    fn on_ha(&mut self, e: HaEvent) {
        match e {
            HaEvent::Event { generation, event } if generation == self.generation => {
                self.store.apply_event(&event, &self.watched);
            }
            HaEvent::Disconnected { generation, reason }
                if generation == self.generation && self.client.take().is_some() =>
            {
                eprintln!("[app] disconnected: {reason}");
                self.set_status("disconnected", reason);
                self.next_attempt = Instant::now() + Duration::from_secs(1);
            }
            _ => {}
        }
    }

    fn settings_json(&self) -> Value {
        let cfg = self.cfg.as_ref();
        let available: Vec<Value> = self
            .store
            .calendars()
            .into_iter()
            .map(|(id, c)| {
                let f = c.a.get("supported_features").and_then(|x| x.as_u64()).unwrap_or(0);
                json!({"id": id, "name": if c.n.is_empty() { id } else { &c.n }, "can_create": f & CALENDAR_CREATE_EVENT != 0})
            })
            .collect();
        json!({
            "dashboard": cfg.map(|c| c.dashboard.clone()).unwrap_or_default(),
            "calendars": cfg.map(|c| c.calendars.clone()).unwrap_or_default(),
            "writable": cfg.map(|c| c.writable.clone()).unwrap_or_default(),
            "available": available,
            "config_path": self.cfg_path.display().to_string(),
        })
    }

    fn send_settings(&self) {
        let _ = self.ipc.send_json(B_SETTINGS, &self.settings_json());
    }

    fn agenda_calendars(&self) -> Vec<String> {
        let chosen = self
            .cfg
            .as_ref()
            .map(|c| c.calendars.clone())
            .unwrap_or_default();
        if chosen.is_empty() {
            self.store
                .calendars()
                .into_iter()
                .map(|(id, _)| id.to_string())
                .collect()
        } else {
            chosen
        }
    }

    /// Run a command in the background; report failures to the frontend.
    fn spawn_call<F>(&self, cmd: Value, on_ok: F)
    where
        F: FnOnce(&IpcSender, Value) + Send + 'static,
    {
        let Some(client) = self.client.clone() else {
            self.send_error("Not connected to Home Assistant");
            return;
        };
        let ipc = self.ipc.clone();
        tokio::spawn(async move {
            match client.command(cmd).await {
                Ok(v) => on_ok(&ipc, v),
                Err(e) => {
                    let _ = ipc.send_json(B_ERROR, &json!({"message": format!("{e:#}")}));
                }
            }
        });
    }

    async fn on_ipc(&mut self, m: IpcMessage) {
        let body: Value = serde_json::from_str(&m.contents).unwrap_or(Value::Null);
        match m.msg_type {
            MSG_SYSTEM_NEW_COORDINATOR | F_HELLO => {
                self.send_status();
                self.send_layout();
                if self.layout.is_some() {
                    let snap = self.store.snapshot(&self.watched);
                    let _ = self.ipc.send_json(B_STATES, &snap);
                }
                self.send_settings();
                if self.client.is_none() && self.cfg.is_some() {
                    self.next_attempt = Instant::now();
                    self.backoff = 0;
                }
            }
            F_REFRESH => {
                if self.client.is_some() {
                    if let Err(e) = self.load_all().await {
                        self.drop_client(&format!("{e:#}"));
                    }
                } else {
                    if let Ok(c) = Config::load(&self.cfg_path) {
                        self.cfg = Some(c);
                    }
                    self.next_attempt = Instant::now();
                    self.backoff = 0;
                }
            }
            F_TOGGLE => {
                let id = body["entity_id"].as_str().unwrap_or("");
                match services::toggle(id, self.store.state_of(id)) {
                    Some(cmd) => self.spawn_call(cmd, |_, _| {}),
                    None => self.send_error(format!("{id} cannot be toggled")),
                }
            }
            F_CALL => {
                let domain = body["domain"].as_str().unwrap_or("");
                let service = body["service"].as_str().unwrap_or("");
                let allowed = services::call_allowed(domain)
                    && (domain != "homeassistant"
                        || services::homeassistant_service_allowed(service));
                if !allowed || service.is_empty() {
                    self.send_error(format!("{domain}.{service} is not allowed from the tablet"));
                    return;
                }
                let cmd = services::call_service(
                    domain,
                    service,
                    body["data"].clone(),
                    body["target"].clone(),
                    false,
                );
                self.spawn_call(cmd, |_, _| {});
            }
            F_CAL_RANGE => {
                let start = body["start"].as_str().unwrap_or("").to_string();
                let end = body["end"].as_str().unwrap_or("").to_string();
                let cals = self.agenda_calendars();
                if cals.is_empty() {
                    let _ = self.ipc.send_json(
                        B_CAL_EVENTS,
                        &json!({"start": start, "end": end, "events": []}),
                    );
                    return;
                }
                let cmd = calendar::get_events_command(&cals, &start, &end);
                self.spawn_call(cmd, move |ipc, v| {
                    let _ = ipc.send_json(
                        B_CAL_EVENTS,
                        &json!({"start": start, "end": end, "events": calendar::parse_events(&v)}),
                    );
                });
            }
            F_CAL_CREATE => {
                let writable = self
                    .cfg
                    .as_ref()
                    .map(|c| c.writable.clone())
                    .unwrap_or_default();
                let cmd = serde_json::from_value::<NewEvent>(body)
                    .map_err(anyhow::Error::from)
                    .and_then(|e| calendar::create_event_command(&e, &writable));
                match cmd {
                    Ok(cmd) => {
                        let Some(client) = self.client.clone() else {
                            let _ = self.ipc.send_json(
                                B_CAL_RESULT,
                                &json!({"ok": false, "error": "Not connected"}),
                            );
                            return;
                        };
                        let ipc = self.ipc.clone();
                        tokio::spawn(async move {
                            let r = client.command(cmd).await;
                            let _ = ipc.send_json(
                                B_CAL_RESULT,
                                &match r {
                                    Ok(_) => json!({"ok": true}),
                                    Err(e) => json!({"ok": false, "error": format!("{e:#}")}),
                                },
                            );
                        });
                    }
                    Err(e) => {
                        let _ = self.ipc.send_json(
                            B_CAL_RESULT,
                            &json!({"ok": false, "error": format!("{e:#}")}),
                        );
                    }
                }
            }
            F_GET_SETTINGS => self.send_settings(),
            F_SAVE_SETTINGS => {
                let Some(mut cfg) = self.cfg.clone() else {
                    self.send_error("No config file yet. Run the installer first.");
                    return;
                };
                let list = |k: &str| -> Vec<String> {
                    body[k]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(String::from))
                                .collect()
                        })
                        .unwrap_or_default()
                };
                let old_dash = cfg.dashboard.clone();
                if let Some(d) = body["dashboard"].as_str() {
                    cfg.dashboard = d.trim().to_string();
                }
                cfg.calendars = list("calendars");
                cfg.writable = list("writable");
                if let Err(e) = cfg.save(&self.cfg_path) {
                    self.send_error(format!("Cannot save settings: {e:#}"));
                    return;
                }
                self.cfg = Some(cfg);
                self.send_settings();
                if self
                    .cfg
                    .as_ref()
                    .map(|c| c.dashboard != old_dash)
                    .unwrap_or(false)
                    && self.client.is_some()
                {
                    if let Err(e) = self.load_all().await {
                        self.drop_client(&format!("{e:#}"));
                    }
                }
            }
            other => eprintln!("[app] unknown message type {other}"),
        }
    }
}
