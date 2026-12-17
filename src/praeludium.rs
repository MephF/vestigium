//! *Praeludium*: el preludio. La canción que espera lista para que ▶ suene al instante.
//!
//! Canción de arranque «precalentada».
//!
//! Para que la primera canción suene al instante, se deja resuelta de antemano la primera de
//! cada lista (o una al azar, en aleatorio) (`~/.cache/vestigium/warm/<lista>.json`). Al pulsar ▶ el motor empieza
//! por ella y la consume; después prepara otra para la próxima vez. Las URL caducan a las
//! ~6 h, así que también se renueva al abrir la ventana.

use crate::praecursor::{self, Stream};
use crate::tabularium;
use std::path::PathBuf;

/// Una canción de arranque con menos validez que esto se considera caducada.
const MIN_VALIDITY_SECS: u64 = 30 * 60;

fn path(list_id: &str) -> PathBuf {
    tabularium::cache_dir().join("warm").join(format!("{list_id}.json"))
}

/// La canción de arranque de la lista, si existe y sigue vigente.
pub fn load(list_id: &str) -> Option<Stream> {
    let text = std::fs::read_to_string(path(list_id)).ok()?;
    let stream: Stream = serde_json::from_str(&text).ok()?;
    (stream.info.expires > praecursor::now() + MIN_VALIDITY_SECS).then_some(stream)
}

/// Saca la canción de arranque (para no repetirla la próxima vez).
pub fn take(list_id: &str) -> Option<Stream> {
    let stream = load(list_id);
    let _ = std::fs::remove_file(path(list_id));
    stream
}

fn save(list_id: &str, stream: &Stream) -> Result<(), String> {
    let file = path(list_id);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string(stream).map_err(|e| e.to_string())?;
    let tmp = file.with_extension("tmp");
    std::fs::write(&tmp, json).and_then(|_| std::fs::rename(&tmp, &file)).map_err(|e| e.to_string())
}

/// Generador pseudoaleatorio mínimo (xorshift64), suficiente para barajar canciones.
struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0);
        Rng((nanos ^ ((std::process::id() as u64) << 32)) | 1)
    }

    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// Un generador de números al azar en `0..n` (0 si n es 0), para muchos seguidos.
pub fn randomizer() -> impl FnMut(usize) -> usize {
    let mut rng = Rng::new();
    move |n| if n == 0 { 0 } else { rng.below(n) }
}

/// Número al azar en `0..n` (0 si n es 0).
pub fn random_below(n: usize) -> usize {
    if n == 0 { 0 } else { Rng::new().below(n) }
}

/// Baraja con Fisher-Yates.
pub fn shuffle<T>(items: &mut [T]) {
    let mut rng = Rng::new();
    for i in (1..items.len()).rev() {
        items.swap(i, rng.below(i + 1));
    }
}

/// Deja lista una canción de arranque para la lista, si no la tiene ya: en aleatorio, una al azar
/// (sin repetir `exclude`, la que suena); en orden, la primera de la lista.
/// `refresh` vuelve a leer las canciones de YouTube.
pub async fn prepare(list_id: &str, refresh: bool, exclude: Option<&str>) -> Result<(), String> {
    let id = list_id.to_owned();
    let playlist = if refresh {
        tokio::task::spawn_blocking(move || tabularium::refresh(&id)).await.map_err(|e| e.to_string())??
    } else {
        let saved = tabularium::load().into_iter().find(|p| p.id == id).ok_or("La lista ya no existe.")?;
        if saved.entries.is_empty() {
            tokio::task::spawn_blocking(move || tabularium::refresh(&id)).await.map_err(|e| e.to_string())??
        } else {
            saved
        }
    };
    if load(list_id).is_some() {
        return Ok(());
    }

    let random = crate::arbitrium::load().shuffle;
    let mut candidates: Vec<&String> =
        playlist.entries.iter().filter(|e| !random || Some(e.as_str()) != exclude).collect();
    if random {
        shuffle(&mut candidates);
    }
    // Algunos videos pueden no estar disponibles: se prueban hasta tres.
    let mut last_error = String::from("La lista no tiene canciones.");
    for video in candidates.into_iter().take(3) {
        match praecursor::resolve(&tabularium::watch_url(video)).await {
            Ok(stream) => return save(list_id, &stream),
            Err(e) => last_error = e.message,
        }
    }
    Err(last_error)
}

/// Deja lista una canción concreta como la de arranque de la lista (la ventana lo pide al pasar
/// el ratón por un disco de una lista que no suena: si se elige, empieza al momento).
pub async fn prepare_song(list_id: &str, video_id: &str) -> Result<(), String> {
    if load(list_id).is_some_and(|s| s.info.id == video_id) {
        return Ok(());
    }
    let stream = praecursor::resolve_now(&tabularium::watch_url(video_id)).await.map_err(|e| e.message)?;
    save(list_id, &stream)
}

#[cfg(test)]
mod tests {
    use super::shuffle;

    #[test]
    fn barajar_conserva_los_elementos() {
        let mut v: Vec<u32> = (0..40).collect();
        shuffle(&mut v);
        let mut sorted = v.clone();
        sorted.sort();
        assert_eq!(sorted, (0..40).collect::<Vec<_>>());
    }
}
