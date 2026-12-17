//! *Praecursor*: el que se adelanta. Prepara las canciones siguientes antes de que hagan falta.
//!
//! Precarga de la siguiente canción.
//!
//! Sin esto, mpv llama a yt-dlp al empezar cada canción (~4 s de silencio). Aquí se resuelve
//! la URL de audio de la *siguiente* mientras suena la actual y se cambia en la cola de mpv
//! por la URL directa de googlevideo, que mpv abre en ~0,4 s.

use crate::nuntius::{Player, Resolved};
use crate::organum::Mpv;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::process::Command;
use zbus::object_server::InterfaceRef;

/// Si a la URL precargada le queda menos que esto, se vuelve a resolver (caducan a las ~6 h).
const MIN_VALIDITY_SECS: u64 = 45 * 60;

/// Tras recuperar una canción que mpv no pudo abrir, no se reintenta otra vez antes de esto.
const RECOVER_COOLDOWN_SECS: u64 = 10 * 60;

#[derive(Clone, Default)]
pub struct Prefetcher {
    in_flight: Arc<Mutex<HashSet<String>>>,
    /// Canciones recuperadas hace poco (URL original → cuándo): evita reintentar sin fin una
    /// que no hay forma de abrir.
    recovered: Arc<Mutex<HashMap<String, u64>>>,
    /// Solo una precarga a la vez puede modificar la cola de mpv.
    queue_lock: Arc<tokio::sync::Mutex<()>>,
}

pub fn now() -> u64 {
    now_ms() / 1000
}

pub fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn is_youtube(url: &str) -> bool {
    url.contains("youtube.com/watch?") || url.contains("youtu.be/")
}

/// Valor de opción de mpv a prueba de comas y comillas: `%longitud%texto`.
fn quote(value: &str) -> String {
    format!("%{}%{value}", value.len())
}

/// Clientes de YouTube con los que se pide el audio, en orden.
///
/// YouTube no entrega el audio hasta que habría terminado el anuncio previo al video
/// (antes de eso, googlevideo responde 403). Al cliente por defecto de yt-dlp (`tv_samsung`) le
/// pone un anuncio de ~6 s; a `visionos` ninguno, así que su URL sirve al instante y además se
/// extrae en la mitad de tiempo (~2 s). Si `visionos` deja de funcionar se usa el de por
/// defecto, respetando la espera que informa yt-dlp en `available_at`.
pub const CLIENTS: &[Option<&str>] = &[Some("visionos"), None];

/// Intentos de [`resolve`]: `visionos` dos veces (ver [`serves_whole`]) y luego el de por defecto.
const ATTEMPTS: &[Option<&str>] = &[Some("visionos"), Some("visionos"), None];

/// Byte que se pide para comprobar una URL de tamaño desconocido (ver [`serves_whole`]).
const PROBE_AT: u64 = 2 * 1024 * 1024;

/// Canción resuelta: URL directa de audio y sus datos.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct Stream {
    pub direct_url: String,
    pub user_agent: Option<String>,
    pub title: String,
    pub info: Resolved,
    /// Tamaño de trozo que pide YouTube para las peticiones HTTP (lo informa yt-dlp).
    #[serde(default)]
    pub chunk_size: Option<u64>,
    /// Desde cuándo YouTube acepta la URL (ms Unix): fin del anuncio previo, si lo hay.
    #[serde(default)]
    pub ready_at_ms: u64,
}

impl Stream {
    /// Opciones por archivo para `loadfile`: título, User-Agent y tamaño de trozo, igual que
    /// los pone el ytdl_hook oficial de mpv.
    pub fn file_options(&self) -> String {
        let mut options = format!("force-media-title={}", quote(&self.title));
        if let Some(ua) = &self.user_agent {
            options.push_str(&format!(",user-agent={}", quote(ua)));
        }
        if let Some(size) = self.chunk_size {
            options.push_str(&format!(",curl-max-request-size={size}"));
        }
        options
    }

    /// Espera a que YouTube acepte la URL (solo hace falta si hubo anuncio previo).
    pub async fn wait_ready(&self) {
        let now = now_ms();
        if self.ready_at_ms > now {
            tokio::time::sleep(std::time::Duration::from_millis(self.ready_at_ms - now)).await;
        }
    }
}

#[derive(Debug)]
pub struct ResolveError {
    /// El video ya no existe, es privado o está bloqueado: no tiene sentido reintentarlo.
    pub unavailable: bool,
    pub message: String,
}

impl From<ResolveError> for String {
    fn from(e: ResolveError) -> String {
        e.message
    }
}

/// Por qué YouTube no dará nunca esta canción (sin cuenta): `None` si el error es pasajero o
/// del cliente. Ojo: «Requested format is not available» NO cuenta: se reintenta con otro
/// cliente; ni «confirm you're not a bot», que pasa al rato.
fn unavailable_reason(stderr: &str) -> Option<&'static str> {
    let stderr = stderr.to_lowercase();
    let reasons = [
        ("music premium", "solo con YouTube Music Premium"),
        ("members-only", "solo para miembros del canal"),
        ("confirm your age", "YouTube pide confirmar la edad"),
        ("private video", "es un video privado"),
        ("not available in your country", "no está disponible en tu país"),
        ("has been removed", "ya no está en YouTube"),
        ("video is unavailable", "ya no está en YouTube"),
        ("video unavailable", "ya no está en YouTube"),
        ("video is not available", "ya no está en YouTube"),
    ];
    reasons.iter().find(|(key, _)| stderr.contains(key)).map(|(_, reason)| *reason)
}

/// Canciones que YouTube no da (Premium, edad, borradas): se recuerdan para no volver a
/// pedirlas (cada intento son ~3 s y tres yt-dlp) y para que la sala las muestre apagadas.
fn unavailable_file() -> std::path::PathBuf {
    crate::tabularium::cache_dir().join("no-disponibles.json")
}

/// ID de video → por qué no se puede escuchar.
pub fn unavailable_songs() -> HashMap<String, String> {
    std::fs::read(unavailable_file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn remember_unavailable(id: &str, reason: &str) {
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock().unwrap();
    let mut songs = unavailable_songs();
    if songs.insert(id.to_owned(), reason.to_owned()).as_deref() == Some(reason) {
        return;
    }
    let path = unavailable_file();
    let tmp = path.with_extension("part");
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    if serde_json::to_vec(&songs).is_ok_and(|bytes| std::fs::write(&tmp, bytes).is_ok()) {
        let _ = std::fs::rename(&tmp, &path);
    }
}

/// Si ya se sabe que YouTube no da esta canción, el error, sin preguntar otra vez.
fn known_unavailable(url: &str) -> Result<(), ResolveError> {
    let id = crate::tabularium::video_id(url);
    match id.and_then(|id| unavailable_songs().remove(&id)) {
        Some(reason) => Err(ResolveError { unavailable: true, message: format!("no se puede escuchar: {reason}") }),
        None => Ok(()),
    }
}

/// Pregunta a yt-dlp la URL directa de audio de un video (~2 s) y comprueba que YouTube la
/// sirva entera; si no, pide otra.
pub async fn resolve(url: &str) -> Result<Stream, ResolveError> {
    known_unavailable(url)?;
    let mut last = None;
    for (i, client) in ATTEMPTS.iter().enumerate() {
        let last_attempt = i + 1 == ATTEMPTS.len();
        match resolve_with(url, *client).await {
            // El último intento no se comprueba: no queda otro mejor.
            Ok(stream) if last_attempt => return Ok(stream),
            Ok(stream) => match serves_whole(&stream).await {
                Some(false) => {
                    let name = client.unwrap_or("por defecto");
                    eprintln!(
                        "vestigium: {}: YouTube solo sirve el principio de la URL de {name}; se pide otra",
                        stream.info.id
                    );
                    last = Some(ResolveError {
                        unavailable: false,
                        message: format!("YouTube solo sirve el principio del audio ({name})"),
                    });
                }
                _ => return Ok(stream),
            },
            Err(e) if e.unavailable => return Err(e),
            Err(e) => last = Some(e),
        }
    }
    Err(last.expect("ATTEMPTS no está vacío"))
}

/// Como [`resolve`], para una canción que alguien está esperando (la eligió, o tiene el ratón
/// encima): pide dos URL de visionos a la vez y se queda con la primera que YouTube sirve
/// entera. Más o menos una de cada tres no la sirve; pidiéndolas en fila eso son ~2,5 s más.
/// Si las dos fallan, la del cliente por defecto, sin comprobar (no queda otra mejor).
pub async fn resolve_now(url: &str) -> Result<Stream, ResolveError> {
    async fn checked(url: String) -> Result<Stream, ResolveError> {
        let stream = resolve_with(&url, Some("visionos")).await?;
        match serves_whole(&stream).await {
            Some(false) => Err(ResolveError {
                unavailable: false,
                message: "YouTube solo sirve el principio del audio (visionos)".into(),
            }),
            _ => Ok(stream),
        }
    }
    known_unavailable(url)?;
    let mut racing = tokio::task::JoinSet::new();
    for _ in 0..2 {
        racing.spawn(checked(url.to_owned()));
    }
    while let Some(result) = racing.join_next().await {
        match result {
            Ok(Ok(stream)) => {
                racing.abort_all(); // la otra sobra (su yt-dlp se cierra al soltarla)
                return Ok(stream);
            }
            Ok(Err(e)) if e.unavailable => return Err(e),
            _ => {}
        }
    }
    resolve_with(url, None).await
}

/// Rango que se pide para comprobar una URL de `clen` bytes: el último KB (solo responde si
/// YouTube sirve la canción entera). Sin tamaño conocido, 1 KB pasado el primer ~1 MB.
fn probe_range(clen: Option<u64>) -> (u64, u64) {
    match clen {
        Some(len) => (len.saturating_sub(1024), len.saturating_sub(1)),
        None => (PROBE_AT, PROBE_AT + 1023),
    }
}

/// ¿YouTube sirve la URL entera? A veces (~1 de cada 5 con `visionos`) da una URL que solo
/// sirve el principio (casi siempre ~1 MB): mpv pide trozos grandes, recibe 403 y salta la
/// canción; con trozos pequeños sonaría ~50 s y se cortaría. Se pide el último KB (~0,2 s).
/// `None`: no se pudo comprobar (sin conexión, sin curl); se da por buena.
pub async fn serves_whole(stream: &Stream) -> Option<bool> {
    let clen = stream.direct_url.split(['?', '&']).find_map(|kv| kv.strip_prefix("clen=")).and_then(|v| v.parse().ok());
    let (from, to) = probe_range(clen);
    let mut cmd = Command::new("curl");
    cmd.args(["-s", "-o", "/dev/null", "-w", "%{http_code}", "-m", "10", "-r", &format!("{from}-{to}")]);
    if let Some(ua) = &stream.user_agent {
        cmd.args(["-A", ua]);
    }
    let out = cmd.arg(&stream.direct_url).stdin(Stdio::null()).output().await.ok()?;
    match String::from_utf8_lossy(&out.stdout).trim() {
        "200" | "206" | "416" => Some(true),
        "403" => Some(false),
        _ => None,
    }
}

/// Como [`resolve`], pero solo con un cliente (`None`: el de por defecto de yt-dlp).
pub async fn resolve_with(url: &str, client: Option<&str>) -> Result<Stream, ResolveError> {
    let other = |message: String| ResolveError { unavailable: false, message };
    let mut cmd = Command::new("yt-dlp");
    // Si ya no hace falta (la otra de la carrera ganó), se cierra con la tarea.
    cmd.kill_on_drop(true);
    cmd.args(["-J", "--no-playlist", "--no-warnings", "-f", "bestaudio"]);
    if let Some(client) = client {
        cmd.args(["--extractor-args", &format!("youtube:player_client={client}")]);
    }
    let out = cmd
        .arg(url)
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|e| other(format!("no se pudo ejecutar yt-dlp: {e}")))?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let line = stderr.lines().rfind(|l| l.contains("ERROR")).unwrap_or("error desconocido");
        let reason = unavailable_reason(&stderr);
        if let (Some(reason), Some(id)) = (reason, crate::tabularium::video_id(url)) {
            remember_unavailable(&id, reason);
        }
        return Err(ResolveError {
            unavailable: reason.is_some(),
            message: format!("yt-dlp ({}): {line}", client.unwrap_or("por defecto")),
        });
    }
    let v: Value = serde_json::from_slice(&out.stdout).map_err(|e| other(e.to_string()))?;
    // La ficha de la canción (artistas, álbum, fecha) viene en la misma respuesta: se guarda
    // para la sala de la ventana.
    crate::titulus::save(&v);
    let direct_url = v["url"].as_str().ok_or_else(|| other("yt-dlp no devolvió una URL de audio".into()))?.to_owned();
    let expires = direct_url
        .split(['?', '&'])
        .find_map(|kv| kv.strip_prefix("expire="))
        .and_then(|e| e.parse().ok())
        .unwrap_or(now() + 3600);
    let artist = ["artist", "uploader", "channel"]
        .iter()
        .find_map(|k| v[k].as_str())
        .map(|a| a.trim_end_matches(" - Topic").to_owned());
    Ok(Stream {
        chunk_size: v["downloader_options"]["http_chunk_size"].as_u64(),
        // Sin `available_at` (yt-dlp antiguo) se deja un margen prudente.
        ready_at_ms: v["available_at"].as_u64().map(|s| s * 1000).unwrap_or(now_ms() + 3000),
        user_agent: v["http_headers"]["User-Agent"].as_str().map(str::to_owned),
        title: v["title"].as_str().unwrap_or_default().to_owned(),
        info: Resolved {
            id: v["id"].as_str().unwrap_or_default().to_owned(),
            original: url.to_owned(),
            artist,
            expires,
        },
        direct_url,
    })
}

/// Posición de una entrada en la cola de mpv y si es la que suena.
fn find_entry(playlist: &Value, filename: &str) -> Option<(usize, bool)> {
    let index = playlist.as_array()?.iter().position(|it| it["filename"].as_str() == Some(filename))?;
    Some((index, playlist[index]["current"].as_bool() == Some(true)))
}

impl Prefetcher {
    /// Cambia la entrada `entry` de la cola por la URL directa de `original`. Devuelve la URL
    /// directa si la puso (no toca la que está sonando).
    async fn swap(
        &self,
        mpv: &Mpv,
        iface: &InterfaceRef<Player>,
        entry: &str,
        original: &str,
        urgent: bool,
    ) -> Result<Option<String>, String> {
        let resolved = if urgent { resolve_now(original).await } else { resolve(original).await };
        let stream = match resolved {
            Ok(stream) => stream,
            Err(e) if e.unavailable => {
                // Borrado o privado: se quita de la cola para que no haya silencio al llegar a él.
                let _guard = self.queue_lock.lock().await;
                if let Some((index, false)) = find_entry(&mpv.get("playlist").await?, entry) {
                    mpv.command(json!(["playlist-remove", index])).await?;
                }
                return Err(format!("quitada de la cola ({})", e.message));
            }
            Err(e) => return Err(e.into()),
        };
        // Hasta que la URL sea válida, la entrada original sigue en la cola: si el usuario salta
        // a ella en ese momento, mpv la resuelve por su cuenta (lento, pero no falla).
        stream.wait_ready().await;

        let _guard = self.queue_lock.lock().await;
        // La cola pudo cambiar mientras yt-dlp trabajaba (siguiente, aleatorio, otra precarga):
        // se busca dónde está la entrada ahora.
        let Some((index, playing)) = find_entry(&mpv.get("playlist").await?, entry) else {
            return Ok(None);
        };
        if playing {
            return Ok(None); // ya está sonando: no se toca
        }

        let options = stream.file_options();
        let direct = stream.direct_url.clone();
        iface.get_mut().await.state.resolved.insert(stream.direct_url.clone(), stream.info);
        mpv.command(json!(["loadfile", stream.direct_url, "insert-at", index, options])).await?;
        // La entrada original quedó justo debajo.
        if mpv.get(&format!("playlist/{}/filename", index + 1)).await?.as_str() == Some(entry) {
            mpv.command(json!(["playlist-remove", index + 1])).await?;
            // Si era una URL precargada que caducó, sus datos ya no hacen falta: sin esto el mapa
            // crecería un poco en cada vuelta a la lista, sin límite.
            iface.get_mut().await.state.resolved.remove(entry);
        }
        crate::nuntius::publish_ids(mpv, iface).await;
        Ok(Some(direct))
    }

    /// Salta a la entrada `index` de la cola. Si no está precargada, la resuelve antes (~2 s)
    /// en vez de dejar que mpv llame a yt-dlp (más lento y con la espera del anuncio).
    pub async fn jump(&self, mpv: &Mpv, iface: &InterfaceRef<Player>, index: i64) -> Result<(), String> {
        let target = self.prepare(mpv, iface, index).await?;
        // La cola pudo moverse mientras se resolvía: se busca la entrada otra vez. Si ya no está,
        // YouTube no la da y se quitó: no se pone la que quedó en su sitio, que no es la elegida.
        match find_entry(&mpv.get("playlist").await?, &target) {
            Some((index, _)) => mpv.command(json!(["playlist-play-index", index])).await.map(drop),
            None => Err(format!("la canción {} no se puede escuchar", index + 1)),
        }
    }

    /// Deja resuelta la entrada `index` sin ponerla (la ventana lo pide al pasar el ratón por un
    /// disco: si luego se elige, suena al momento). Devuelve cómo se llama ahora en la cola.
    /// Si ya se está resolviendo (por la precarga o por otra petición), espera a que termine en
    /// vez de dejar que mpv la abra por su cuenta, que es mucho más lento.
    pub async fn prepare(&self, mpv: &Mpv, iface: &InterfaceRef<Player>, index: i64) -> Result<String, String> {
        let count = mpv.get("playlist-count").await?.as_i64().unwrap_or(0);
        if !(0..count).contains(&index) {
            return Err(format!("no hay canción {} en la cola ({count})", index + 1));
        }
        let entry = mpv.get(&format!("playlist/{index}/filename")).await?.as_str().unwrap_or_default().to_owned();
        let original = match iface.get().await.state.resolved.get(&entry) {
            Some(r) if r.expires > now() + MIN_VALIDITY_SECS => None,
            Some(r) => Some(r.original.clone()),
            None if is_youtube(&entry) => Some(entry.clone()),
            None => None,
        };
        let Some(original) = original else { return Ok(entry) };
        if self.in_flight.lock().unwrap().insert(original.clone()) {
            let swapped = self.swap(mpv, iface, &entry, &original, true).await;
            self.in_flight.lock().unwrap().remove(&original);
            return match swapped {
                Ok(Some(direct)) => Ok(direct),
                Ok(None) => Ok(entry),
                Err(e) => {
                    crate::annales::error(&format!("preparar la canción {}: {e}", index + 1));
                    Ok(entry)
                }
            };
        }
        // Otra tarea la está resolviendo: como mucho lo que tarda yt-dlp con sus reintentos.
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(12);
        while self.in_flight.lock().unwrap().contains(&original) && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        let ids = iface.get().await.state.resolved.clone();
        let playlist = mpv.get("playlist").await?;
        // Ya resuelta: la entrada nueva es la URL directa cuyo original es el de esta.
        let direct = playlist.as_array().into_iter().flatten().filter_map(|it| it["filename"].as_str()).find(|name| {
            ids.get(*name).is_some_and(|r| r.original == original && r.expires > now() + MIN_VALIDITY_SECS)
        });
        Ok(direct.map(str::to_owned).unwrap_or(entry))
    }

    /// mpv no pudo abrir la entrada `entry_id` (p. ej. YouTube respondió 403) y pasó a la
    /// siguiente. Si era una URL precargada, se pide otra, se pone en su lugar y, si mpv acaba de
    /// saltar desde ella, se vuelve a ella: la canción suena en vez de perderse.
    pub async fn recover(&self, mpv: &Mpv, iface: &InterfaceRef<Player>, entry_id: i64) -> Result<(), String> {
        let playlist = mpv.get("playlist").await?;
        let items = playlist.as_array().cloned().unwrap_or_default();
        let Some(index) = items.iter().position(|it| it["id"].as_i64() == Some(entry_id)) else {
            return Ok(()); // ya no está en la cola
        };
        let entry = items[index]["filename"].as_str().unwrap_or_default().to_owned();
        let Some(original) = iface.get().await.state.resolved.get(&entry).map(|r| r.original.clone()) else {
            return Ok(()); // no es una precargada: mpv ya lo intentó con yt-dlp
        };
        let now = now();
        {
            let mut recovered = self.recovered.lock().unwrap();
            recovered.retain(|_, at| now < *at + RECOVER_COOLDOWN_SECS);
            if recovered.insert(original.clone(), now).is_some() {
                return Err(format!("{original}: volvió a fallar, se salta"));
            }
        }
        // Si suena la que venía después, se volverá a esta; si el usuario ya se movió, no.
        let came_from_here = mpv.get("playlist-pos").await?.as_i64() == Some(index as i64 + 1);
        if !self.in_flight.lock().unwrap().insert(original.clone()) {
            return Ok(()); // ya se está resolviendo
        }
        // Se acaba de cortar la música: alguien espera.
        let swapped = self.swap(mpv, iface, &entry, &original, true).await;
        self.in_flight.lock().unwrap().remove(&original);
        let Some(direct) = swapped? else {
            return Ok(());
        };
        crate::annales::error(&format!("recuperada tras un fallo al abrirla: {original}"));
        if came_from_here
            && let Some((index, _)) = find_entry(&mpv.get("playlist").await?, &direct)
            && mpv.get("playlist-pos").await?.as_i64() == Some(index as i64 + 1)
        {
            mpv.command(json!(["playlist-play-index", index])).await?;
        }
        Ok(())
    }

    /// Ajusta la cola en vivo a la lista actual de YouTube: quita las canciones que ya no están
    /// y mete las nuevas en posiciones al azar después de la actual. Devuelve (añadidas, quitadas).
    pub async fn sync_queue(
        &self,
        mpv: &Mpv,
        iface: &InterfaceRef<Player>,
        entries: &[String],
    ) -> Result<(usize, usize), String> {
        let _guard = self.queue_lock.lock().await;
        let playlist = mpv.get("playlist").await?;
        let items = playlist.as_array().cloned().unwrap_or_default();

        // ID de video de cada entrada (las precargadas son URLs de googlevideo).
        let present: Vec<(usize, Option<String>, bool)> = {
            let player = iface.get().await;
            items
                .iter()
                .enumerate()
                .map(|(i, it)| {
                    let file = it["filename"].as_str().unwrap_or_default();
                    let id = player
                        .state
                        .resolved
                        .get(file)
                        .map(|r| r.id.clone())
                        .or_else(|| crate::tabularium::video_id(file));
                    (i, id, it["current"].as_bool() == Some(true))
                })
                .collect()
        };
        let wanted: HashSet<&str> = entries.iter().map(String::as_str).collect();
        if wanted.is_empty() {
            return Ok((0, 0)); // por si YouTube devolvió la lista vacía por un error
        }

        // Quitar de abajo hacia arriba para no desplazar los índices pendientes.
        let mut removed = 0;
        for (index, id, current) in present.iter().rev() {
            if let Some(id) = id
                && !wanted.contains(id.as_str())
                && !current
            {
                mpv.command(json!(["playlist-remove", index])).await?;
                if let Some(file) = items[*index]["filename"].as_str() {
                    iface.get_mut().await.state.resolved.remove(file);
                }
                removed += 1;
            }
        }

        let have: HashSet<&str> = present.iter().filter_map(|(_, id, _)| id.as_deref()).collect();
        let mut added = 0;
        for id in entries.iter().filter(|id| !have.contains(id.as_str())) {
            let pos = mpv.get("playlist-pos").await?.as_i64().unwrap_or(0).max(0) as usize;
            let count = mpv.get("playlist-count").await?.as_i64().unwrap_or(0).max(0) as usize;
            let index = pos + 1 + crate::praeludium::random_below(count.saturating_sub(pos));
            mpv.command(json!(["loadfile", crate::tabularium::watch_url(id), "insert-at", index])).await?;
            added += 1;
        }
        if removed > 0 {
            crate::nuntius::publish_ids(mpv, iface).await;
        }
        Ok((added, removed))
    }

    /// Lanza la precarga en segundo plano (no bloquea el bucle de eventos).
    pub fn spawn(&self, mpv: Mpv, iface: InterfaceRef<Player>) {
        let me = self.clone();
        tokio::spawn(async move {
            if let Err(e) = me.run(&mpv, &iface).await {
                crate::annales::error(&format!("precarga: {e}"));
            }
        });
    }

    async fn run(&self, mpv: &Mpv, iface: &InterfaceRef<Player>) -> Result<(), String> {
        // En paralelo: cada una tarda ~2-4 s en resolverse; en fila se sumarían. La anterior solo
        // se renueva si su URL está por caducar (tras una pausa de horas), para que «Anterior»
        // siga siendo instantáneo; no se resuelve si mpv la abrió por su cuenta.
        let (prev, next, after) = tokio::join!(
            self.prefetch_at(mpv, iface, -1),
            self.prefetch_at(mpv, iface, 1),
            self.prefetch_at(mpv, iface, 2),
        );
        prev.and(next).and(after)
    }

    async fn prefetch_at(&self, mpv: &Mpv, iface: &InterfaceRef<Player>, offset: i64) -> Result<(), String> {
        let pos = mpv.get("playlist-pos").await?.as_i64().unwrap_or(-1);
        let count = mpv.get("playlist-count").await?.as_i64().unwrap_or(0);
        if pos < 0 || count <= offset.abs() {
            return Ok(());
        }
        let looping = mpv.get("loop-playlist").await.is_ok_and(|v| v != json!(false) && v != json!("no"));
        let next = match pos + offset {
            n if (0..count).contains(&n) => n,
            n if looping => n.rem_euclid(count),
            _ => return Ok(()),
        };

        let key = format!("playlist/{next}/filename");
        let entry = mpv.get(&key).await?.as_str().ok_or("entrada sin nombre")?.to_owned();
        let original = {
            let player = iface.get().await;
            match player.state.resolved.get(&entry) {
                Some(r) if r.expires > now() + MIN_VALIDITY_SECS => return Ok(()),
                Some(r) => r.original.clone(), // precargada pero a punto de caducar
                None if offset > 0 && is_youtube(&entry) => entry.clone(),
                None => return Ok(()),
            }
        };

        if !self.in_flight.lock().unwrap().insert(original.clone()) {
            return Ok(()); // ya se está resolviendo
        }
        let result = self.swap(mpv, iface, &entry, &original, false).await;
        self.in_flight.lock().unwrap().remove(&original);
        result.map(drop)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quote_usa_longitud_en_bytes() {
        assert_eq!(quote("a,b"), "%3%a,b");
        assert_eq!(quote("Rita Payés"), "%11%Rita Payés");
    }

    #[test]
    fn distingue_videos_no_disponibles() {
        let reason = unavailable_reason;
        assert_eq!(reason("ERROR: [youtube] fakeVideo01: This video is unavailable"), Some("ya no está en YouTube"));
        assert_eq!(
            reason("ERROR: [youtube] abc: Private video. Sign in if you've been granted access"),
            Some("es un video privado")
        );
        assert!(
            reason("ERROR: [youtube] abc: Video unavailable. This video has been removed by the uploader").is_some()
        );
        // Los de la lista del usuario: no se pueden escuchar sin cuenta.
        assert_eq!(
            reason("ERROR: [youtube] EUOrqba5Owk: This video is only available to Music Premium members"),
            Some("solo con YouTube Music Premium")
        );
        assert_eq!(
            reason("ERROR: [youtube] v4BGCGmPyh0: Sign in to confirm your age. This video may be inappropriate"),
            Some("YouTube pide confirmar la edad")
        );
        // Pasajeros o del cliente: se reintenta.
        assert_eq!(reason("ERROR: [youtube] abc: Requested format is not available. Use --list-formats"), None);
        assert_eq!(reason("ERROR: [youtube] abc: Unable to download API page: HTTP Error 503"), None);
        assert_eq!(reason("ERROR: [youtube] ZM_Gamwxvtc: Sign in to confirm you’re not a bot."), None);
    }

    #[test]
    fn comprueba_el_final_de_la_cancion() {
        assert_eq!(probe_range(Some(20_000_000)), (19_998_976, 19_999_999));
        assert_eq!(probe_range(Some(500)), (0, 499));
        assert_eq!(probe_range(None), (PROBE_AT, PROBE_AT + 1023));
    }

    #[test]
    fn reconoce_enlaces_de_youtube() {
        assert!(is_youtube("https://music.youtube.com/watch?v=abc"));
        assert!(is_youtube("https://youtu.be/abc"));
        assert!(!is_youtube("https://rr3---sn.googlevideo.com/videoplayback?expire=1"));
    }
}
