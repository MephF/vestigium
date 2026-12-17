//! *Facies*: el rostro. La ventana, lo que ves de Vestigium.
//!
//! vestigium-gui: ventana para guardar listas (pegando el enlace) y reproducirlas.
//!
//! La reproducción la hace el motor `vestigium` en un proceso aparte, así que la música
//! sigue al cerrar la ventana y la ventana no gasta nada mientras está cerrada.

slint::include_modules!();

use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, SharedString, VecModel};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::ffi::OsStr;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use vestigium::tabularium::{self, Playlist};
use vestigium::{annales, arbitrium, caelum, custos, genus, imago, lustratio, medicus, ordo, praecursor, titulus};

/// Nombre del .desktop de la ventana: KDE lo usa como icono del reproductor en el widget.
const DESKTOP_ID: &str = vestigium::ID;

/// El motor, junto a la ventana: instalado se llama como el paquete (`vestigium-officina` en la
/// Officina); compilado con cargo, `vestigium`.
fn engine_path() -> PathBuf {
    let dir = std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf));
    [vestigium::ID, env!("CARGO_PKG_NAME")]
        .into_iter()
        .filter_map(|name| Some(dir.as_ref()?.join(name)))
        .find(|p| p.exists())
        .unwrap_or_else(|| vestigium::ID.into())
}

/// Ejecuta el motor en su propia sesión: sobrevive al cierre de la ventana.
fn run_engine<S: AsRef<OsStr>>(args: impl IntoIterator<Item = S>) {
    let mut cmd = Command::new(engine_path());
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    unsafe {
        cmd.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    match cmd.spawn() {
        // Se recoge en un hilo para no dejar procesos zombi mientras la ventana sigue abierta.
        Ok(mut child) => drop(std::thread::spawn(move || child.wait())),
        Err(e) => annales::error(&format!("no se pudo lanzar vestigium: {e}")),
    }
}

/// Ejecuta el motor y espera a que termine. El error es su última línea de stderr.
fn engine_output(args: &[&str]) -> Result<(), String> {
    let out = Command::new(engine_path())
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("No se pudo ejecutar vestigium: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    Err(stderr.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("vestigium falló").trim().to_owned())
}

/// Copia texto al portapapeles: Klipper (KDE), wl-copy (Wayland) o xclip (X11).
fn copy_to_clipboard(text: &str) -> bool {
    use std::io::Write;
    for qdbus in ["qdbus6", "qdbus"] {
        let ok = Command::new(qdbus)
            .args(["org.kde.klipper", "/klipper", "setClipboardContents", text])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if ok {
            return true;
        }
    }
    for (program, args) in [("wl-copy", &[][..]), ("xclip", &["-selection", "clipboard"][..])] {
        let Ok(mut child) =
            Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn()
        else {
            continue;
        };
        let written = child.stdin.take().is_some_and(|mut stdin| stdin.write_all(text.as_bytes()).is_ok());
        if written && child.wait().is_ok_and(|s| s.success()) {
            return true;
        }
    }
    false
}

/// Diálogo nativo de KDE. Devuelve la salida si el usuario aceptó.
fn kdialog(args: &[&str]) -> Option<String> {
    let out = Command::new("kdialog").args(args).stdin(Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_owned())
}

/// Hace `work` en un hilo (sin congelar la ventana) y luego `done` en el hilo de la interfaz.
fn background<T: Send + 'static>(
    ui: &Vestigium,
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(&Vestigium, T) + Send + 'static,
) {
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let result = work();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                done(&ui, result);
            }
        });
    });
}

fn show(ui: &Vestigium, message: &str, is_error: bool) {
    ui.set_message(message.into());
    ui.set_message_is_error(is_error);
}

thread_local! {
    /// Listas cuya portada se volvió a descargar: Slint guarda las imágenes por ruta y mostraría
    /// la de antes, así que estas se leen del archivo.
    static RELOADED: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

fn to_item(p: &Playlist, playing_id: &str) -> PlaylistItem {
    let fresh = |path: &Path| {
        // Por el contenido, no por la extensión: YouTube da PNG aunque se guarde como .jpg.
        let img = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?.into_rgba8();
        let (w, h) = img.dimensions();
        Some(Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(img.as_raw(), w, h)))
    };
    let cover = p.cover().and_then(|path| {
        // Las que YouTube dio en PNG con nombre .jpg (de antes de que se convirtieran al bajarlas).
        if p.icon.is_none() {
            tabularium::ensure_jpeg(&path);
        }
        let reloaded = p.icon.is_none() && RELOADED.with_borrow(|r| r.contains(&p.id));
        if reloaded { fresh(&path) } else { Image::load_from_path(&path).ok() }
    });
    PlaylistItem {
        id: p.id.as_str().into(),
        name: p.name.as_str().into(),
        subtitle: p.count.map(|c| format!("{c} canciones")).unwrap_or_default().into(),
        has_cover: cover.is_some(),
        cover: cover.unwrap_or_default(),
        custom_icon: p.icon.is_some(),
        playing: p.id == playing_id,
    }
}

fn refresh(ui: &Vestigium) {
    let playing = ui.get_now_id();
    let items: Vec<PlaylistItem> = tabularium::load().iter().map(|p| to_item(p, &playing)).collect();
    // La sala abierta sigue a su lista: si empieza a sonar o cambia de nombre se ve al momento,
    // y si se eliminó, se vuelve a la estantería.
    if ui.get_room_open() {
        let id = ui.get_room().id;
        match items.iter().find(|p| p.id == id) {
            Some(p) => ui.set_room(p.clone()),
            None => ui.set_room_open(false),
        }
    }
    if ui.get_selected() > items.len() as i32 {
        ui.set_selected(-1);
    }
    ui.set_playlists(ModelRc::new(VecModel::from(items)));
}

fn find(id: &str) -> Option<Playlist> {
    tabularium::load().into_iter().find(|p| p.id == id)
}

/// La cola está abierta en la ventana: solo entonces se lee entera en cada consulta.
static QUEUE_OPEN: AtomicBool = AtomicBool::new(false);

/// Listas guardadas (títulos, artistas y duraciones) para la cola y la sala: la que suena y la
/// de la sala abierta. Una lista grande ocupa cientos de KB en playlists.json: se vuelve a leer
/// solo si el archivo cambió (fecha de modificación).
type SavedCache = Vec<(String, Option<std::time::SystemTime>, Arc<tabularium::Playlist>)>;
static SAVED: Mutex<SavedCache> = Mutex::new(Vec::new());

fn saved(list_id: &str) -> Arc<tabularium::Playlist> {
    let modified = std::fs::metadata(tabularium::config_file()).and_then(|m| m.modified()).ok();
    let mut cache = SAVED.lock().unwrap();
    if let Some((_, _, list)) = cache.iter().find(|(id, at, _)| id == list_id && *at == modified && modified.is_some())
    {
        return list.clone();
    }
    let list = Arc::new(find(list_id).unwrap_or_default());
    cache.retain(|(id, _, _)| id != list_id);
    cache.insert(0, (list_id.to_owned(), modified, list.clone()));
    cache.truncate(2);
    list
}

thread_local! {
    /// Cuándo se pulsó aleatorio por última vez (la ventana lo muestra al momento).
    static SHUFFLE_ASKED: std::cell::Cell<Option<Instant>> = const { std::cell::Cell::new(None) };
}

/// Estado del motor, consultado cada segundo en un hilo aparte.
struct NowPlaying {
    list_id: String,
    title: String,
    paused: bool,
    shuffle: bool,
    volume: Option<f64>,
    /// Minutos que faltan para que el temporizador detenga la música (0: sin temporizador).
    sleep_min: i32,
    /// Portada de la canción que suena, ya descargada.
    cover: Option<PathBuf>,
    /// La cola entera, solo si está abierta en la ventana.
    queue: Option<Vec<ordo::Entry>>,
    /// Artista de la canción que suena, si la lista guardada lo sabe.
    artist: String,
    /// Dónde va y cuánto dura, en segundos.
    position: Option<(f64, f64)>,
}

/// Portadas de las canciones: `~/.cache/vestigium/thumbs/<id>.jpg`, como mucho [`MAX_THUMBS`].
const MAX_THUMBS: usize = 30;

/// Descarga (si hace falta) la miniatura del video. `failed` evita reintentar cada segundo.
async fn thumbnail(id: &str, failed: &mut HashSet<String>) -> Option<PathBuf> {
    let dir = tabularium::cache_dir().join("thumbs");
    let file = dir.join(format!("{id}.jpg"));
    if file.exists() {
        return Some(file);
    }
    if failed.contains(id) {
        return None;
    }
    let _ = std::fs::create_dir_all(&dir);
    let tmp = file.with_extension("part");
    // mqdefault: 320x180 sin franjas negras (la misma que usa el widget de KDE).
    let url = format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg");
    let ok = tokio::process::Command::new("curl")
        .args(["-sfL", "-m", "15", "-o"])
        .arg(&tmp)
        .arg(url)
        .stdin(Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success());
    if !ok || std::fs::rename(&tmp, &file).is_err() {
        let _ = std::fs::remove_file(&tmp);
        failed.insert(id.to_owned());
        return None;
    }
    prune_thumbnails(&dir);
    Some(file)
}

/// Deja solo las [`MAX_THUMBS`] miniaturas más recientes.
fn prune_thumbnails(dir: &std::path::Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> =
        entries.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    for (_, path) in files.into_iter().skip(MAX_THUMBS) {
        let _ = std::fs::remove_file(path);
    }
}

async fn query(paths: &custos::Paths, failed: &mut HashSet<String>) -> Option<NowPlaying> {
    let running = custos::running(paths)?;
    let mpv = custos::connect(paths).await?;
    let title = mpv.get("media-title").await.ok();
    let paused = mpv.get("pause").await.ok().and_then(|v| v.as_bool()).unwrap_or(false);
    let offline = ordo::offline(&mpv).await;
    let list_id = tabularium::list_id(&running.url).unwrap_or_default();
    let video_id = ordo::current_video_id(&mpv).await;
    let cover = match &video_id {
        Some(id) => thumbnail(id, failed).await,
        None => None,
    };
    let artist = video_id.and_then(|id| saved(&list_id).songs.get(&id).map(|s| s.artist.clone())).unwrap_or_default();
    let queue = if QUEUE_OPEN.load(Ordering::Relaxed) { ordo::read(&mpv, &saved(&list_id)).await.ok() } else { None };
    Some(NowPlaying {
        list_id,
        title: if offline {
            "Sin conexión a internet".to_owned()
        } else {
            title.as_ref().and_then(|t| t.as_str()).filter(|t| !t.starts_with("http")).unwrap_or("Cargando…").to_owned()
        },
        paused,
        shuffle: mpv.get(ordo::SHUFFLE_PROP).await.ok().and_then(|v| v.as_bool()).unwrap_or(false),
        volume: mpv.get("volume").await.ok().and_then(|v| v.as_f64()),
        sleep_min: ordo::sleep_remaining(&mpv).await.map_or(0, |s| s.div_ceil(60) as i32),
        cover,
        queue,
        artist,
        position: if offline { None } else { ordo::position(&mpv).await },
    })
}

thread_local! {
    /// Última modificación vista de playlists.json (el motor lo reescribe al releer las listas).
    static STORE_MTIME: Cell<Option<std::time::SystemTime>> = const { Cell::new(None) };
    /// Lo último que se mostró, para no rehacerlo cada segundo.
    static SHOWN: RefCell<Shown> = RefCell::new(Shown::default());
}

#[derive(Default)]
struct Shown {
    cover: Option<PathBuf>,
    /// Volumen que informó el motor la última vez: solo se toca el deslizador si cambia, así no
    /// salta mientras el usuario lo mueve.
    volume: Option<f64>,
    queue: Option<Vec<ordo::Entry>>,
}

fn store_changed() -> bool {
    let mtime = std::fs::metadata(tabularium::config_file()).and_then(|m| m.modified()).ok();
    STORE_MTIME.with(|seen| seen.replace(mtime) != mtime)
}

/// Altura de una fila de la cola (`QueueRow` en ui/vestigium.slint).
const QUEUE_ROW: f32 = 56.0;

fn apply(ui: &Vestigium, now: Option<NowPlaying>) {
    ui.set_now_active(now.is_some());
    let id = now.as_ref().map(|n| n.list_id.clone()).unwrap_or_default();
    match now {
        Some(n) => {
            ui.set_now_title(n.title.into());
            ui.set_now_artist(n.artist.into());
            let (position, duration) = n.position.unwrap_or_default();
            ui.set_now_position(position as f32);
            ui.set_now_duration(duration as f32);
            ui.set_now_paused(n.paused);
            // Si se acaba de pulsar, el motor aún no lo sabe: se espera a que lo diga.
            if SHUFFLE_ASKED.with(|a| a.get().is_none_or(|at| at.elapsed() > Duration::from_secs(3))) {
                ui.set_shuffle(n.shuffle);
            }
            ui.set_sleep_min(n.sleep_min);
            SHOWN.with_borrow_mut(|shown| {
                if shown.cover != n.cover {
                    let image = n.cover.as_ref().and_then(|p| Image::load_from_path(p).ok());
                    ui.set_now_has_cover(image.is_some());
                    ui.set_now_cover(image.unwrap_or_default());
                    shown.cover = n.cover;
                }
                if shown.volume != n.volume && !ui.get_volume_held() {
                    if let Some(v) = n.volume {
                        ui.set_now_volume(v as f32);
                    }
                    shown.volume = n.volume;
                }
                if let Some(q) = n.queue
                    && shown.queue.as_ref() != Some(&q)
                {
                    // Al abrir la cola se lleva la vista a la canción que suena.
                    if shown.queue.is_none()
                        && let Some(current) = q.iter().position(|e| e.current)
                    {
                        ui.set_queue_scroll(-(current.saturating_sub(2) as f32 * QUEUE_ROW));
                    }
                    show_queue(ui, &q);
                    shown.queue = Some(q);
                }
            });
        }
        None => {
            if ui.get_queue_open() {
                close_queue(ui);
            }
        }
    }
    let changed = store_changed();
    if ui.get_now_id().as_str() != id || changed {
        let name = find(&id).map(|p| p.name).unwrap_or_default();
        ui.set_now_list(name.into());
        ui.set_now_id(id.into());
        refresh(ui);
    }
}

/// Muestra la cola, o solo las canciones que coinciden con lo que se busca.
fn show_queue(ui: &Vestigium, queue: &[ordo::Entry]) {
    let items: Vec<QueueItem> = ordo::search(queue, &ui.get_queue_filter())
        .into_iter()
        .map(|i| {
            let e = &queue[i];
            QueueItem {
                index: i as i32,
                title: e.title.as_str().into(),
                artist: e.artist.as_str().into(),
                duration: if e.duration > 0 {
                    tabularium::format_duration(e.duration).into()
                } else {
                    SharedString::new()
                },
                current: e.current,
            }
        })
        .collect();
    ui.set_queue_total(queue.len() as i32);
    ui.set_queue(ModelRc::new(VecModel::from(items)));
}

fn open_queue(ui: &Vestigium) {
    SHOWN.with_borrow_mut(|shown| shown.queue = None);
    ui.set_queue(ModelRc::default());
    ui.set_queue_total(0);
    ui.set_queue_filter(SharedString::new());
    ui.set_queue_open(true);
    QUEUE_OPEN.store(true, Ordering::Relaxed);
}

fn close_queue(ui: &Vestigium) {
    QUEUE_OPEN.store(false, Ordering::Relaxed);
    ui.set_queue_open(false);
    ui.set_queue(ModelRc::default());
    SHOWN.with_borrow_mut(|shown| shown.queue = None);
    SAVED.lock().unwrap().clear();
}

// ---- La sala ----------------------------------------------------------------------------

/// La sala abierta en la ventana: id de su lista (vacío si no hay ninguna).
static ROOM: Mutex<String> = Mutex::new(String::new());
/// La ventana abrió otra sala: el hilo de consulta debe volver a mandar todo.
static ROOM_RESET: AtomicBool = AtomicBool::new(false);
/// Discos que caben como mucho en el mueble de la sala.
const MAX_SPINES: usize = 160;

/// Lo que necesita la sala, preparado en el hilo de consulta.
struct RoomData {
    list_id: String,
    /// La canción, si la lista de la sala es la que suena.
    song: Option<RoomSongData>,
    /// Portada de una canción nueva, ya recortada y con la etiqueta girada.
    art: Option<Art>,
    /// Los discos del mueble y las etiquetas de sus cajones, solo cuando cambian.
    spines: Option<Shelf>,
    /// «Buscando géneros y años · 12 de 40» mientras se pregunta a MusicBrainz ("" si no).
    progress: String,
}

struct RoomSongData {
    id: String,
    details: titulus::Details,
    place: String,
}

struct Art {
    square: Option<SharedPixelBuffer<Rgba8Pixel>>,
    frames: Vec<SharedPixelBuffer<Rgba8Pixel>>,
}

#[derive(Default)]
struct SpineData {
    id: String,
    title: String,
    artist: String,
    index: usize,
    duration: u32,
    /// Cajón y sitio en el mueble (ver `genus::arrange`).
    cube: usize,
    pos: usize,
    /// «Rock · 1990», lo que se sepa.
    detail: String,
    /// Por qué YouTube no la da (Premium, edad, borrada); vacío si se puede escuchar.
    unavailable: String,
}

/// Los discos ya en sus cajones, y las etiquetas de los cajones.
type Shelf = (Vec<SpineData>, Vec<(usize, String)>);

/// Cómo se ordenan los cajones (la preferencia, cargada al abrir y cambiada desde la sala).
static ROOM_SORT: Mutex<String> = Mutex::new(String::new());

/// La búsqueda de géneros y años en curso: una sola a la vez, aunque se cierre y se vuelva a
/// abrir la sala (dos a la vez pasarían del límite de MusicBrainz y responde «ocupado»).
struct Lookup {
    list_id: String,
    done: usize,
    total: usize,
}

static LOOKUP: Mutex<Option<Lookup>> = Mutex::new(None);

/// Canciones por grupo: unas cinco peticiones a MusicBrainz, y los cajones se reordenan con
/// cada grupo que llega.
const LOOKUP_GROUP: usize = 20;

/// Lo que el hilo de consulta ya mandó a la sala.
#[derive(Default)]
struct RoomState {
    art_id: String,
    spines_key: String,
    fetching: HashSet<String>,
}

/// El año de la ficha de YouTube (de salida o, si no, de subida).
fn titulus_year(id: &str) -> Option<i32> {
    let d = titulus::load(id)?;
    d.released.or(d.uploaded)?.get(..4)?.parse().ok()
}

/// Ordena los discos en sus cajones y, si el orden necesita géneros o años que aún no se
/// saben, empieza a preguntarlos (uno por segundo, solo los de esta sala).
fn arrange_spines(list_id: &str, mut spines: Vec<SpineData>) -> (Vec<SpineData>, Vec<(usize, String)>) {
    let sort = genus::Sort::from_key(&ROOM_SORT.lock().unwrap());
    let known: Vec<Option<genus::Info>> = spines.iter().map(|s| genus::load(&s.id)).collect();
    let items: Vec<genus::Item> = spines
        .iter()
        .zip(&known)
        .map(|(s, info)| genus::Item {
            title: s.title.clone(),
            artist: s.artist.clone(),
            year: info.as_ref().and_then(|i| i.year).or_else(|| titulus_year(&s.id)),
            genre: info.as_ref().and_then(|i| i.genre.clone()),
            duration: s.duration,
        })
        .collect();
    let (places, labels) = genus::arrange(&items, sort);
    for ((spine, item), (cube, pos)) in spines.iter_mut().zip(&items).zip(places) {
        spine.cube = cube;
        spine.pos = pos;
        let year = item.year.map(|y| y.to_string());
        spine.detail = [item.genre.clone(), year].into_iter().flatten().collect::<Vec<_>>().join(" · ");
    }
    let mut lookup = LOOKUP.lock().unwrap();
    if sort.needs_lookup() && lookup.is_none() {
        let todo: Vec<genus::Wanted> = spines
            .iter()
            .zip(&known)
            .filter(|(_, info)| info.is_none())
            .map(|(s, _)| genus::Wanted {
                id: s.id.clone(),
                title: s.title.clone(),
                artist: s.artist.clone(),
                fallback_year: titulus_year(&s.id),
            })
            .collect();
        if !todo.is_empty() {
            *lookup = Some(Lookup { list_id: list_id.to_owned(), done: 0, total: todo.len() });
            let list = list_id.to_owned();
            tokio::spawn(async move {
                for group in todo.chunks(LOOKUP_GROUP) {
                    // Se dejó la sala o se cambió de orden: se para.
                    let sort = genus::Sort::from_key(&ROOM_SORT.lock().unwrap());
                    if *ROOM.lock().unwrap() != list || !sort.needs_lookup() {
                        break;
                    }
                    genus::lookup_group(group).await;
                    if let Some(l) = LOOKUP.lock().unwrap().as_mut() {
                        l.done += group.len();
                    }
                }
                *LOOKUP.lock().unwrap() = None;
            });
        }
    }
    (spines, labels)
}

/// La miniatura grande (1280×720) de un video, para la funda del centro de la sala.
async fn hd_cover(id: &str, failed: &mut HashSet<String>) -> Option<PathBuf> {
    let key = format!("hd:{id}");
    if failed.contains(&key) {
        return None;
    }
    let dir = tabularium::cache_dir().join("thumbs");
    let file = dir.join(format!("{id}-hd.jpg"));
    if file.exists() {
        return Some(file);
    }
    let _ = std::fs::create_dir_all(&dir);
    let tmp = file.with_extension("part");
    let ok = tokio::process::Command::new("curl")
        .args(["-sfL", "-m", "15", "-o"])
        .arg(&tmp)
        .arg(format!("https://i.ytimg.com/vi/{id}/maxresdefault.jpg"))
        .stdin(Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success());
    if !ok || std::fs::rename(&tmp, &file).is_err() {
        let _ = std::fs::remove_file(&tmp);
        failed.insert(key);
        return None;
    }
    prune_thumbnails(&dir);
    Some(file)
}

/// Portada de la canción: un cuadrado de 480 px para la funda y la etiqueta girada (~50 ms).
async fn prepare_art(id: &str, failed: &mut HashSet<String>) -> Art {
    let file = match hd_cover(id, failed).await {
        Some(file) => Some(file),
        None => thumbnail(id, failed).await,
    };
    let square = file.and_then(|f| imago::decode(&f)).map(|b| imago::square(&b, 480));
    let frames = square.as_ref().map(|s| imago::label_frames(s, 128)).unwrap_or_default();
    Art { square, frames }
}

async fn room_data(
    paths: &custos::Paths,
    state: &mut RoomState,
    playing: &str,
    failed: &mut HashSet<String>,
) -> Option<RoomData> {
    let room_id = ROOM.lock().unwrap().clone();
    if ROOM_RESET.swap(false, Ordering::Relaxed) || room_id.is_empty() {
        let fetching = std::mem::take(&mut state.fetching);
        *state = RoomState { fetching, ..RoomState::default() };
    }
    if room_id.is_empty() {
        return None;
    }
    let list = saved(&room_id);
    // Lo que cambia el orden de los cajones: la preferencia y cada pocas respuestas de MusicBrainz.
    // (Si aún termina la de otra sala, esta empieza cuando acabe: cambia `order`.)
    let (done, total, running, other) = match LOOKUP.lock().unwrap().as_ref() {
        Some(l) if l.list_id == room_id => (l.done, l.total, true, false),
        Some(_) => (0, 0, false, true),
        None => (0, 0, false, false),
    };
    let progress = if running { format!("Buscando géneros y años · {done} de {total}") } else { String::new() };
    // Las que YouTube no da se ven apagadas: cada una que se descubre cambia los discos.
    let unavailable = praecursor::unavailable_songs();
    let order = format!("{}:{done}:{running}:{other}:{}", ROOM_SORT.lock().unwrap(), unavailable.len());
    let mut data = RoomData { list_id: room_id.clone(), song: None, art: None, spines: None, progress };
    let mpv = if playing == room_id { custos::connect(paths).await } else { None };
    let Some(mpv) = mpv else {
        // La lista no suena: los discos son sus canciones guardadas, en orden.
        let key = format!("{room_id}::{order}");
        if state.spines_key != key {
            state.spines_key = key;
            state.art_id.clear();
            let spines = list.entries.iter().take(MAX_SPINES).enumerate().map(|(index, id)| SpineData {
                id: id.clone(),
                title: list.titles.get(id).cloned().unwrap_or_default(),
                artist: list.songs.get(id).map(|s| s.artist.clone()).unwrap_or_default(),
                duration: list.songs.get(id).map_or(0, |s| s.duration),
                index,
                unavailable: unavailable.get(id).cloned().unwrap_or_default(),
                ..SpineData::default()
            });
            data.spines = Some(arrange_spines(&room_id, spines.collect()));
        }
        return Some(data);
    };
    let id = ordo::current_video_id(&mpv).await?;
    let number = |v: Result<serde_json::Value, String>| v.ok().and_then(|v| v.as_i64());
    let pos = number(mpv.get("playlist-pos").await);
    let count = number(mpv.get("playlist-count").await);
    let details = match titulus::load(&id) {
        Some(details) => details,
        None => {
            // La pide a yt-dlp una sola vez, sin esperar: llega en una consulta posterior.
            if state.fetching.insert(id.clone()) {
                let id = id.clone();
                tokio::spawn(async move {
                    titulus::fetch(&id).await;
                });
            }
            let title = mpv.get("media-title").await.ok().and_then(|v| v.as_str().map(str::to_owned));
            let song = list.songs.get(&id);
            titulus::Details {
                title: title.filter(|t| !t.starts_with("http")).unwrap_or_default(),
                artists: song.map(|s| s.artist.clone()).filter(|a| !a.is_empty()).into_iter().collect(),
                duration: song.map_or(0, |s| s.duration),
                ..titulus::Details::default()
            }
        }
    };
    let place = match (pos, count) {
        (Some(p), Some(c)) if p >= 0 && c > 0 => format!("Canción {} de {c}", p + 1),
        _ => String::new(),
    };
    if state.art_id != id {
        state.art_id = id.clone();
        data.art = Some(prepare_art(&id, failed).await);
    }
    // Los discos: lo que viene después y luego lo que ya sonó. Se releen al cambiar de canción.
    let key = format!("{room_id}:{id}:{order}");
    if state.spines_key != key
        && let Ok(queue) = ordo::read(&mpv, &list).await
    {
        state.spines_key = key;
        let current = queue.iter().position(|e| e.current).unwrap_or(0);
        let next = (current + 1..queue.len()).chain(0..current);
        let spines = next.take(MAX_SPINES).filter_map(|index| {
            let e = &queue[index];
            let id = e.video_id.clone()?;
            let duration = list.songs.get(&id).map_or(0, |s| s.duration);
            Some(SpineData {
                unavailable: unavailable.get(&id).cloned().unwrap_or_default(),
                id,
                title: e.title.clone(),
                artist: e.artist.clone(),
                index,
                duration,
                ..SpineData::default()
            })
        });
        data.spines = Some(arrange_spines(&room_id, spines.collect()));
    }
    data.song = Some(RoomSongData { id, details, place });
    Some(data)
}

/// La ficha escrita para la sala.
fn room_song(song: &RoomSongData) -> RoomSong {
    let d = &song.details;
    let artists = d.artist_line();
    let (date_label, date) = match (&d.released, &d.uploaded) {
        (Some(r), _) if r.len() == 4 => ("Año", r.clone()),
        (Some(r), _) => ("Salió el", titulus::format_date(r)),
        (None, Some(u)) => ("Se subió el", titulus::format_date(u)),
        (None, None) => ("", String::new()),
    };
    let channel = d.channel.clone().unwrap_or_default();
    // El canal solo si aporta algo: sin artistas, ya es lo que se muestra como artista.
    let show_channel = !d.artists.is_empty() && tabularium::artist_of_channel(&channel) != artists;
    RoomSong {
        id: song.id.as_str().into(),
        title: d.title.as_str().into(),
        artists: artists.into(),
        album: d.album.clone().filter(|a| *a != d.title).unwrap_or_default().into(),
        date_label: date_label.into(),
        date: date.into(),
        duration: if d.duration > 0 { tabularium::format_duration(d.duration).into() } else { SharedString::new() },
        channel: if show_channel { channel.into() } else { SharedString::new() },
        views: d.views.map(titulus::format_views).unwrap_or_default().into(),
        place: song.place.as_str().into(),
    }
}

thread_local! {
    /// Lista cuyos datos muestran ahora las propiedades de la sala.
    static ROOM_SHOWN: RefCell<String> = const { RefCell::new(String::new()) };
}

fn bump_serial(ui: &Vestigium) {
    ui.set_room_serial(ui.get_room_serial().wrapping_add(1));
}

fn apply_room(ui: &Vestigium, room: Option<RoomData>) {
    let Some(room) = room else { return };
    // Llegó tarde: la ventana ya abrió otra sala.
    if ROOM_SHOWN.with_borrow(|shown| *shown != room.list_id) {
        return;
    }
    if let Some((spines, labels)) = room.spines {
        let cube_count = spines.iter().map(|s| s.cube as i32 + 1).max().unwrap_or(0);
        let spines: Vec<Spine> = spines
            .into_iter()
            .map(|s| {
                let (r, g, b) = imago::spine_color(&s.id);
                Spine {
                    id: s.id.into(),
                    title: s.title.into(),
                    artist: s.artist.into(),
                    color: slint::Color::from_rgb_u8(r, g, b),
                    index: s.index as i32,
                    cube: s.cube as i32,
                    pos: s.pos as i32,
                    detail: s.detail.into(),
                    unavailable: s.unavailable.into(),
                }
            })
            .collect();
        // Sin rehacer los discos si son los mismos sitios: rehacerlos perdería el clic que esté a
        // medias (pasa a menudo mientras llegan géneros y años) y el ratón dejaría de estar encima.
        let current = ui.get_room_spines();
        match current.as_any().downcast_ref::<VecModel<Spine>>() {
            Some(model) if model.row_count() == spines.len() => {
                for (i, spine) in spines.into_iter().enumerate() {
                    if model.row_data(i).as_ref() != Some(&spine) {
                        model.set_row_data(i, spine);
                    }
                }
            }
            _ => ui.set_room_spines(ModelRc::new(VecModel::from(spines))),
        }
        let labels: Vec<CubeLabel> =
            labels.into_iter().map(|(cube, text)| CubeLabel { cube: cube as i32, text: text.into() }).collect();
        ui.set_room_labels(ModelRc::new(VecModel::from(labels)));
        ui.set_room_cube_count(cube_count);
    }
    if ui.get_room_progress().as_str() != room.progress {
        ui.set_room_progress(room.progress.into());
    }
    match room.song {
        None => {
            if !ui.get_room_song().id.is_empty() {
                ui.set_room_song(RoomSong::default());
                ui.set_room_frames(ModelRc::default());
                ui.set_room_has_art(false);
                bump_serial(ui);
            }
        }
        Some(song) => {
            if let Some(art) = room.art {
                ui.set_room_has_art(art.square.is_some());
                ui.set_room_art(art.square.map(Image::from_rgba8).unwrap_or_default());
                let frames: Vec<Image> = art.frames.into_iter().map(Image::from_rgba8).collect();
                ui.set_room_frames(ModelRc::new(VecModel::from(frames)));
            }
            let is_new = ui.get_room_song().id.as_str() != song.id;
            ui.set_room_song(room_song(&song));
            if is_new {
                bump_serial(ui);
            }
        }
    }
}

/// Se abrió (o cerró, con "") la sala de una lista.
fn room_shown(ui: &Vestigium, id: &str) {
    *ROOM.lock().unwrap() = id.to_owned();
    ROOM_RESET.store(true, Ordering::Relaxed);
    let same = ROOM_SHOWN.with_borrow(|shown| shown == id);
    if !same && !id.is_empty() {
        // Otra lista: nada de la sala anterior debe asomar mientras llegan sus datos.
        ui.set_room_song(RoomSong::default());
        ui.set_room_art(Image::default());
        ui.set_room_has_art(false);
        ui.set_room_frames(ModelRc::default());
        ui.set_room_spines(ModelRc::default());
    }
    if !id.is_empty() {
        ROOM_SHOWN.with_borrow_mut(|shown| *shown = id.to_owned());
    } else {
        SAVED.lock().unwrap().clear();
    }
}

/// Efectos de sonido de la sala: grabados en el binario, se copian a la caché la primera vez y
/// suenan con pw-play (o paplay), al volumen de la música.
const SOUNDS: [(&str, &[u8]); 3] = [
    ("funda", include_bytes!("../assets/sala/funda.wav")),
    ("guardar", include_bytes!("../assets/sala/guardar.wav")),
    ("aguja", include_bytes!("../assets/sala/aguja.wav")),
];

fn play_effect(name: &str, volume: f32) {
    let Some((_, bytes)) = SOUNDS.iter().find(|(n, _)| *n == name) else { return };
    if volume <= 0.0 {
        return;
    }
    let dir = tabularium::cache_dir().join("sonidos");
    let file = dir.join(format!("{name}.wav"));
    if std::fs::metadata(&file).map(|m| m.len()).ok() != Some(bytes.len() as u64) {
        let _ = std::fs::create_dir_all(&dir);
        if std::fs::write(&file, bytes).is_err() {
            return;
        }
    }
    let volume = format!("{:.2}", (volume / 100.0).clamp(0.0, 1.0));
    let spawn = |cmd: &mut Command| cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    let child = spawn(Command::new("pw-play").arg(format!("--volume={volume}")).arg(&file))
        .or_else(|_| spawn(Command::new("paplay").arg(&file)));
    if let Ok(mut child) = child {
        drop(std::thread::spawn(move || child.wait()));
    }
}

/// Volumen al momento mientras se arrastra el deslizador: cada valor va directo al mpv del motor
/// por su socket, sin lanzar un proceso por cada píxel. Si llegan varios juntos solo se manda el
/// último, así nunca se acumula retraso. El motor lo guarda al ver el cambio.
fn volume_preview() -> tokio::sync::mpsc::UnboundedSender<f32> {
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<f32>();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
        let Ok(runtime) = runtime else { return };
        let paths = custos::paths();
        runtime.block_on(async move {
            let mut mpv = None;
            while let Some(mut volume) = rx.recv().await {
                while let Ok(newer) = rx.try_recv() {
                    volume = newer;
                }
                let set = serde_json::json!(["set_property", "volume", volume.round()]);
                // La conexión se reutiliza; si el motor se reinició, se reconecta una vez.
                for _ in 0..2 {
                    if mpv.is_none() {
                        mpv = custos::connect(&paths).await;
                    }
                    let Some(m) = &mpv else { break };
                    if m.command(set.clone()).await.is_ok() {
                        break;
                    }
                    mpv = None;
                }
            }
        });
    });
    tx
}

fn watch_engine(ui: &Vestigium) {
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
        let Ok(runtime) = runtime else { return };
        let paths = custos::paths();
        runtime.block_on(async move {
            let mut failed = HashSet::new();
            let mut room_state = RoomState::default();
            loop {
                let now = query(&paths, &mut failed).await;
                let playing = now.as_ref().map(|n| n.list_id.clone()).unwrap_or_default();
                let room = room_data(&paths, &mut room_state, &playing, &mut failed).await;
                let weak = weak.clone();
                let sent = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        apply(&ui, now);
                        apply_room(&ui, room);
                    }
                });
                if sent.is_err() {
                    break; // la ventana se cerró
                }
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
        });
    });
}

/// La ventana de la casa: cada segundo, el cielo de la hora real (módulo caelum). El cielo se
/// redibuja una vez por minuto y las nubes cada diez, en otro hilo; aquí solo se pasan las
/// imágenes, la luz que entra a la habitación y alguna estrella fugaz.
fn sky_window(ui: &Vestigium, clock: impl Fn() -> caelum::Moment + 'static) -> slint::Timer {
    let c = ui.global::<Caelum>();
    c.set_meteor(Image::from_rgba8(caelum::meteor(120, 60)));
    let driver = Rc::new(RefCell::new(caelum::Driver::default()));
    let clock = Rc::new(clock);
    let weak = ui.as_weak();
    let tick: Rc<dyn Fn()> = {
        let (driver, clock) = (driver.clone(), clock.clone());
        Rc::new(move || {
            let Some(ui) = weak.upgrade() else { return };
            let c = ui.global::<Caelum>();
            let scale = ui.window().scale_factor();
            let w = (c.get_glass_w() * scale).round().max(0.0) as u32;
            let h = (c.get_glass_h() * scale).round().max(0.0) as u32;
            let now = clock();
            let (hour, minute) = now.clock();
            c.set_hour(hour);
            c.set_minute(minute);
            c.set_pixel(1.0 / scale);
            let t = driver.borrow_mut().tick(&now, w, h);
            c.set_night(t.sky.night as f32);
            let (rgb, amount) = caelum::daylight(&t.sky);
            c.set_light(slint::Color::from_rgb_u8(rgb[0], rgb[1], rgb[2]));
            c.set_daylight(amount as f32);
            let (sx, sy) = t.sun.unwrap_or((-1.0, 0.0));
            c.set_sun_x(sx as f32);
            c.set_sun_y(sy as f32);
            if let Some((x, y)) = t.meteor {
                c.set_meteor_x(x as f32);
                c.set_meteor_y(y as f32);
                c.set_meteor_serial(c.get_meteor_serial().wrapping_add(1));
            }
            let sky = t.sky;
            let paint = |make: Box<dyn FnOnce() -> SharedPixelBuffer<Rgba8Pixel> + Send>, clouds: bool| {
                let weak = ui.as_weak();
                std::thread::spawn(move || {
                    let image = make();
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = weak.upgrade() {
                            let c = ui.global::<Caelum>();
                            if clouds {
                                c.set_clouds(Image::from_rgba8(image));
                            } else {
                                c.set_sky(Image::from_rgba8(image));
                            }
                        }
                    });
                });
            };
            if t.redraw_sky {
                paint(Box::new(move || caelum::render(&sky, w, h)), false);
            }
            if t.redraw_clouds {
                paint(Box::new(move || caelum::clouds(&sky, w * 2, h * 3 / 4)), true);
            }
        })
    };
    c.on_sun_clicked({
        let tick = tick.clone();
        move || {
            if driver.borrow_mut().sun_clicked(&clock()) {
                tick();
            }
        }
    });
    tick();
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, Duration::from_secs(1), move || tick());
    timer
}

fn main() -> Result<(), slint::PlatformError> {
    annales::install_panic_hook();
    tabularium::migrate_legacy();
    let ui = Vestigium::new()?;
    ui.set_app_name(vestigium::APP.into());
    ui.set_motto(if vestigium::OFFICINA { "Versión experimental" } else { vestigium::MOTTO }.into());
    ui.set_experimental(vestigium::OFFICINA);
    ui.set_version(env!("VESTIGIUM_VERSION").into());
    // Igual que el nombre del .desktop: así KDE muestra el icono de la app en la ventana y la barra.
    slint::set_xdg_app_id(DESKTOP_ID)?;
    refresh(&ui);
    watch_engine(&ui);
    let _sky = sky_window(&ui, caelum::now);
    // Las canciones de arranque caducan a las ~6 h: al abrir la ventana se renuevan en segundo
    // plano, para que ▶ suene al instante.
    run_engine(["warm"]);
    // Un yt-dlp viejo es la causa más común de que nada suene: se avisa al abrir. No pisa un
    // mensaje que haya aparecido mientras tanto (p. ej. al añadir una lista).
    background(&ui, medicus::ytdlp_warning, |ui, warning| {
        if let Some(warning) = warning
            && ui.get_message().is_empty()
        {
            show(ui, &warning, true);
        }
    });

    ui.on_add({
        let weak = ui.as_weak();
        move |url: SharedString| {
            let Some(ui) = weak.upgrade() else { return };
            let url = url.trim().to_owned();
            if tabularium::list_id(&url).is_none() {
                show(
                    &ui,
                    "Ese enlace no es de una lista (le falta «list=…»). Cópialo desde Compartir → Copiar enlace.",
                    true,
                );
                return;
            }
            ui.set_busy(true);
            show(&ui, "Buscando la lista en YouTube…", false);
            background(
                &ui,
                move || tabularium::add(&url, None),
                |ui, result| {
                    ui.set_busy(false);
                    match result {
                        Ok(p) => {
                            ui.set_url_text(SharedString::new());
                            show(ui, &format!("Añadida: {}", p.name), false);
                            refresh(ui);
                            run_engine(["warm", p.id.as_str()]);
                        }
                        Err(e) => show(ui, &e, true),
                    }
                },
            );
        }
    });

    ui.on_play(|id: SharedString| {
        let Some(p) = find(&id) else { return };
        let icon = p.cover().map(|c| c.to_string_lossy().into_owned()).unwrap_or("multimedia-player".into());
        run_engine(["toggle", &p.url, "--name", &p.name, "--icon", &icon, "--desktop", DESKTOP_ID]);
    });

    ui.on_rename({
        let weak = ui.as_weak();
        move |id: SharedString| {
            let (Some(ui), Some(p)) = (weak.upgrade(), find(&id)) else { return };
            background(
                &ui,
                move || kdialog(&["--title", "Cambiar nombre", "--inputbox", "Nombre de la lista:", &p.name]),
                move |ui, name| {
                    let Some(name) = name.filter(|n| !n.is_empty()) else { return };
                    match tabularium::update(&id, |p| p.name = name) {
                        Ok(()) => {
                            show(ui, "", false);
                            ui.set_now_id(SharedString::new()); // fuerza a refrescar el nombre en la barra
                            refresh(ui);
                        }
                        Err(e) => show(ui, &e, true),
                    }
                },
            );
        }
    });

    ui.on_change_image({
        let weak = ui.as_weak();
        move |id: SharedString| {
            let Some(ui) = weak.upgrade() else { return };
            let pictures = std::env::var("HOME").map(|h| format!("{h}/Pictures")).unwrap_or_default();
            let id_work = id.to_string();
            background(
                &ui,
                move || -> Result<Option<PathBuf>, String> {
                    let Some(file) = kdialog(&[
                        "--title",
                        "Elegir imagen",
                        "--getopenfilename",
                        &pictures,
                        "Imágenes (*.png *.jpg *.jpeg *.webp *.bmp)",
                    ]) else {
                        return Ok(None);
                    };
                    tabularium::import_image(&id_work, file.as_ref()).map(Some)
                },
                move |ui, result| match result {
                    Ok(None) => {}
                    Ok(Some(path)) => match tabularium::update(&id, |p| p.icon = Some(path)) {
                        Ok(()) => {
                            show(ui, "", false);
                            refresh(ui);
                        }
                        Err(e) => show(ui, &e, true),
                    },
                    Err(e) => show(ui, &e, true),
                },
            );
        }
    });

    ui.on_reset_image({
        let weak = ui.as_weak();
        move |id: SharedString| {
            let Some(ui) = weak.upgrade() else { return };
            let _ = std::fs::remove_file(tabularium::icon_path(&id));
            match tabularium::update(&id, |p| p.icon = None) {
                Ok(()) => refresh(&ui),
                Err(e) => show(&ui, &e, true),
            }
        }
    });

    ui.on_reload({
        let weak = ui.as_weak();
        move |id: SharedString| {
            let Some(ui) = weak.upgrade() else { return };
            show(&ui, "Cargando la lista y su portada de nuevo…", false);
            let list = id.to_string();
            background(
                &ui,
                move || tabularium::reload(&list),
                move |ui, result| match result {
                    Ok(p) => {
                        RELOADED.with_borrow_mut(|r| r.insert(p.id.clone()));
                        let cover =
                            if p.cover().is_some() { "con su portada" } else { "sin portada (YouTube no la dio)" };
                        show(
                            ui,
                            &format!("«{}» cargada de nuevo: {} canciones, {cover}.", p.name, p.entries.len()),
                            false,
                        );
                        refresh(ui);
                    }
                    Err(e) => show(ui, &e, true),
                },
            );
        }
    });

    ui.on_remove({
        let weak = ui.as_weak();
        move |id: SharedString| {
            let (Some(ui), Some(p)) = (weak.upgrade(), find(&id)) else { return };
            let question = format!("¿Quitar «{}» de tus listas?\n(No se borra nada de YouTube.)", p.name);
            background(
                &ui,
                move || kdialog(&["--title", "Eliminar lista", "--warningyesno", &question]).is_some(),
                move |ui, confirmed| {
                    if !confirmed {
                        return;
                    }
                    match tabularium::remove(&id) {
                        Ok(p) => {
                            show(ui, &format!("Eliminada: {}", p.name), false);
                            refresh(ui);
                        }
                        Err(e) => show(ui, &e, true),
                    }
                },
            );
        }
    });

    ui.on_clear_cache({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            show(&ui, "Borrando la caché y descargando de nuevo las portadas…", false);
            background(
                &ui,
                || engine_output(&["clear-cache"]),
                |ui, result| {
                    match result {
                        Ok(()) => {
                            show(ui, "Caché borrada: portadas y canciones de arranque preparadas de nuevo.", false)
                        }
                        Err(e) => show(ui, &format!("Caché borrada, pero falló al prepararla de nuevo: {e}"), true),
                    }
                    refresh(ui);
                },
            );
        }
    });

    ui.on_purge({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let question = "¿Borrar todas tus listas, portadas, imágenes y el registro de errores?\n\
                            Se detiene la música. No se puede deshacer (no se borra nada de YouTube).";
            background(
                &ui,
                move || {
                    kdialog(&["--title", "Borrar todos mis datos", "--warningyesno", question])
                        .map(|_| engine_output(&["purge", "--yes"]))
                },
                |ui, result| {
                    match result {
                        None => return,
                        Some(Ok(())) => show(ui, "Se borraron todas tus listas y datos.", false),
                        Some(Err(e)) => show(ui, &e, true),
                    }
                    refresh(ui);
                },
            );
        }
    });

    ui.on_show_uninstall({
        let weak = ui.as_weak();
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let install = lustratio::detect_install();
            ui.set_uninstall_pacman(matches!(install, lustratio::Install::Pacman));
            ui.set_uninstall_command(lustratio::uninstall_command(&install).into());
            ui.set_uninstall_keep_command(lustratio::uninstall_keep_data_command(&install).into());
            ui.set_uninstall_open(true);
        }
    });

    ui.on_copy_text(|text| copy_to_clipboard(&text));

    ui.set_normalize(arbitrium::load().normalize);
    ui.on_open_queue({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                open_queue(&ui);
            }
        }
    });
    ui.on_close_queue({
        let weak = ui.as_weak();
        move || {
            if let Some(ui) = weak.upgrade() {
                close_queue(&ui);
            }
        }
    });
    ui.on_jump(|index| run_engine(["jump".to_owned(), (index + 1).to_string()]));
    ui.on_filter_queue({
        let weak = ui.as_weak();
        move |_| {
            if let Some(ui) = weak.upgrade() {
                SHOWN.with_borrow(|shown| {
                    if let Some(q) = &shown.queue {
                        ui.set_queue_scroll(0.0);
                        show_queue(&ui, q);
                    }
                });
            }
        }
    });
    ui.on_set_volume(|volume| run_engine(["volume".to_owned(), volume.round().to_string()]));
    let preview = volume_preview();
    ui.on_preview_volume(move |volume| {
        let _ = preview.send(volume);
    });
    ui.on_seek(|seconds| run_engine(["seek".to_owned(), format!("{:.1}", seconds.max(0.0))]));
    ui.on_set_normalize(|on| run_engine(["normalize", if on { "on" } else { "off" }]));
    ui.on_set_sleep(|minutes| {
        let arg = if minutes > 0 { minutes.to_string() } else { "off".into() };
        run_engine(["sleep".to_owned(), arg]);
    });

    let sort = arbitrium::load().room_sort;
    *ROOM_SORT.lock().unwrap() = sort.clone();
    ui.set_room_sort(sort.into());
    ui.on_set_room_sort(|key| {
        let key = genus::Sort::from_key(&key).key();
        *ROOM_SORT.lock().unwrap() = key.to_owned();
        if let Err(e) = arbitrium::update(|s| s.room_sort = key.to_owned()) {
            annales::error(&format!("no se pudo guardar el orden de la sala: {e}"));
        }
    });
    ui.set_effects(arbitrium::load().effects);
    ui.on_set_effects(|on| {
        if let Err(e) = arbitrium::update(|s| s.effects = on) {
            annales::error(&format!("no se pudo guardar la preferencia de animaciones: {e}"));
        }
    });
    ui.on_effect({
        let weak = ui.as_weak();
        move |name| {
            if let Some(ui) = weak.upgrade()
                && ui.get_effects()
            {
                play_effect(&name, ui.get_now_volume());
            }
        }
    });
    ui.on_room_shown({
        let weak = ui.as_weak();
        move |id| {
            if let Some(ui) = weak.upgrade() {
                room_shown(&ui, &id);
            }
        }
    });
    ui.on_choose_song({
        let weak = ui.as_weak();
        move |list, spine| {
            let Some(ui) = weak.upgrade() else { return };
            if !spine.unavailable.is_empty() {
                let message = format!("«{}» no se puede escuchar: {}.", spine.title, spine.unavailable);
                show(&ui, &message, true);
                return;
            }
            if ui.get_now_active() && ui.get_now_id() == list {
                run_engine(["jump".to_owned(), (spine.index + 1).to_string()]);
            } else if let Some(p) = find(&list) {
                let icon = p.cover().map(|c| c.to_string_lossy().into_owned()).unwrap_or("multimedia-player".into());
                run_engine([
                    "play",
                    &p.url,
                    "--start",
                    &spine.id,
                    "--name",
                    &p.name,
                    "--icon",
                    &icon,
                    "--desktop",
                    DESKTOP_ID,
                ]);
            }
        }
    });

    // Al quedarse el ratón sobre un disco, el motor lo va resolviendo (~2 s): si luego se elige,
    // suena al momento. Como mucho uno cada 1,5 s y nunca el mismo dos veces seguidas, para no
    // lanzar yt-dlp por cada disco que se cruza.
    ui.on_hint_song({
        let weak = ui.as_weak();
        let last: Rc<RefCell<(String, Option<Instant>)>> = Rc::default();
        move |list, spine| {
            let Some(ui) = weak.upgrade() else { return };
            if !spine.unavailable.is_empty() {
                return;
            }
            let mut last = last.borrow_mut();
            let key = format!("{list}/{}", spine.id);
            if last.0 == key || last.1.is_some_and(|at| at.elapsed() < Duration::from_millis(1500)) {
                return;
            }
            *last = (key, Some(Instant::now()));
            if ui.get_now_active() && ui.get_now_id() == list {
                run_engine(["prepare".to_owned(), (spine.index + 1).to_string()]);
            } else {
                run_engine(["warm", list.as_str(), spine.id.as_str()]);
            }
        }
    });

    ui.set_shuffle(arbitrium::load().shuffle);
    ui.on_set_shuffle(|on| {
        SHUFFLE_ASKED.with(|a| a.set(Some(Instant::now())));
        run_engine(["shuffle", if on { "on" } else { "off" }]);
    });
    ui.on_prev(|| run_engine(["prev"]));
    ui.on_next(|| run_engine(["next"]));
    ui.on_play_pause(|| run_engine(["pause"]));
    ui.on_stop(|| run_engine(["stop"]));

    ui.run()
}

/// Tests de clics: la ventana se crea con el backend de pruebas de Slint (sin pantalla) y se
/// hace clic en el centro de cada botón, como lo haría el ratón.
#[cfg(test)]
mod tests {
    use super::*;
    use i_slint_backend_testing::ElementHandle;
    use slint::LogicalPosition;
    use slint::platform::{Key, PointerEventButton, WindowEvent};
    use std::rc::Rc;

    type Calls = Rc<RefCell<Vec<String>>>;

    fn playlist(id: &str, name: &str, custom_icon: bool) -> PlaylistItem {
        PlaylistItem {
            id: id.into(),
            name: name.into(),
            subtitle: "40 canciones".into(),
            has_cover: false,
            cover: Image::default(),
            custom_icon,
            playing: false,
        }
    }

    /// Ventana con dos listas y la barra de reproducción, sin motor detrás: cada acción
    /// solo se anota en `calls`.
    fn window(calls: &Calls) -> Vestigium {
        let ui = Vestigium::new().unwrap();
        ui.window().set_size(slint::LogicalSize::new(960.0, 600.0));
        ui.set_playlists(ModelRc::new(VecModel::from(vec![
            playlist("PL1", "Tiny Desk", false),
            playlist("PL2", "Mi lista", true),
        ])));
        ui.set_now_active(true);
        ui.set_now_title("Canción de prueba".into());
        ui.set_now_list("Tiny Desk".into());
        ui.set_now_position(50.0);
        ui.set_now_duration(200.0);
        ui.set_queue(ModelRc::new(VecModel::from(vec![
            QueueItem { index: 0, title: "Primera".into(), current: false, ..Default::default() },
            QueueItem { index: 1, title: "Segunda".into(), current: true, ..Default::default() },
            QueueItem { index: 2, title: "Tercera".into(), current: false, ..Default::default() },
        ])));

        macro_rules! record {
            ($on:ident, $name:literal) => {{
                let calls = calls.clone();
                ui.$on(move || calls.borrow_mut().push($name.into()));
            }};
            ($on:ident, $name:literal, $arg:ident) => {{
                let calls = calls.clone();
                ui.$on(move |$arg| calls.borrow_mut().push(format!("{} {}", $name, $arg)));
            }};
        }
        record!(on_add, "add", url);
        record!(on_play, "play", id);
        record!(on_rename, "rename", id);
        record!(on_change_image, "change-image", id);
        record!(on_reset_image, "reset-image", id);
        record!(on_remove, "remove", id);
        record!(on_reload, "reload", id);
        record!(on_prev, "prev");
        record!(on_next, "next");
        record!(on_play_pause, "play-pause");
        record!(on_set_shuffle, "shuffle", on);
        record!(on_stop, "stop");
        record!(on_clear_cache, "clear-cache");
        record!(on_purge, "purge");
        record!(on_jump, "jump", index);
        record!(on_set_sleep, "sleep", minutes);
        record!(on_set_normalize, "normalize", on);
        record!(on_set_volume, "volume", volume);
        record!(on_preview_volume, "preview", volume);
        record!(on_seek, "seek", seconds);
        record!(on_filter_queue, "filter", text);
        record!(on_effect, "effect", name);
        record!(on_set_effects, "set-effects", on);
        record!(on_set_room_sort, "sort", key);
        {
            let calls = calls.clone();
            ui.on_choose_song(move |list, spine| calls.borrow_mut().push(format!("choose {list} {}", spine.id)));
        }
        {
            let calls = calls.clone();
            ui.on_hint_song(move |list, spine| calls.borrow_mut().push(format!("hint {list} {}", spine.id)));
        }
        // Como en main(): abrir y cerrar paneles cambia lo que se ve.
        {
            let (calls, weak) = (calls.clone(), ui.as_weak());
            ui.on_open_queue(move || {
                calls.borrow_mut().push("open-queue".into());
                weak.unwrap().set_queue_open(true);
            });
        }
        {
            let (calls, weak) = (calls.clone(), ui.as_weak());
            ui.on_close_queue(move || {
                calls.borrow_mut().push("close-queue".into());
                weak.unwrap().set_queue_open(false);
            });
        }
        {
            let (calls, weak) = (calls.clone(), ui.as_weak());
            ui.on_show_uninstall(move || {
                calls.borrow_mut().push("show-uninstall".into());
                let ui = weak.unwrap();
                ui.set_uninstall_command("vestigium purge --yes && sudo pacman -R vestigium".into());
                ui.set_uninstall_keep_command("sudo pacman -R vestigium".into());
                ui.set_uninstall_open(true);
            });
        }
        {
            let calls = calls.clone();
            ui.on_copy_text(move |text| {
                calls.borrow_mut().push(format!("copy {text}"));
                true
            });
        }
        ui.show().unwrap();
        ui
    }

    fn find(ui: &Vestigium, label: &str) -> ElementHandle {
        ElementHandle::find_by_accessible_label(ui, label).next().unwrap_or_else(|| panic!("no se ve «{label}»"))
    }

    fn visible(ui: &Vestigium, label: &str) -> bool {
        ElementHandle::find_by_accessible_label(ui, label).any(|e| e.size().height > 0.0)
    }

    async fn click(ui: &Vestigium, label: &str) {
        find(ui, label).single_click(PointerEventButton::Left).await;
    }

    fn key(ui: &Vestigium, key: Key) {
        ui.window().dispatch_event(WindowEvent::KeyPressed { text: key.into() });
        ui.window().dispatch_event(WindowEvent::KeyReleased { text: key.into() });
    }

    /// Espera de verdad (los temporizadores de la ventana siguen el reloj del sistema).
    async fn wait(ms: u64) {
        let (tx, rx) = tokio::sync::oneshot::channel();
        slint::Timer::single_shot(std::time::Duration::from_millis(ms), move || {
            let _ = tx.send(());
        });
        let _ = rx.await;
    }

    /// Un disco en el primer cajón, en el sitio `pos`.
    fn spine(id: &str, title: &str, pos: i32) -> Spine {
        Spine { id: id.into(), title: title.into(), artist: "Artista".into(), pos, ..Default::default() }
    }

    /// Comprueba que desde el último `expect` se registraron exactamente estas acciones.
    fn expect(calls: &Calls, step: &str, wanted: &[&str]) {
        let got = std::mem::take(&mut *calls.borrow_mut());
        assert_eq!(got, wanted, "{step}");
    }

    async fn run_all() {
        let calls = Calls::default();
        let ui = window(&calls);

        // Listas: reproducir y su menú ⋮.
        click(&ui, "Reproducir Tiny Desk").await;
        expect(&calls, "▶ de la lista", &["play PL1"]);
        click(&ui, "Opciones de Tiny Desk").await;
        assert!(!visible(&ui, "Usar portada de YouTube"), "sin imagen propia no se ofrece volver a la portada");
        click(&ui, "Cambiar nombre…").await;
        expect(&calls, "menú ⋮ → Cambiar nombre", &["rename PL1"]);
        click(&ui, "Opciones de Mi lista").await;
        click(&ui, "Usar portada de YouTube").await;
        expect(&calls, "menú ⋮ → Usar portada", &["reset-image PL2"]);
        click(&ui, "Opciones de Mi lista").await;
        click(&ui, "Cambiar imagen…").await;
        click(&ui, "Opciones de Tiny Desk").await;
        click(&ui, "Eliminar").await;
        expect(&calls, "menú ⋮ → imagen y eliminar", &["change-image PL2", "remove PL1"]);
        click(&ui, "Opciones de Tiny Desk").await;
        click(&ui, "Volver a cargar").await;
        expect(&calls, "menú ⋮ → volver a cargar", &["reload PL1"]);

        // Un clic en la funda abre su sala; desde ahí se reproduce. Esc y la flecha vuelven.
        click(&ui, "Abrir Tiny Desk").await;
        assert!(ui.get_room_open() && ui.get_room().id == "PL1", "la funda abre su sala");
        click(&ui, "Reproducir la lista").await;
        expect(&calls, "▶ en la sala", &["play PL1"]);
        key(&ui, Key::Escape);
        assert!(!ui.get_room_open(), "Esc vuelve a la estantería");
        click(&ui, "Abrir Mi lista").await;
        assert!(visible(&ui, "Reproducir la lista"));
        // Si empieza a sonar con la sala abierta, el botón pasa a detener (lo hace refresh()).
        ui.set_room(PlaylistItem { playing: true, ..ui.get_room() });
        assert!(visible(&ui, "Detener la lista"), "en la sala de la que suena, el botón detiene");
        click(&ui, "Volver a la estantería").await;
        assert!(!ui.get_room_open(), "la flecha vuelve a la estantería");
        expect(&calls, "abrir y cerrar salas no toca la música", &[]);

        // La sala de la lista que suena: cada lomo es una canción; al elegir uno, suena.
        ui.set_room_spines(ModelRc::new(VecModel::from(vec![
            spine("s0", "Uno", 0),
            spine("s1", "Dos", 1),
            spine("s2", "Tres", 2),
        ])));
        ui.set_room_cube_count(1);
        ui.set_room_song(RoomSong { id: "s0".into(), title: "Canción uno".into(), ..Default::default() });
        ui.set_room_serial(1);
        click(&ui, "Abrir Tiny Desk").await;
        assert!(visible(&ui, "Canción uno"), "la sala muestra la canción que suena");
        click(&ui, "Disco Dos").await;
        expect(&calls, "elegir un disco", &["choose PL1 s1"]);
        // Con el ratón quieto encima, al rato se pide que lo vayan preparando (una sola vez).
        wait(400).await;
        expect(&calls, "el ratón sobre un disco", &["hint PL1 s1"]);
        wait(400).await;
        expect(&calls, "el ratón sigue quieto", &[]);
        // Una que YouTube no da: se ve apagada y, al pasar el ratón, dice por qué.
        ui.set_room_spines(ModelRc::new(VecModel::from(vec![
            spine("s0", "Uno", 0),
            spine("s1", "Dos", 1),
            Spine { unavailable: "solo con YouTube Music Premium".into(), ..spine("s2", "Tres", 2) },
        ])));
        find(&ui, "Disco Tres").single_click(PointerEventButton::Middle).await;
        assert!(visible(&ui, "No se puede escuchar: solo con YouTube Music Premium"), "el disco dice por qué no suena");
        // El orden de los cajones: se elige en su menú y se recuerda.
        // (A 960 px el botón dice solo el orden, sin «Ordenar:».)
        click(&ui, "Lista").await;
        // La opción, por su acción de accesibilidad (el menú es una ventana aparte).
        let option = ElementHandle::find_by_accessible_label(&ui, "Década")
            .find(|e| e.accessible_role() == Some(i_slint_backend_testing::AccessibleRole::Button))
            .expect("la opción «Década» del menú");
        option.invoke_accessible_default_action();
        wait(20).await;
        expect(&calls, "ordenar por década", &["sort decada"]);
        assert_eq!(ui.get_room_sort(), "decada");
        assert!(visible(&ui, "Década"), "el botón muestra el orden nuevo");
        // Cuando el motor cambia de canción: guarda el disco, saca la funda y pone la aguja.
        ui.set_room_song(RoomSong { id: "s1".into(), title: "Canción dos".into(), ..Default::default() });
        ui.set_room_serial(2);
        wait(20).await; // los `changed` de Slint corren en la siguiente vuelta del bucle
        expect(&calls, "guardar el disco al momento", &["effect guardar"]);
        wait(1700).await;
        expect(&calls, "funda y aguja después", &["effect funda", "effect aguja"]);
        assert!(visible(&ui, "Canción dos"), "tras la animación se ve la canción nueva");
        // Sin animaciones, el cambio es inmediato y en silencio.
        click(&ui, "Opciones de reproducción").await;
        click(&ui, "Animaciones y sonidos").await;
        expect(&calls, "desmarcar animaciones", &["set-effects false"]);
        assert!(!ui.get_effects());
        ui.set_room_song(RoomSong { id: "s2".into(), title: "Canción tres".into(), ..Default::default() });
        ui.set_room_serial(3);
        wait(20).await;
        assert!(visible(&ui, "Canción tres"), "sin animaciones, la canción nueva se ve al momento");
        expect(&calls, "sin animaciones no suena nada", &[]);
        // La casilla no cierra el menú: sigue abierto para volver a marcarla.
        click(&ui, "Animaciones y sonidos").await;
        expect(&calls, "marcar animaciones", &["set-effects true"]);
        key(&ui, Key::Escape);
        assert!(ui.get_room_open(), "el primer Esc solo cierra el menú");
        key(&ui, Key::Escape);
        assert!(!ui.get_room_open(), "el segundo Esc cierra la sala");

        // Con el teclado: las flechas eligen una funda, Enter abre su sala, Esc suelta la elección.
        key(&ui, Key::RightArrow);
        assert_eq!(ui.get_selected(), 0, "la primera flecha elige la primera funda");
        key(&ui, Key::RightArrow);
        key(&ui, Key::Return);
        assert!(ui.get_room_open() && ui.get_room().id == "PL2", "Enter abre la sala de la elegida");
        key(&ui, Key::Escape);
        key(&ui, Key::RightArrow);
        key(&ui, Key::RightArrow);
        key(&ui, Key::RightArrow);
        assert_eq!(ui.get_selected(), 2, "la última es el hueco «+»");
        key(&ui, Key::Escape);
        assert_eq!(ui.get_selected(), -1);

        // El hueco «+» lleva el cursor al campo del enlace.
        click(&ui, "Añadir una lista").await;
        ui.window().dispatch_event(WindowEvent::KeyPressed { text: "x".into() });
        assert_eq!(ui.get_url_text(), "x", "tras «+» se escribe en el campo del enlace");
        key(&ui, Key::Escape);
        ui.set_url_text("".into());
        expect(&calls, "flechas, Enter y «+»", &[]);

        // Añadir una lista: sin enlace el botón no hace nada.
        click(&ui, "Añadir").await;
        expect(&calls, "Añadir sin enlace", &[]);
        ui.set_url_text("https://music.youtube.com/playlist?list=PLX".into());
        click(&ui, "Añadir").await;
        expect(&calls, "Añadir", &["add https://music.youtube.com/playlist?list=PLX"]);

        // Barra de reproducción.
        for (label, call) in [("Anterior", "prev"), ("Pausa", "play-pause"), ("Siguiente", "next"), ("Detener", "stop")]
        {
            click(&ui, label).await;
            expect(&calls, label, &[call]);
        }

        // Cola: se abre desde la portada/título, un clic salta y la ✕ la cierra.
        click(&ui, "Ver cola").await;
        expect(&calls, "abrir la cola", &["open-queue"]);
        click(&ui, "Tercera").await;
        expect(&calls, "clic en la tercera canción", &["jump 2"]);
        click(&ui, "Cerrar cola").await;
        expect(&calls, "cerrar la cola", &["close-queue"]);
        assert!(!visible(&ui, "Tercera"), "la cola sigue a la vista");

        // Opciones de reproducción: temporizador e igualar volumen.
        click(&ui, "Opciones de reproducción").await;
        assert!(!visible(&ui, "Quitar temporizador"), "sin temporizador no hay nada que quitar");
        click(&ui, "30 min").await;
        expect(&calls, "temporizador 30 min", &["sleep 30"]);
        ui.set_sleep_min(29);
        click(&ui, "Opciones de reproducción").await;
        click(&ui, "Igualar volumen").await;
        expect(&calls, "desmarcar igualar volumen", &["normalize false"]);
        assert!(!ui.get_normalize());
        click(&ui, "Quitar temporizador").await;
        expect(&calls, "quitar temporizador", &["sleep 0"]);
        // El botón de la luna abre las mismas opciones.
        click(&ui, "Temporizador").await;
        click(&ui, "60 min").await;
        expect(&calls, "luna → 60 min", &["sleep 60"]);
        // Un clic en medio del deslizador de la barra pone el volumen a la mitad.
        ui.set_now_volume(80.0);
        click(&ui, "Volumen").await;
        expect(&calls, "deslizador de volumen", &["preview 50", "volume 50"]);
        assert_eq!(ui.get_now_volume(), 50.0);
        // Arrastrar: cada paso suena al momento, antes de soltar; mientras se sostiene, el
        // programa sabe que no debe mover el deslizador.
        {
            let slider = find(&ui, "Volumen");
            let (pos, size) = (slider.absolute_position(), slider.size());
            let at = |fraction: f32| {
                LogicalPosition::new(pos.x + 7.0 + (size.width - 14.0) * fraction, pos.y + size.height / 2.0)
            };
            let w = ui.window();
            w.dispatch_event(WindowEvent::PointerMoved { position: at(0.5) });
            w.dispatch_event(WindowEvent::PointerPressed { position: at(0.5), button: PointerEventButton::Left });
            assert!(ui.get_volume_held());
            w.dispatch_event(WindowEvent::PointerMoved { position: at(0.7) });
            w.dispatch_event(WindowEvent::PointerMoved { position: at(0.9) });
            expect(&calls, "arrastrar el volumen", &["preview 70", "preview 90"]);
            w.dispatch_event(WindowEvent::PointerReleased { position: at(0.9), button: PointerEventButton::Left });
            expect(&calls, "soltar el volumen", &["volume 90"]);
            assert!(!ui.get_volume_held());
        }
        click(&ui, "Opciones de reproducción").await;
        click(&ui, "Igualar volumen").await;
        expect(&calls, "marcar igualar volumen", &["normalize true"]);
        click(&ui, "Opciones de reproducción").await;
        click(&ui, "Ver cola").await;
        expect(&calls, "menú → Ver cola", &["open-queue"]);
        click(&ui, "Cerrar cola").await;
        let _ = std::mem::take(&mut *calls.borrow_mut());

        // Barra de progreso: un clic en medio va a la mitad de la canción.
        click(&ui, "Progreso").await;
        expect(&calls, "clic en la barra de progreso", &["seek 100"]);
        // Hasta que el motor llega, la barra se queda donde se soltó (no vuelve a 0:50 un momento).
        let shown = |ui: &Vestigium| find(ui, "Progreso").accessible_value().unwrap_or_default().to_string();
        assert_eq!(shown(&ui), "1:40", "tras soltar, la barra sigue donde se dejó");
        ui.set_now_position(51.0);
        wait(20).await;
        assert_eq!(shown(&ui), "1:40", "una posición vieja del motor no la devuelve atrás");
        ui.set_now_position(100.0);
        wait(20).await;
        ui.set_now_position(103.0);
        wait(20).await;
        assert_eq!(shown(&ui), "1:43", "cuando el motor llega, la barra vuelve a seguirlo");
        ui.set_now_position(50.0);

        // El botón de la cola de la barra, y Esc para cerrarla.
        click(&ui, "Cola").await;
        expect(&calls, "botón Cola", &["open-queue"]);
        key(&ui, Key::Escape);
        expect(&calls, "Esc cierra la cola", &["close-queue"]);

        // Buscar en la cola: cada letra se la pasa al programa; el espacio escribe en vez de
        // pausar; un clic en un resultado salta a su posición en la cola entera.
        click(&ui, "Cola").await;
        click(&ui, "Buscar por título o artista…").await;
        ui.window().dispatch_event(WindowEvent::KeyPressed { text: "t".into() });
        key(&ui, Key::Space);
        expect(&calls, "escribir en el buscador", &["open-queue", "filter t", "filter t "]);
        ui.set_queue(ModelRc::new(VecModel::from(vec![QueueItem {
            index: 2,
            title: "Tercera".into(),
            ..Default::default()
        }])));
        click(&ui, "Tercera").await;
        expect(&calls, "clic en un resultado", &["jump 2"]);
        key(&ui, Key::Escape);
        expect(&calls, "Esc desde el buscador cierra la cola", &["close-queue"]);

        // Pantalla completa: con su botón, con F11, y Esc para salir.
        assert!(!ui.window().is_fullscreen());
        click(&ui, "Pantalla completa").await;
        assert!(ui.window().is_fullscreen(), "el botón no puso la pantalla completa");
        key(&ui, Key::Escape);
        assert!(!ui.window().is_fullscreen(), "Esc no salió de la pantalla completa");
        key(&ui, Key::F11);
        assert!(ui.window().is_fullscreen(), "F11 no puso la pantalla completa");
        key(&ui, Key::F11);
        assert!(!ui.window().is_fullscreen(), "F11 no salió de la pantalla completa");
        // También con el cursor en el campo del enlace: el campo deja pasar F11.
        click(&ui, "Pega el enlace de una lista…").await;
        key(&ui, Key::F11);
        assert!(ui.window().is_fullscreen(), "F11 no llega desde el campo del enlace");
        key(&ui, Key::F11);

        // Espacio: con el cursor en el campo escribe un espacio; Esc saca el cursor del campo
        // y entonces el espacio pausa y reanuda.
        let _ = std::mem::take(&mut *calls.borrow_mut());
        let before = ui.get_url_text();
        key(&ui, Key::Space);
        expect(&calls, "espacio en el campo", &[]);
        // Se escribe donde quedó el cursor al hacer clic.
        assert_eq!(
            ui.get_url_text().matches(' ').count(),
            before.matches(' ').count() + 1,
            "el espacio no se escribió en el campo"
        );
        key(&ui, Key::Escape);
        key(&ui, Key::Space);
        expect(&calls, "espacio fuera del campo", &["play-pause"]);
        key(&ui, Key::Space);
        expect(&calls, "espacio otra vez", &["play-pause"]);
        // Aleatorio: se enciende y se apaga, y la ventana lo muestra al momento.
        click(&ui, "Aleatorio: no").await;
        expect(&calls, "aleatorio", &["shuffle true"]);
        click(&ui, "Aleatorio: sí").await;
        expect(&calls, "en orden", &["shuffle false"]);

        // Menú ⋮ del encabezado.
        click(&ui, "Menú").await;
        click(&ui, "Borrar caché").await;
        expect(&calls, "Borrar caché", &["clear-cache"]);
        click(&ui, "Menú").await;
        click(&ui, "Borrar todos mis datos…").await;
        expect(&calls, "Borrar todos mis datos", &["purge"]);

        // Desinstalar: el panel muestra los comandos y Copiar los copia.
        click(&ui, "Menú").await;
        click(&ui, "Desinstalar…").await;
        expect(&calls, "Desinstalar…", &["show-uninstall"]);
        click(&ui, "Copiar").await;
        expect(&calls, "Copiar", &["copy vestigium purge --yes && sudo pacman -R vestigium"]);
        assert!(visible(&ui, "¡Copiado!"), "el botón no confirma que copió");
        click(&ui, "Cerrar").await;
        assert!(!ui.get_uninstall_open(), "Cerrar no cerró el panel");

        // «Acerca de»: la cita de la Eneida; se cierra con su botón o con Esc.
        click(&ui, "Menú").await;
        click(&ui, "Acerca de Vestigium").await;
        assert!(visible(&ui, "«Agnosco veteris vestigia flammae»"), "falta la cita en «Acerca de»");
        click(&ui, "Cerrar").await;
        assert!(!ui.get_about_open(), "Cerrar no cerró «Acerca de»");
        click(&ui, "Menú").await;
        click(&ui, "Acerca de Vestigium").await;
        key(&ui, Key::Escape);
        assert!(!ui.get_about_open(), "Esc no cerró «Acerca de»");
    }

    #[test]
    fn clics_en_la_ventana() {
        i_slint_backend_testing::init_integration_test_with_system_time();
        slint::spawn_local(async {
            run_all().await;
            slint::quit_event_loop().unwrap();
        })
        .unwrap();
        slint::run_event_loop().unwrap();
    }
}
