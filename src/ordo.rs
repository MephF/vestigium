//! *Ordo*: el orden. El de las canciones en la cola.
//!
//! La cola vista desde fuera del motor (la ventana y `vestigium queue`), y las propiedades de mpv
//! con las que se comunican con él.
//!
//! El motor cambia las entradas precargadas por su URL directa de googlevideo, que no dice qué
//! video es: publica esa relación en [`IDS_PROP`]. Para pedirle cosas (saltar, temporizador) se
//! escribe en propiedades `user-data` que el motor observa.

use crate::organum::Mpv;
use crate::tabularium::Playlist;
use serde_json::{Value, json};

/// URL directa → ID de video, de las canciones precargadas. La escribe el motor.
pub const IDS_PROP: &str = "user-data/vestigium/ids";
/// `"<índice>:<marca>"`: el motor salta a esa entrada (resolviéndola antes si hace falta).
/// La marca hace que pedir dos veces el mismo salto sea un cambio de valor.
pub const JUMP_PROP: &str = "user-data/vestigium/jump";
/// Momento (Unix, s) en que el motor detiene la música; 0 o ausente: sin temporizador.
pub const SLEEP_PROP: &str = "user-data/vestigium/sleep-at";
/// `true` mientras el motor espera a que vuelva internet (la cola queda detenida, no vacía).
pub const OFFLINE_PROP: &str = "user-data/vestigium/offline";

/// ¿Está el motor esperando a que vuelva internet?
pub async fn offline(mpv: &Mpv) -> bool {
    mpv.get(OFFLINE_PROP).await.ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub video_id: Option<String>,
    pub title: String,
    /// Vacío si no se sabe.
    pub artist: String,
    /// En segundos; 0 si no se sabe.
    pub duration: u32,
    pub current: bool,
}

/// ID de video de una entrada de la cola.
pub fn video_id_of(filename: &str, ids: &Value) -> Option<String> {
    ids.get(filename).and_then(Value::as_str).map(str::to_owned).or_else(|| crate::tabularium::video_id(filename))
}

/// Arma la cola a partir de la propiedad `playlist` de mpv. `saved`: la lista guardada, de
/// donde salen títulos, artistas y duraciones; `current_title`: el que muestra mpv para la que
/// suena.
pub fn build(playlist: &Value, ids: &Value, saved: &Playlist, current_title: Option<&str>) -> Vec<Entry> {
    let items = playlist.as_array().map(Vec::as_slice).unwrap_or_default();
    items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            let filename = it["filename"].as_str().unwrap_or_default();
            let current = it["current"].as_bool() == Some(true);
            let video_id = video_id_of(filename, ids);
            let title = video_id
                .as_ref()
                .and_then(|id| saved.titles.get(id).cloned())
                .or_else(|| current.then(|| current_title.map(str::to_owned)).flatten())
                .or_else(|| it["title"].as_str().map(str::to_owned))
                .filter(|t| !t.is_empty() && !t.starts_with("http"))
                .unwrap_or_else(|| format!("Canción {}", i + 1));
            let song = video_id.as_ref().and_then(|id| saved.songs.get(id)).cloned().unwrap_or_default();
            Entry { video_id, title, artist: song.artist, duration: song.duration, current }
        })
        .collect()
}

/// Lee la cola del mpv en marcha.
pub async fn read(mpv: &Mpv, saved: &Playlist) -> Result<Vec<Entry>, String> {
    let playlist = mpv.get("playlist").await?;
    let ids = mpv.get(IDS_PROP).await.unwrap_or(Value::Null);
    let title = mpv.get("media-title").await.ok();
    Ok(build(&playlist, &ids, saved, title.as_ref().and_then(Value::as_str)))
}

/// ID de video de la canción que suena.
pub async fn current_video_id(mpv: &Mpv) -> Option<String> {
    let path = mpv.get("path").await.ok()?;
    let ids = mpv.get(IDS_PROP).await.unwrap_or(Value::Null);
    video_id_of(path.as_str()?, &ids)
}

/// Pide al motor que salte a la entrada `index` (desde 0).
pub async fn request_jump(mpv: &Mpv, index: usize) -> Result<(), String> {
    let mark = crate::praecursor::now_ms();
    mpv.command(json!(["set_property", JUMP_PROP, format!("{index}:{mark}")])).await.map(drop)
}

/// Lee el índice de una petición de salto (`"<índice>:<marca>"`).
pub fn parse_jump(value: &Value) -> Option<i64> {
    value.as_str()?.split(':').next()?.parse().ok()
}

/// Programa (o quita, con `None`) el temporizador del motor.
pub async fn set_sleep(mpv: &Mpv, minutes: Option<u64>) -> Result<u64, String> {
    let at = minutes.map_or(0, |m| crate::praecursor::now() + m * 60);
    mpv.command(json!(["set_property", SLEEP_PROP, at])).await.map(|_| at)
}

/// Segundos que faltan para que el temporizador detenga la música.
pub async fn sleep_remaining(mpv: &Mpv) -> Option<u64> {
    let at = mpv.get(SLEEP_PROP).await.ok()?.as_u64().filter(|&at| at > 0)?;
    Some(at.saturating_sub(crate::praecursor::now()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabularium::Song;
    use std::collections::HashMap;

    #[test]
    fn arma_la_cola_con_titulos_e_ids() {
        let playlist = json!([
            {"filename": "https://music.youtube.com/watch?v=aaa"},
            {"filename": "https://rr1.googlevideo.com/videoplayback?x=1", "current": true, "playing": true},
            {"filename": "https://music.youtube.com/watch?v=ccc"},
            {"filename": "https://music.youtube.com/watch?v=ddd", "title": "De mpv"},
        ]);
        let ids = json!({"https://rr1.googlevideo.com/videoplayback?x=1": "bbb"});
        let saved = Playlist {
            titles: HashMap::from([("aaa".into(), "Primera".into()), ("bbb".into(), "Segunda".into())]),
            songs: HashMap::from([("bbb".into(), Song { artist: "Ella".into(), duration: 200 })]),
            ..Playlist::default()
        };
        let q = build(&playlist, &ids, &saved, Some("Título de mpv"));
        assert_eq!(q[0], Entry { video_id: Some("aaa".into()), title: "Primera".into(), ..Entry::default() });
        assert_eq!(
            q[1],
            Entry {
                video_id: Some("bbb".into()),
                title: "Segunda".into(),
                artist: "Ella".into(),
                duration: 200,
                current: true
            }
        );
        assert_eq!(q[2].title, "Canción 3");
        assert_eq!(q[3].title, "De mpv");
    }

    #[test]
    fn titulo_de_mpv_para_la_actual_si_no_esta_guardado() {
        let playlist = json!([{"filename": "https://music.youtube.com/watch?v=zzz", "current": true}]);
        let q = build(&playlist, &Value::Null, &Playlist::default(), Some("Suena ahora"));
        assert_eq!(q[0].title, "Suena ahora");
        let q = build(&playlist, &Value::Null, &Playlist::default(), Some("https://music.youtube.com/watch?v=zzz"));
        assert_eq!(q[0].title, "Canción 1");
    }

    #[test]
    fn peticion_de_salto() {
        assert_eq!(parse_jump(&json!("12:1797391305123")), Some(12));
        assert_eq!(parse_jump(&json!("x")), None);
        assert_eq!(parse_jump(&Value::Null), None);
    }
}
