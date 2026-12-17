//! *Tabularium*: el archivo de Roma, donde se guardaba la memoria de la ciudad. Aquí se guardan tus listas.
//!
//! Listas guardadas: `~/.config/vestigium/playlists.json` y portadas en `~/.cache/vestigium/covers/`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Playlist {
    /// ID de YouTube (parámetro `list=`).
    pub id: String,
    pub url: String,
    pub name: String,
    #[serde(default)]
    pub count: Option<u32>,
    /// Imagen elegida por el usuario (ya recortada a 256x256). Si no hay, se usa la portada de YouTube.
    #[serde(default)]
    pub icon: Option<PathBuf>,
    /// IDs de los videos de la lista. Con esto el motor arma la cola sin preguntar a YouTube.
    #[serde(default)]
    pub entries: Vec<String>,
    /// Título de cada video (por ID), para mostrar la cola en la ventana.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub titles: HashMap<String, String>,
    /// Artista y duración de cada video (por ID). Las listas guardadas antes no lo tienen hasta
    /// que se vuelven a leer de YouTube, cosa que pasa al reproducirlas.
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub songs: HashMap<String, Song>,
}

/// Lo que se sabe de una canción además de su título.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Song {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub artist: String,
    /// En segundos; 0 si no se sabe.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub duration: u32,
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// El artista a partir del canal de YouTube: los canales automáticos de YouTube Music se llaman
/// «Artista - Topic», y muchos oficiales llevan «VEVO» u «Official» pegado al nombre.
pub fn artist_of_channel(channel: &str) -> String {
    let mut name = channel.trim();
    for suffix in [" - Topic", "VEVO", " Official", " Oficial"] {
        if let Some(rest) = name.strip_suffix(suffix)
            && !rest.trim().is_empty()
        {
            name = rest.trim();
        }
    }
    name.to_owned()
}

/// 75 → «1:15»; 3725 → «1:02:05».
pub fn format_duration(seconds: u32) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if h > 0 { format!("{h}:{m:02}:{s:02}") } else { format!("{m}:{s:02}") }
}

impl Playlist {
    /// Imagen a mostrar: la personalizada o la portada descargada de YouTube.
    pub fn cover(&self) -> Option<PathBuf> {
        self.icon.clone().filter(|p| p.exists()).or_else(|| Some(cover_path(&self.id)).filter(|p| p.exists()))
    }
}

/// Nombre de las carpetas de datos: `~/.config/vestigium`, `~/.cache/vestigium`… (o
/// `vestigium-officina` en la versión experimental).
const DIR: &str = crate::ID;
/// Las de la versión estable: de ahí copia sus listas la Officina la primera vez.
const STABLE_DIR: &str = "vestigium";
/// Cómo se llamaban antes de que la app se llamara Vestigium.
const LEGACY_DIR: &str = "ytm-lite";

/// Carpetas XDG con datos de la app: (variable, valor por defecto bajo `$HOME`).
const XDG_DIRS: [(&str, &str); 4] = [
    ("XDG_CONFIG_HOME", ".config"),
    ("XDG_CACHE_HOME", ".cache"),
    ("XDG_DATA_HOME", ".local/share"),
    ("XDG_STATE_HOME", ".local/state"),
];

fn xdg_base(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(fallback))
}

pub(crate) fn xdg_dir(var: &str, fallback: &str) -> PathBuf {
    xdg_base(var, fallback).join(DIR)
}

/// Prepara las carpetas de datos la primera vez que arranca. Devuelve las que creó.
///
/// - Vestigium: la app se llamaba ytm-lite, así que sus carpetas pasan a las nuevas.
/// - Vestigium Officina: copia las listas, las preferencias y las portadas de la estable. Desde
///   ahí cada una guarda lo suyo, y un fallo de la experimental no toca las de la estable.
///   El registro de errores no se copia: es de cada una.
pub fn migrate_legacy() -> Vec<PathBuf> {
    let (from, copy) = if crate::OFFICINA { (STABLE_DIR, true) } else { (LEGACY_DIR, false) };
    let mut created = Vec::new();
    for (var, fallback) in XDG_DIRS {
        if copy && var == "XDG_STATE_HOME" {
            continue;
        }
        let base = xdg_base(var, fallback);
        match migrate_dir(&base, from, DIR, copy) {
            Ok(true) => created.push(base.join(DIR)),
            Ok(false) => {}
            Err(e) => crate::annales::error(&format!("no se pudo pasar {from} a {DIR} en {}: {e}", base.display())),
        }
    }
    if !copy {
        let state = xdg_dir("XDG_STATE_HOME", ".local/state");
        for (old, new) in [("ytm-lite.log", "vestigium.log"), ("ytm-lite.log.1", "vestigium.log.1")] {
            if state.join(old).exists() && !state.join(new).exists() {
                let _ = std::fs::rename(state.join(old), state.join(new));
            }
        }
    }
    // Restos de cuando ytm-lite se instalaba a mano: su lanzador y su icono, que ya no pinta
    // nadie. Si no están, no pasa nada.
    let data = xdg_base("XDG_DATA_HOME", ".local/share");
    for old in ["applications/ytm-lite.desktop", "icons/hicolor/scalable/apps/ytm-lite.svg"] {
        let _ = std::fs::remove_file(data.join(old));
    }
    // Las imágenes propias de las listas se guardan con su ruta completa.
    if created.contains(&data.join(DIR)) || created.contains(&xdg_dir("XDG_CONFIG_HOME", ".config")) {
        let mut list = load();
        let mut changed = false;
        for p in &mut list {
            if let Some(icon) = p.icon.as_deref().and_then(|i| relocate(i, &data.join(from), &data.join(DIR))) {
                p.icon = Some(icon);
                changed = true;
            }
        }
        if changed && let Err(e) = save(&list) {
            crate::annales::error(&format!("actualizar las imágenes de las listas: {e}"));
        }
    }
    created
}

/// Pasa `base/from` a `base/to` (moviéndola, o copiándola si `copy`) si existe la primera y no
/// la segunda.
fn migrate_dir(base: &Path, from: &str, to: &str, copy: bool) -> std::io::Result<bool> {
    let (old, new) = (base.join(from), base.join(to));
    if !old.is_dir() || new.exists() {
        return Ok(false);
    }
    if !copy {
        return std::fs::rename(&old, &new).map(|()| true);
    }
    // Se copia a una carpeta temporal y se renombra al final: si la copia falla a medias, la
    // próxima vez se intenta de nuevo en vez de quedarse con una copia incompleta.
    let tmp = base.join(format!(".{to}.copiando"));
    let _ = std::fs::remove_dir_all(&tmp);
    copy_dir(&old, &tmp).and_then(|()| std::fs::rename(&tmp, &new)).map(|()| true).inspect_err(|_| {
        let _ = std::fs::remove_dir_all(&tmp);
    })
}

/// Copia una carpeta con todo su contenido (sin seguir enlaces simbólicos).
fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let dest = to.join(entry.file_name());
        if kind.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), &dest)?;
        }
    }
    Ok(())
}

/// `path` con `old` cambiado por `new` al principio (`None` si no empieza por `old`).
fn relocate(path: &Path, old: &Path, new: &Path) -> Option<PathBuf> {
    path.strip_prefix(old).ok().map(|rest| new.join(rest))
}

pub fn cache_dir() -> PathBuf {
    xdg_dir("XDG_CACHE_HOME", ".cache")
}

pub fn config_file() -> PathBuf {
    xdg_dir("XDG_CONFIG_HOME", ".config").join("playlists.json")
}

/// Portada descargada de YouTube.
pub fn cover_path(id: &str) -> PathBuf {
    cache_dir().join("covers").join(format!("{id}.jpg"))
}

/// Imagen personalizada (copia recortada de la que elija el usuario).
pub fn icon_path(id: &str) -> PathBuf {
    xdg_dir("XDG_DATA_HOME", ".local/share").join("icons").join(format!("{id}.png"))
}

pub fn load() -> Vec<Playlist> {
    std::fs::read_to_string(config_file()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save(list: &[Playlist]) -> Result<(), String> {
    let file = config_file();
    let dir = file.parent().expect("config_file tiene carpeta");
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let tmp = file.with_extension("json.tmp");
    let json = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, json).and_then(|_| std::fs::rename(&tmp, &file)).map_err(|e| e.to_string())
}

/// Extrae el ID de lista de un enlace de YouTube / YouTube Music (`...list=ID...`).
pub fn list_id(url: &str) -> Option<String> {
    let url = url.trim();
    let start = ["?list=", "&list="].iter().find_map(|k| url.find(k).map(|i| i + k.len()))?;
    let rest = &url[start..];
    let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(rest.len());
    (end > 0).then(|| rest[..end].to_owned())
}

pub fn playlist_url(id: &str) -> String {
    format!("https://music.youtube.com/playlist?list={id}")
}

/// ID del video en un enlace `...watch?v=ID` o `youtu.be/ID`.
pub fn video_id(url: &str) -> Option<String> {
    let start = ["?v=", "&v=", "youtu.be/"].iter().find_map(|k| url.find(k).map(|i| i + k.len()))?;
    let rest = &url[start..];
    let end = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(rest.len());
    (end > 0).then(|| rest[..end].to_owned())
}

pub fn watch_url(video_id: &str) -> String {
    format!("https://music.youtube.com/watch?v={video_id}")
}

pub struct Info {
    pub title: String,
    pub count: Option<u32>,
    /// Las portadas que ofrece YouTube, de la más grande a la más pequeña (la más grande a veces
    /// no existe: en los álbumes, `maxresdefault.jpg` da 404).
    pub thumbnails: Vec<String>,
    pub entries: Vec<String>,
    pub titles: HashMap<String, String>,
    pub songs: HashMap<String, Song>,
}

/// Pregunta a yt-dlp el nombre, número de canciones y portada de la lista.
pub fn fetch_info(url: &str) -> Result<Info, String> {
    let out = Command::new("yt-dlp")
        .args(["--flat-playlist", "--dump-single-json", "--no-warnings", url])
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("No se pudo ejecutar yt-dlp: {e}"))?;
    if !out.status.success() {
        return Err(friendly_error(&String::from_utf8_lossy(&out.stderr)));
    }
    let v: Value = serde_json::from_slice(&out.stdout).map_err(|e| format!("Respuesta rara de yt-dlp: {e}"))?;
    Ok(parse_info(&v))
}

/// Lee la respuesta de `yt-dlp --flat-playlist --dump-single-json`.
fn parse_info(v: &Value) -> Info {
    let entries = v["entries"].as_array();
    let count = v["playlist_count"].as_u64().or_else(|| entries.map(|e| e.len() as u64)).map(|c| c as u32);
    let first_video = entries
        .and_then(|e| e.first())
        .and_then(|e| e["id"].as_str())
        .map(|id| format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"));
    let thumbnails = v["thumbnails"]
        .as_array()
        .into_iter()
        .flatten()
        .rev()
        .filter_map(|t| t["url"].as_str().map(str::to_owned))
        .chain(first_video)
        .collect();
    // Los videos eliminados (por derechos de autor, por su autor) siguen en la lista, pero YouTube
    // ya no da su título: se dejan fuera para no saltar a ellos. Solo si el resto sí lo tiene, por
    // si algún día yt-dlp dejara de darlos.
    let has_titles = entries.into_iter().flatten().any(|e| e["title"].is_string());
    Info {
        title: v["title"].as_str().unwrap_or("Lista sin nombre").to_owned(),
        count: if has_titles {
            entries.map(|e| e.iter().filter(|e| e["title"].is_string()).count() as u32).or(count)
        } else {
            count
        },
        thumbnails,
        entries: entries
            .into_iter()
            .flatten()
            .filter(|e| !has_titles || e["title"].is_string())
            .filter_map(|e| e["id"].as_str().map(str::to_owned))
            .collect(),
        titles: entries
            .into_iter()
            .flatten()
            .filter_map(|e| Some((e["id"].as_str()?.to_owned(), e["title"].as_str()?.to_owned())))
            .collect(),
        songs: entries
            .into_iter()
            .flatten()
            .filter_map(|e| {
                let song = Song {
                    artist: e["channel"].as_str().or(e["uploader"].as_str()).map(artist_of_channel).unwrap_or_default(),
                    duration: e["duration"].as_f64().map_or(0, |d| d.round() as u32),
                };
                (song != Song::default()).then(|| Some((e["id"].as_str()?.to_owned(), song))).flatten()
            })
            .collect(),
    }
}

fn friendly_error(stderr: &str) -> String {
    let lower = stderr.to_lowercase();
    if lower.contains("does not exist") {
        "YouTube dice que esa lista no existe. Revisa que el enlace esté completo.".into()
    } else if lower.contains("private") {
        "La lista es privada. Cámbiala a pública o no listada en YouTube Music.".into()
    } else if lower.contains("http error 400") || lower.contains("http error 404") {
        // YouTube responde así a un identificador de lista que no existe o está incompleto.
        "YouTube no reconoce esa lista. Revisa que el enlace esté completo.".into()
    } else if lower.contains("unable to download") || lower.contains("network") {
        "No se pudo conectar con YouTube. Revisa tu conexión.".into()
    } else {
        stderr.lines().rfind(|l| l.contains("ERROR")).unwrap_or("yt-dlp falló sin explicar por qué").trim().to_owned()
    }
}

/// La primera portada que se pueda descargar. Se baja aparte y se mueve al final: un intento
/// fallido no deja un archivo a medias que luego pareciera la portada.
fn download_cover(urls: &[String], dest: &Path) -> bool {
    let tmp = dest.with_extension("part");
    for url in urls {
        if download(url, &tmp) && std::fs::metadata(&tmp).is_ok_and(|m| m.len() > 0) {
            ensure_jpeg(&tmp);
            return std::fs::rename(&tmp, dest).is_ok();
        }
    }
    let _ = std::fs::remove_file(&tmp);
    false
}

/// YouTube a veces da la portada en PNG aunque la URL diga .jpg, y la ventana (Slint) y KDE se
/// fían de la extensión: no la mostraban. Se deja siempre en JPEG de verdad. Las que ya lo son
/// no se tocan (solo se leen 3 bytes). `false` si no es una imagen que se pueda leer.
pub fn ensure_jpeg(path: &Path) -> bool {
    use std::io::{Read, Write};
    let mut magic = [0u8; 3];
    let Ok(mut file) = std::fs::File::open(path) else { return false };
    if file.read_exact(&mut magic).is_ok() && magic == [0xFF, 0xD8, 0xFF] {
        return true;
    }
    let decoded =
        image::ImageReader::open(path).ok().and_then(|r| r.with_guessed_format().ok()).and_then(|r| r.decode().ok());
    let Some(img) = decoded else { return false };
    let tmp = path.with_extension("jpeg.part");
    let written = std::fs::File::create(&tmp).is_ok_and(|f| {
        let mut out = std::io::BufWriter::new(f);
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90).encode_image(&img.to_rgb8()).is_ok()
            && out.flush().is_ok()
    });
    if written && std::fs::rename(&tmp, path).is_ok() {
        return true;
    }
    let _ = std::fs::remove_file(&tmp);
    false
}

/// Vuelve a leer la lista de YouTube y a descargar su portada (si no tiene una imagen propia):
/// para cuando no cargó o cambió.
pub fn reload(id: &str) -> Result<Playlist, String> {
    let _ = std::fs::remove_file(cover_path(id));
    refresh(id)
}

fn download(url: &str, dest: &Path) -> bool {
    if let Some(dir) = dest.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    Command::new("curl").args(["-sfL", "-m", "20", "-o"]).arg(dest).arg(url).status().is_ok_and(|s| s.success())
}

/// Recorta al centro en cuadrado y reduce a 256x256 con ffmpeg (las fotos de 4K ocuparían
/// ~30 MB de RAM decodificadas). Devuelve la ruta nueva.
pub fn import_image(id: &str, src: &Path) -> Result<PathBuf, String> {
    let dest = icon_path(id);
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let ok = Command::new("ffmpeg")
        .args(["-loglevel", "error", "-y", "-i"])
        .arg(src)
        .args(["-vf", "crop='min(iw,ih)':'min(iw,ih)',scale=256:256", "-frames:v", "1"])
        .arg(&dest)
        .stdin(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if ok { Ok(dest) } else { Err("No se pudo convertir la imagen (¿es un formato de imagen válido?)".into()) }
}

/// Añade una lista a partir de un enlace. Bloquea unos segundos (consulta a YouTube).
pub fn add(url: &str, name: Option<String>) -> Result<Playlist, String> {
    let id = list_id(url).ok_or("Ese enlace no es de una lista (le falta «list=…»).")?;
    if load().iter().any(|p| p.id == id) {
        return Err("Esa lista ya está guardada.".into());
    }
    let url = playlist_url(&id);
    let info = fetch_info(&url)?;
    download_cover(&info.thumbnails, &cover_path(&id));
    let playlist = Playlist {
        id,
        url,
        name: name.unwrap_or(info.title),
        count: info.count,
        icon: None,
        entries: info.entries,
        titles: info.titles,
        songs: info.songs,
    };

    // Se vuelve a leer por si cambió mientras se consultaba a YouTube.
    let mut all = load();
    all.push(playlist.clone());
    save(&all)?;
    Ok(playlist)
}

/// Vuelve a leer de YouTube las canciones de una lista guardada (por si cambió).
pub fn refresh(id: &str) -> Result<Playlist, String> {
    let info = fetch_info(&playlist_url(id))?;
    // Tras borrar la caché la portada ya no está: se vuelve a descargar.
    if !cover_path(id).exists() {
        download_cover(&info.thumbnails, &cover_path(id));
    }
    let mut updated = None;
    update(id, |p| {
        if !info.entries.is_empty() {
            p.entries = info.entries;
            p.titles = info.titles;
            p.songs = info.songs;
            p.count = info.count;
        }
        updated = Some(p.clone());
    })?;
    updated.ok_or_else(|| "La lista ya no existe.".into())
}

/// Aplica un cambio a una lista guardada y guarda.
pub fn update(id: &str, change: impl FnOnce(&mut Playlist)) -> Result<(), String> {
    let mut all = load();
    let p = all.iter_mut().find(|p| p.id == id).ok_or("La lista ya no existe.")?;
    change(p);
    save(&all)
}

pub fn remove(id: &str) -> Result<Playlist, String> {
    let mut all = load();
    let pos = all.iter().position(|p| p.id == id).ok_or("La lista ya no existe.")?;
    let removed = all.remove(pos);
    save(&all)?;
    let _ = std::fs::remove_file(cover_path(id));
    let _ = std::fs::remove_file(icon_path(id));
    Ok(removed)
}

#[cfg(test)]
mod tests {
    #[test]
    fn portada_png_con_nombre_jpg() {
        let dir = std::env::temp_dir().join(format!("vestigium-portada-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("lista.jpg");
        image::RgbImage::from_pixel(8, 8, image::Rgb([200, 40, 40]))
            .save_with_format(&path, image::ImageFormat::Png)
            .unwrap();
        assert!(super::ensure_jpeg(&path), "se convierte");
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[..3], &[0xFF, 0xD8, 0xFF], "ahora es JPEG de verdad");
        let modified = std::fs::metadata(&path).unwrap().modified().unwrap();
        assert!(super::ensure_jpeg(&path), "una JPEG se deja como está");
        assert_eq!(std::fs::metadata(&path).unwrap().modified().unwrap(), modified);
        std::fs::write(&path, b"no es una imagen").unwrap();
        assert!(!super::ensure_jpeg(&path), "lo que no es imagen no se toca");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn pasa_las_carpetas_de_ytm_lite_a_vestigium() {
        let base = std::env::temp_dir().join(format!("vestigium-migra-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("ytm-lite")).unwrap();
        std::fs::write(base.join("ytm-lite/playlists.json"), "[]").unwrap();
        assert!(migrate_dir(&base, "ytm-lite", "vestigium", false).unwrap());
        assert!(base.join("vestigium/playlists.json").exists());
        assert!(!base.join("ytm-lite").exists());
        // Ya migrada (o sin nada que migrar): no hace nada.
        assert!(!migrate_dir(&base, "ytm-lite", "vestigium", false).unwrap());
        // Si ya hay datos nuevos, los viejos no los pisan.
        std::fs::create_dir_all(base.join("ytm-lite")).unwrap();
        assert!(!migrate_dir(&base, "ytm-lite", "vestigium", false).unwrap());
        assert!(base.join("ytm-lite").exists());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn la_officina_copia_los_datos_de_la_estable() {
        let base = std::env::temp_dir().join(format!("vestigium-officina-copia-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(base.join("vestigium/icons")).unwrap();
        std::fs::write(base.join("vestigium/playlists.json"), "[]").unwrap();
        std::fs::write(base.join("vestigium/icons/PL1.png"), "png").unwrap();
        assert!(migrate_dir(&base, "vestigium", "vestigium-officina", true).unwrap());
        assert_eq!(std::fs::read_to_string(base.join("vestigium-officina/icons/PL1.png")).unwrap(), "png");
        assert!(base.join("vestigium-officina/playlists.json").exists());
        // La estable sigue intacta, y no queda la carpeta temporal.
        assert!(base.join("vestigium/playlists.json").exists());
        assert!(!base.join(".vestigium-officina.copiando").exists());
        // Una vez copiada, no se vuelve a copiar encima.
        std::fs::write(base.join("vestigium/playlists.json"), "[1]").unwrap();
        assert!(!migrate_dir(&base, "vestigium", "vestigium-officina", true).unwrap());
        assert_eq!(std::fs::read_to_string(base.join("vestigium-officina/playlists.json")).unwrap(), "[]");
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn corrige_la_ruta_de_las_imagenes() {
        let (old, new) = (Path::new("/h/.local/share/ytm-lite"), Path::new("/h/.local/share/vestigium"));
        assert_eq!(
            relocate(Path::new("/h/.local/share/ytm-lite/icons/PL1.png"), old, new),
            Some(new.join("icons/PL1.png"))
        );
        assert_eq!(relocate(Path::new("/otra/ruta.png"), old, new), None);
    }

    use super::*;
    use serde_json::json;

    #[test]
    fn deja_fuera_los_videos_eliminados() {
        let v = json!({"title": "L", "playlist_count": 3, "entries": [
            {"id": "a", "title": "Uno"}, {"id": "b", "title": null}, {"id": "c", "title": "Tres"}]});
        let info = parse_info(&v);
        assert_eq!(info.entries, ["a", "c"]);
        assert_eq!(info.count, Some(2));
        // Si ninguna trae título no se descarta nada.
        let v = json!({"title": "L", "playlist_count": 2, "entries": [{"id": "a"}, {"id": "b"}]});
        assert_eq!(parse_info(&v).entries, ["a", "b"]);
    }

    #[test]
    fn guarda_artista_y_duracion() {
        let v = json!({"title": "L", "entries": [
            {"id": "a", "title": "Uno", "channel": "Flor de Jamaica - Topic", "duration": 250.0},
            {"id": "b", "title": "Dos", "uploader": "NPR Music", "duration": 958},
            {"id": "c", "title": "Tres"}]});
        let info = parse_info(&v);
        assert_eq!(info.songs["a"], Song { artist: "Flor de Jamaica".into(), duration: 250 });
        assert_eq!(info.songs["b"], Song { artist: "NPR Music".into(), duration: 958 });
        assert!(!info.songs.contains_key("c"), "sin datos no se guarda nada");
    }

    #[test]
    fn artista_a_partir_del_canal() {
        assert_eq!(artist_of_channel("Flor de Jamaica - Topic"), "Flor de Jamaica");
        assert_eq!(artist_of_channel("MalumaVEVO"), "Maluma");
        assert_eq!(artist_of_channel("Hernan Gomez Oficial"), "Hernan Gomez");
        assert_eq!(artist_of_channel("Måneskin Official"), "Måneskin");
        assert_eq!(artist_of_channel("VEVO"), "VEVO");
        assert_eq!(artist_of_channel("David Guetta"), "David Guetta");
    }

    #[test]
    fn formato_de_duracion() {
        assert_eq!(format_duration(0), "0:00");
        assert_eq!(format_duration(75), "1:15");
        assert_eq!(format_duration(958), "15:58");
        assert_eq!(format_duration(3725), "1:02:05");
    }

    #[test]
    fn explica_los_errores_de_yt_dlp() {
        let bad = "ERROR: [youtube:tab] PLxx: Unable to download API page: HTTP Error 400: Bad Request";
        assert!(friendly_error(bad).contains("no reconoce esa lista"));
        let offline = "ERROR: Unable to download API page: <urlopen error [Errno -3] Temporary failure>";
        assert!(friendly_error(offline).contains("conectar"));
    }

    use super::list_id;

    #[test]
    fn extrae_id_de_lista() {
        let id = "PLXab0g97CJi8";
        assert_eq!(list_id(&format!("https://music.youtube.com/playlist?list={id}")).as_deref(), Some(id));
        assert_eq!(list_id(&format!("https://www.youtube.com/watch?v=abc&list={id}&index=2")).as_deref(), Some(id));
        assert_eq!(list_id(&format!("  https://music.youtube.com/playlist?list={id}&si=xyz \n")).as_deref(), Some(id));
        assert_eq!(list_id("https://music.youtube.com/watch?v=abc"), None);
        assert_eq!(list_id("https://example.com/?blacklist=x"), None);
    }

    #[test]
    fn extrae_id_de_video() {
        use super::video_id;
        assert_eq!(video_id("https://music.youtube.com/watch?v=ZVEeAxeyAPU").as_deref(), Some("ZVEeAxeyAPU"));
        assert_eq!(
            video_id("https://www.youtube.com/watch?list=PL1&v=Fo89b8zAIE4&t=3").as_deref(),
            Some("Fo89b8zAIE4")
        );
        assert_eq!(video_id("https://youtu.be/oLgZo6Qi3Uo").as_deref(), Some("oLgZo6Qi3Uo"));
        assert_eq!(video_id("https://rr3---sn.googlevideo.com/videoplayback?expire=1&itag=251"), None);
    }
}
