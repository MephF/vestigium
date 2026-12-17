//! *Nuntius*: el mensajero. Le cuenta al escritorio qué suena (MPRIS) y le trae sus órdenes.
//!
//! Interfaces MPRIS 2 (https://specifications.freedesktop.org/mpris-spec/latest/)
//! publicadas en D-Bus para que KDE/GNOME muestren la canción y sus controles.

use crate::organum::{Event, Mpv};
use serde_json::{Value as Json, json};
use std::collections::HashMap;
use zbus::interface;
use zbus::object_server::{InterfaceRef, SignalEmitter};
use zbus::zvariant::{ObjectPath, OwnedValue, Value};

pub const PATH: &str = "/org/mpris/MediaPlayer2";

/// Propiedades de mpv que se observan para mantener el estado al día.
pub const OBSERVED: &[&str] = &[
    "pause",
    "idle-active",
    "media-title",
    "metadata",
    "duration",
    "path",
    "playlist-pos",
    "playlist-count",
    "volume",
    "loop-file",
    "loop-playlist",
];

// ---------------------------------------------------------------------------
// org.mpris.MediaPlayer2
// ---------------------------------------------------------------------------

pub struct Root {
    pub mpv: Mpv,
    pub identity: String,
    pub desktop_entry: String,
}

#[interface(name = "org.mpris.MediaPlayer2")]
impl Root {
    async fn raise(&self) {}

    async fn quit(&self) {
        let _ = self.mpv.command(json!(["quit"])).await;
    }

    #[zbus(property)]
    fn can_quit(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_raise(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn has_track_list(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn identity(&self) -> String {
        self.identity.clone()
    }

    /// Nombre del .desktop sin extensión: KDE lo usa para el icono del reproductor.
    #[zbus(property)]
    fn desktop_entry(&self) -> String {
        self.desktop_entry.clone()
    }

    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<String> {
        vec!["https".into()]
    }

    #[zbus(property)]
    fn supported_mime_types(&self) -> Vec<String> {
        Vec::new()
    }
}

// ---------------------------------------------------------------------------
// org.mpris.MediaPlayer2.Player
// ---------------------------------------------------------------------------

/// Canción precargada: su URL directa de googlevideo apunta a estos datos.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Resolved {
    pub id: String,
    /// Enlace de YouTube original (para volver a resolverla si caduca).
    pub original: String,
    pub artist: Option<String>,
    /// Momento (Unix) en que caduca la URL directa.
    pub expires: u64,
}

#[derive(Default)]
pub struct State {
    pub paused: bool,
    pub idle: bool,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub duration: Option<f64>,
    pub path: Option<String>,
    pub playlist_pos: i64,
    pub volume: f64,
    pub loop_file: bool,
    pub loop_playlist: bool,
    pub shuffle: bool,
    /// URL directa → datos de la canción precargada.
    pub resolved: HashMap<String, Resolved>,
}

impl State {
    fn track_id(&self) -> String {
        format!("/org/vestigium/track/{}", self.playlist_pos.max(0))
    }

    /// ID del video de YouTube a partir de `...watch?v=ID` o `youtu.be/ID`.
    fn resolved(&self) -> Option<&Resolved> {
        self.resolved.get(self.path.as_deref()?)
    }

    fn video_id(&self) -> Option<&str> {
        if let Some(r) = self.resolved() {
            return Some(&r.id);
        }
        let path = self.path.as_deref()?;
        let start = ["?v=", "&v=", "youtu.be/"].iter().find_map(|k| path.find(k).map(|i| i + k.len()))?;
        let rest = &path[start..];
        let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(rest.len());
        (end > 0).then(|| &rest[..end])
    }
}

pub struct Player {
    pub mpv: Mpv,
    pub state: State,
    /// Nombre de la lista; se muestra como álbum si la canción no trae uno.
    pub playlist_name: String,
}

impl Player {
    async fn run(&self, cmd: Json) {
        if let Err(e) = self.mpv.command(cmd.clone()).await {
            crate::annales::error(&format!("{cmd} falló: {e}"));
        }
    }
}

fn put<'a>(m: &mut HashMap<String, OwnedValue>, key: &str, value: impl Into<Value<'a>>) {
    if let Ok(v) = OwnedValue::try_from(value.into()) {
        m.insert(key.to_owned(), v);
    }
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl Player {
    async fn next(&self) {
        self.run(json!(["playlist-next"])).await;
    }

    async fn previous(&self) {
        self.run(json!(["playlist-prev"])).await;
    }

    async fn pause(&self) {
        self.run(json!(["set_property", "pause", true])).await;
    }

    async fn play(&self) {
        self.run(json!(["set_property", "pause", false])).await;
    }

    async fn play_pause(&self) {
        self.run(json!(["cycle", "pause"])).await;
    }

    async fn stop(&self) {
        self.run(json!(["set_property", "pause", true])).await;
        self.run(json!(["seek", 0, "absolute"])).await;
    }

    async fn seek(&self, offset: i64) {
        self.run(json!(["seek", offset as f64 / 1e6, "relative"])).await;
    }

    async fn set_position(&self, track_id: ObjectPath<'_>, position: i64) {
        if position >= 0 && track_id.as_str() == self.state.track_id() {
            self.run(json!(["seek", position as f64 / 1e6, "absolute"])).await;
        }
    }

    async fn open_uri(&self, uri: String) {
        self.run(json!(["loadfile", uri, "replace"])).await;
    }

    #[zbus(signal)]
    pub async fn seeked(emitter: &SignalEmitter<'_>, position: i64) -> zbus::Result<()>;

    #[zbus(property)]
    fn playback_status(&self) -> String {
        match (self.state.idle, self.state.paused) {
            (true, _) => "Stopped",
            (false, true) => "Paused",
            (false, false) => "Playing",
        }
        .into()
    }

    #[zbus(property)]
    fn loop_status(&self) -> String {
        if self.state.loop_file {
            "Track"
        } else if self.state.loop_playlist {
            "Playlist"
        } else {
            "None"
        }
        .into()
    }

    #[zbus(property)]
    async fn set_loop_status(&mut self, value: String) {
        let (file, playlist) = match value.as_str() {
            "Track" => ("inf", "inf"),
            "Playlist" => ("no", "inf"),
            _ => ("no", "no"),
        };
        self.run(json!(["set_property", "loop-file", file])).await;
        self.run(json!(["set_property", "loop-playlist", playlist])).await;
    }

    #[zbus(property)]
    fn rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn set_rate(&mut self, _value: f64) {}

    #[zbus(property)]
    fn minimum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn maximum_rate(&self) -> f64 {
        1.0
    }

    #[zbus(property)]
    fn shuffle(&self) -> bool {
        self.state.shuffle
    }

    #[zbus(property)]
    async fn set_shuffle(&mut self, value: bool) {
        // El motor reordena la cola y recuerda la preferencia (como desde la ventana).
        self.run(json!(["set_property", crate::ordo::SHUFFLE_PROP, value])).await;
        self.state.shuffle = value;
    }

    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let s = &self.state;
        let mut m = HashMap::new();
        if let Ok(id) = ObjectPath::try_from(s.track_id()) {
            put(&mut m, "mpris:trackid", id);
        }
        if let Some(title) = &s.title {
            put(&mut m, "xesam:title", title.clone());
        }
        if let Some(artist) = s.artist.as_ref().or(s.resolved().and_then(|r| r.artist.as_ref())) {
            put(&mut m, "xesam:artist", vec![artist.clone()]);
        }
        let album = s.album.clone().unwrap_or_else(|| self.playlist_name.clone());
        if !album.is_empty() {
            put(&mut m, "xesam:album", album);
        }
        if let Some(d) = s.duration {
            put(&mut m, "mpris:length", (d * 1_000_000.0) as i64);
        }
        if let Some(path) = &s.path {
            let url = s.resolved().map_or(path, |r| &r.original);
            put(&mut m, "xesam:url", url.clone());
        }
        if let Some(id) = s.video_id() {
            // mqdefault: 320x180, 16:9 sin franjas negras. KDE la descarga por su cuenta.
            put(&mut m, "mpris:artUrl", format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg"));
        }
        m
    }

    #[zbus(property)]
    fn volume(&self) -> f64 {
        self.state.volume
    }

    #[zbus(property)]
    async fn set_volume(&mut self, value: f64) {
        let v = (value.clamp(0.0, 1.0) * 100.0).round();
        self.run(json!(["set_property", "volume", v])).await;
    }

    /// No emite cambios (lo exige la especificación); se consulta a mpv al momento.
    #[zbus(property(emits_changed_signal = "false"))]
    async fn position(&self) -> i64 {
        self.mpv.position_us().await
    }

    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_play(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_pause(&self) -> bool {
        true
    }

    #[zbus(property)]
    fn can_seek(&self) -> bool {
        true
    }

    #[zbus(property(emits_changed_signal = "const"))]
    fn can_control(&self) -> bool {
        true
    }
}

// ---------------------------------------------------------------------------
// Traducción de eventos de mpv a señales MPRIS
// ---------------------------------------------------------------------------

fn is_looping(v: &Json) -> bool {
    match v {
        Json::Bool(b) => *b,
        Json::String(s) => s != "no",
        Json::Number(n) => n.as_f64().is_some_and(|n| n > 0.0),
        _ => false,
    }
}

/// Busca una clave en los metadatos de mpv sin distinguir mayúsculas.
fn meta_get(meta: &Json, key: &str) -> Option<String> {
    meta.as_object()?.iter().find(|(k, _)| k.eq_ignore_ascii_case(key)).and_then(|(_, v)| v.as_str()).map(str::to_owned)
}

/// Publica en mpv qué video es cada URL precargada ([`crate::ordo::IDS_PROP`]): la ventana lo
/// usa para mostrar la cola y la portada.
pub async fn publish_ids(mpv: &Mpv, iface: &InterfaceRef<Player>) {
    let ids: serde_json::Map<String, Json> =
        iface.get().await.state.resolved.iter().map(|(url, r)| (url.clone(), Json::from(r.id.clone()))).collect();
    let _ = mpv.command(json!(["set_property", crate::ordo::IDS_PROP, ids])).await;
}

pub async fn handle_event(iface: &InterfaceRef<Player>, mpv: &Mpv, ev: Event) -> zbus::Result<()> {
    let em = iface.signal_emitter();
    let (name, data) = match ev {
        Event::PlaybackRestart => return Player::seeked(em, mpv.position_us().await).await,
        Event::Shutdown | Event::Log { .. } | Event::LoadFailed { .. } => return Ok(()),
        Event::PropertyChange { name, data } => (name, data),
    };

    let mut p = iface.get_mut().await;
    let s = &mut p.state;
    match name.as_str() {
        "pause" => {
            s.paused = data.as_bool().unwrap_or(false);
            p.playback_status_changed(em).await
        }
        "idle-active" => {
            s.idle = data.as_bool().unwrap_or(false);
            p.playback_status_changed(em).await
        }
        "volume" => {
            s.volume = data.as_f64().unwrap_or(100.0) / 100.0;
            p.volume_changed(em).await
        }
        "loop-file" => {
            s.loop_file = is_looping(&data);
            p.loop_status_changed(em).await
        }
        "loop-playlist" => {
            s.loop_playlist = is_looping(&data);
            p.loop_status_changed(em).await
        }
        "media-title" | "metadata" | "duration" | "path" | "playlist-pos" => {
            match name.as_str() {
                "media-title" => s.title = data.as_str().map(str::to_owned),
                "duration" => s.duration = data.as_f64(),
                "path" => s.path = data.as_str().map(str::to_owned),
                "playlist-pos" => s.playlist_pos = data.as_i64().unwrap_or(0),
                _ => {
                    s.artist = meta_get(&data, "artist")
                        .or_else(|| meta_get(&data, "uploader").map(|u| u.trim_end_matches(" - Topic").to_owned()));
                    s.album = meta_get(&data, "album");
                }
            }
            p.metadata_changed(em).await
        }
        _ => Ok(()),
    }
}
