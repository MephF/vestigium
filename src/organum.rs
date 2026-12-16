//! *Organum*: el instrumento. Habla con mpv, que es quien toca la música.
//!
//! Cliente mínimo del IPC JSON de mpv (`--input-ipc-server`).
//!
//! Cada línea que se envía es `{"command": [...], "request_id": N}`; mpv responde con el mismo
//! `request_id`. Las líneas sin `request_id` son eventos (cambios de propiedad, etc.).

use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::net::UnixStream;
use tokio::net::unix::{OwnedReadHalf, OwnedWriteHalf};
use tokio::process::Command;
use tokio::sync::{Mutex, mpsc, oneshot};

type Reply = Result<Value, String>;
type Pending = Arc<StdMutex<HashMap<u64, oneshot::Sender<Reply>>>>;

#[derive(Debug)]
pub enum Event {
    PropertyChange {
        name: String,
        data: Value,
    },
    PlaybackRestart,
    /// mpv no pudo abrir o reproducir la entrada de la cola `entry_id` (`end-file` con error).
    LoadFailed {
        entry_id: i64,
    },
    /// Mensaje del registro de mpv (pedido con `request_log_messages`).
    Log {
        prefix: String,
        level: String,
        text: String,
    },
    /// mpv cerró la conexión (salió).
    Shutdown,
}

#[derive(Clone)]
pub struct Mpv {
    inner: Arc<Inner>,
}

struct Inner {
    writer: Mutex<OwnedWriteHalf>,
    pending: Pending,
    next_id: AtomicU64,
}

impl Mpv {
    pub async fn connect(socket: &Path) -> std::io::Result<(Self, mpsc::UnboundedReceiver<Event>)> {
        let stream = UnixStream::connect(socket).await?;
        let (read, write) = stream.into_split();
        let pending: Pending = Arc::default();
        let (tx, rx) = mpsc::unbounded_channel();
        tokio::spawn(read_loop(read, pending.clone(), tx));
        let inner = Inner { writer: Mutex::new(write), pending, next_id: AtomicU64::new(1) };
        Ok((Mpv { inner: Arc::new(inner) }, rx))
    }

    pub async fn command(&self, args: Value) -> Reply {
        let id = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = oneshot::channel();
        self.inner.pending.lock().unwrap().insert(id, tx);

        let mut line =
            serde_json::to_vec(&json!({ "command": args, "request_id": id })).expect("JSON siempre serializable");
        line.push(b'\n');
        if let Err(e) = self.inner.writer.lock().await.write_all(&line).await {
            self.inner.pending.lock().unwrap().remove(&id);
            return Err(e.to_string());
        }

        match tokio::time::timeout(Duration::from_secs(5), rx).await {
            Ok(Ok(reply)) => reply,
            Ok(Err(_)) => Err("mpv cerró la conexión".into()),
            Err(_) => {
                self.inner.pending.lock().unwrap().remove(&id);
                Err("mpv no respondió a tiempo".into())
            }
        }
    }

    pub async fn get(&self, prop: &str) -> Reply {
        self.command(json!(["get_property", prop])).await
    }

    pub async fn observe(&self, id: u64, prop: &str) -> Reply {
        self.command(json!(["observe_property", id, prop])).await
    }

    /// Posición actual en microsegundos (unidad de MPRIS).
    pub async fn position_us(&self) -> i64 {
        self.get("time-pos").await.ok().and_then(|v| v.as_f64()).map(|s| (s * 1_000_000.0) as i64).unwrap_or(0)
    }
}

async fn read_loop(read: OwnedReadHalf, pending: Pending, tx: mpsc::UnboundedSender<Event>) {
    let mut lines = BufReader::new(read).lines();
    while let Ok(Some(line)) = lines.next_line().await {
        let Ok(msg) = serde_json::from_str::<Value>(&line) else { continue };

        if let Some(event) = msg.get("event").and_then(Value::as_str) {
            let ev = match event {
                "property-change" => Event::PropertyChange {
                    name: msg["name"].as_str().unwrap_or_default().to_owned(),
                    data: msg.get("data").cloned().unwrap_or(Value::Null),
                },
                "playback-restart" => Event::PlaybackRestart,
                "end-file" if msg["reason"] == "error" => {
                    let Some(entry_id) = msg["playlist_entry_id"].as_i64() else { continue };
                    Event::LoadFailed { entry_id }
                }
                "log-message" => Event::Log {
                    prefix: msg["prefix"].as_str().unwrap_or_default().to_owned(),
                    level: msg["level"].as_str().unwrap_or_default().to_owned(),
                    text: msg["text"].as_str().unwrap_or_default().trim_end().to_owned(),
                },
                _ => continue,
            };
            let _ = tx.send(ev);
        } else if let Some(id) = msg.get("request_id").and_then(Value::as_u64)
            && let Some(waiter) = pending.lock().unwrap().remove(&id)
        {
            let reply = if msg["error"] == "success" {
                Ok(msg.get("data").cloned().unwrap_or(Value::Null))
            } else {
                Err(msg["error"].as_str().unwrap_or("error desconocido").to_owned())
            };
            let _ = waiter.send(reply);
        }
    }
    let _ = tx.send(Event::Shutdown);
}

/// Scripts Lua que trae mpv integrados (interfaz en pantalla, consola, estadísticas…): sin
/// ventana no sirven y ocupan ~7 MB. El de yt-dlp (ytdl_hook) no se toca: hace falta.
const LEAN_OPTIONS: &[&str] = &[
    "osc",
    "load-stats-overlay",
    "load-console",
    "load-select",
    "load-auto-profiles",
    "load-commands",
    "load-positioning",
    "load-context-menu",
];

/// `--<opción>=no` para las de [`LEAN_OPTIONS`] que admite el mpv instalado. mpv se niega a
/// arrancar con una opción desconocida, así que si una versión futura renombra alguna,
/// simplemente se deja de pasar (un poco más de RAM, pero la música sigue sonando).
pub async fn lean_options() -> Vec<String> {
    let known = known_options().await;
    LEAN_OPTIONS.iter().filter(|o| known.contains(**o)).map(|o| format!("--{o}=no")).collect()
}

/// Las de [`LEAN_OPTIONS`] que el mpv instalado no reconoce (para `vestigium doctor`).
pub async fn unknown_lean_options() -> Vec<&'static str> {
    let known = known_options().await;
    LEAN_OPTIONS.iter().copied().filter(|o| !known.contains(*o)).collect()
}

async fn known_options() -> std::collections::HashSet<String> {
    let known = Command::new("mpv")
        .arg("--list-options")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .await
        .map(|out| String::from_utf8_lossy(&out.stdout).into_owned())
        .unwrap_or_default();
    known
        .lines()
        .filter_map(|l| Some(l.trim_start().strip_prefix("--")?.split_whitespace().next()?.to_owned()))
        .collect()
}
