//! Minimal Home Assistant WebSocket API client.
//! Docs: https://developers.home-assistant.io/docs/api/websocket

use anyhow::{anyhow, bail, Context, Result};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{mpsc, oneshot};
use tokio_tungstenite::tungstenite::Message;

pub const COMMAND_TIMEOUT: Duration = Duration::from_secs(15);
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug)]
pub enum HaEvent {
    /// `event` message for a subscription. `generation` identifies the connection.
    Event {
        generation: u64,
        event: Value,
    },
    Disconnected {
        generation: u64,
        reason: String,
    },
}

type Pending = Arc<Mutex<HashMap<u64, oneshot::Sender<Value>>>>;

#[derive(Clone)]
pub struct HaClient {
    out: mpsc::UnboundedSender<Message>,
    pending: Pending,
    next_id: Arc<AtomicU64>,
    pub ha_version: String,
}

impl HaClient {
    pub async fn connect(
        ws_url: &str,
        token: &str,
        generation: u64,
        events: mpsc::UnboundedSender<HaEvent>,
    ) -> Result<Self> {
        let (stream, _) =
            tokio::time::timeout(CONNECT_TIMEOUT, tokio_tungstenite::connect_async(ws_url))
                .await
                .map_err(|_| anyhow!("connect timeout"))?
                .context("websocket connect")?;
        let (mut sink, mut source) = stream.split();

        // auth_required -> auth -> auth_ok / auth_invalid
        let first = next_json(&mut source).await?;
        if first["type"] != "auth_required" {
            bail!("unexpected first message: {}", first["type"]);
        }
        sink.send(Message::Text(
            json!({"type": "auth", "access_token": token}).to_string(),
        ))
        .await?;
        let auth = next_json(&mut source).await?;
        match auth["type"].as_str() {
            Some("auth_ok") => {}
            Some("auth_invalid") => bail!(
                "token rejected by Home Assistant: {}",
                auth["message"].as_str().unwrap_or("")
            ),
            other => bail!("unexpected auth reply: {other:?}"),
        }
        let ha_version = auth["ha_version"].as_str().unwrap_or("").to_string();

        let (out, mut out_rx) = mpsc::unbounded_channel::<Message>();
        tokio::spawn(async move {
            while let Some(m) = out_rx.recv().await {
                if sink.send(m).await.is_err() {
                    break;
                }
            }
            let _ = sink.close().await;
        });

        let pending: Pending = Arc::new(Mutex::new(HashMap::new()));
        let p2 = pending.clone();
        tokio::spawn(async move {
            let reason = loop {
                match source.next().await {
                    Some(Ok(Message::Text(t))) => {
                        let Ok(v) = serde_json::from_str::<Value>(&t) else {
                            continue;
                        };
                        dispatch(v, &p2, &events, generation);
                    }
                    Some(Ok(Message::Close(f))) => break format!("closed by server: {f:?}"),
                    Some(Ok(_)) => {}
                    Some(Err(e)) => break format!("read error: {e}"),
                    None => break "stream ended".to_string(),
                }
            };
            p2.lock().unwrap().clear(); // drop senders -> callers get an error
            let _ = events.send(HaEvent::Disconnected { generation, reason });
        });

        Ok(Self {
            out,
            pending,
            next_id: Arc::new(AtomicU64::new(1)),
            ha_version,
        })
    }

    /// Send a command and wait for its `result` (or `pong`). Returns the `result` field.
    pub async fn command(&self, mut msg: Value) -> Result<Value> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        msg["id"] = json!(id);
        let (tx, rx) = oneshot::channel();
        self.pending.lock().unwrap().insert(id, tx);
        if self.out.send(Message::Text(msg.to_string())).is_err() {
            self.pending.lock().unwrap().remove(&id);
            bail!("connection closed");
        }
        let reply = match tokio::time::timeout(COMMAND_TIMEOUT, rx).await {
            Ok(Ok(v)) => v,
            Ok(Err(_)) => bail!("connection closed"),
            Err(_) => {
                self.pending.lock().unwrap().remove(&id);
                bail!("timeout waiting for {}", msg["type"]);
            }
        };
        parse_result(reply)
    }

    pub async fn ping(&self) -> Result<()> {
        self.command(json!({"type": "ping"})).await.map(|_| ())
    }

    pub fn close(&self) {
        let _ = self.out.send(Message::Close(None));
    }
}

fn dispatch(v: Value, pending: &Pending, events: &mpsc::UnboundedSender<HaEvent>, generation: u64) {
    match v["type"].as_str() {
        Some("result") | Some("pong") => {
            if let Some(id) = v["id"].as_u64() {
                if let Some(tx) = pending.lock().unwrap().remove(&id) {
                    let _ = tx.send(v);
                }
            }
        }
        Some("event") => {
            let _ = events.send(HaEvent::Event {
                generation,
                event: v["event"].clone(),
            });
        }
        _ => {}
    }
}

pub fn parse_result(reply: Value) -> Result<Value> {
    if reply["type"] == "pong" {
        return Ok(Value::Null);
    }
    if reply["success"].as_bool() == Some(true) {
        Ok(reply.get("result").cloned().unwrap_or(Value::Null))
    } else {
        let code = reply["error"]["code"].as_str().unwrap_or("unknown_error");
        let message = reply["error"]["message"].as_str().unwrap_or("");
        bail!("{code}: {message}")
    }
}

async fn next_json<S>(source: &mut S) -> Result<Value>
where
    S: futures_util::Stream<Item = Result<Message, tokio_tungstenite::tungstenite::Error>> + Unpin,
{
    loop {
        match source.next().await {
            Some(Ok(Message::Text(t))) => return Ok(serde_json::from_str(&t)?),
            Some(Ok(Message::Close(_))) | None => bail!("connection closed during handshake"),
            Some(Ok(_)) => continue,
            Some(Err(e)) => return Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn result_parsing() {
        assert_eq!(
            parse_result(json!({"type":"result","success":true,"result":[1]})).unwrap(),
            json!([1])
        );
        assert_eq!(
            parse_result(json!({"type":"pong","id":3})).unwrap(),
            Value::Null
        );
        let e = parse_result(json!({"type":"result","success":false,"error":{"code":"not_found","message":"Unknown"}}))
            .unwrap_err();
        assert_eq!(e.to_string(), "not_found: Unknown");
    }
}
