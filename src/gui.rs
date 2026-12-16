//! ytm-lite-gui: ventana para guardar listas (pegando el enlace) y reproducirlas.
//!
//! La reproducción la hace el motor `ytm-lite` en un proceso aparte, así que la música
//! sigue al cerrar la ventana y la ventana no gasta nada mientras está cerrada.

slint::include_modules!();

use slint::{ComponentHandle, Image, ModelRc, SharedString, VecModel};
use std::ffi::OsStr;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;
use ytm_lite::store::{self, Playlist};
use ytm_lite::{cleanup, doctor, instance, log};

/// Nombre del .desktop de la ventana: KDE lo usa como icono del reproductor en el widget.
const DESKTOP_ID: &str = "ytm-lite-gui";

fn engine_path() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| Some(exe.parent()?.join("ytm-lite")))
        .filter(|p| p.exists())
        .unwrap_or_else(|| "ytm-lite".into())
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
        Err(e) => log::error(&format!("no se pudo lanzar ytm-lite: {e}")),
    }
}

/// Ejecuta el motor y espera a que termine. El error es su última línea de stderr.
fn engine_output(args: &[&str]) -> Result<(), String> {
    let out = Command::new(engine_path())
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("No se pudo ejecutar ytm-lite: {e}"))?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    Err(stderr.lines().rfind(|l| !l.trim().is_empty()).unwrap_or("ytm-lite falló").trim().to_owned())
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
    ui: &AppWindow,
    work: impl FnOnce() -> T + Send + 'static,
    done: impl FnOnce(&AppWindow, T) + Send + 'static,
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

fn show(ui: &AppWindow, message: &str, is_error: bool) {
    ui.set_message(message.into());
    ui.set_message_is_error(is_error);
}

fn to_item(p: &Playlist, playing_id: &str) -> PlaylistItem {
    let cover = p.cover().and_then(|path| Image::load_from_path(&path).ok());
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

fn refresh(ui: &AppWindow) {
    let playing = ui.get_now_id();
    let items: Vec<PlaylistItem> = store::load().iter().map(|p| to_item(p, &playing)).collect();
    ui.set_playlists(ModelRc::new(VecModel::from(items)));
}

fn find(id: &str) -> Option<Playlist> {
    store::load().into_iter().find(|p| p.id == id)
}

/// Estado del motor, consultado cada segundo en un hilo aparte.
struct NowPlaying {
    list_id: String,
    title: String,
    paused: bool,
}

async fn query(paths: &instance::Paths) -> Option<NowPlaying> {
    let running = instance::running(paths)?;
    let mpv = instance::connect(paths).await?;
    let title = mpv.get("media-title").await.ok();
    let paused = mpv.get("pause").await.ok().and_then(|v| v.as_bool()).unwrap_or(false);
    Some(NowPlaying {
        list_id: store::list_id(&running.url).unwrap_or_default(),
        title: title
            .as_ref()
            .and_then(|t| t.as_str())
            .filter(|t| !t.starts_with("http"))
            .unwrap_or("Cargando…")
            .to_owned(),
        paused,
    })
}

thread_local! {
    /// Última modificación vista de playlists.json (el motor lo reescribe al releer las listas).
    static STORE_MTIME: std::cell::Cell<Option<std::time::SystemTime>> = const { std::cell::Cell::new(None) };
}

fn store_changed() -> bool {
    let mtime = std::fs::metadata(store::config_file()).and_then(|m| m.modified()).ok();
    STORE_MTIME.with(|seen| seen.replace(mtime) != mtime)
}

fn apply(ui: &AppWindow, now: Option<NowPlaying>) {
    ui.set_now_active(now.is_some());
    let id = now.as_ref().map(|n| n.list_id.clone()).unwrap_or_default();
    if let Some(n) = now {
        ui.set_now_title(n.title.into());
        ui.set_now_paused(n.paused);
    }
    let changed = store_changed();
    if ui.get_now_id().as_str() != id || changed {
        let name = find(&id).map(|p| p.name).unwrap_or_default();
        ui.set_now_list(name.into());
        ui.set_now_id(id.into());
        refresh(ui);
    }
}

fn watch_engine(ui: &AppWindow) {
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build();
        let Ok(runtime) = runtime else { return };
        let paths = instance::paths();
        runtime.block_on(async move {
            loop {
                let now = query(&paths).await;
                let weak = weak.clone();
                let sent = slint::invoke_from_event_loop(move || {
                    if let Some(ui) = weak.upgrade() {
                        apply(&ui, now);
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

fn main() -> Result<(), slint::PlatformError> {
    log::install_panic_hook();
    let ui = AppWindow::new()?;
    // Igual que el nombre del .desktop: así KDE muestra el icono de la app en la ventana y la barra.
    slint::set_xdg_app_id(DESKTOP_ID)?;
    refresh(&ui);
    watch_engine(&ui);
    // Las canciones de arranque caducan a las ~6 h: al abrir la ventana se renuevan en segundo
    // plano, para que ▶ suene al instante.
    run_engine(["warm"]);
    // Un yt-dlp viejo es la causa más común de que nada suene: se avisa al abrir. No pisa un
    // mensaje que haya aparecido mientras tanto (p. ej. al añadir una lista).
    background(&ui, doctor::ytdlp_warning, |ui, warning| {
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
            if store::list_id(&url).is_none() {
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
                move || store::add(&url, None),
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
                    match store::update(&id, |p| p.name = name) {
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
                    store::import_image(&id_work, file.as_ref()).map(Some)
                },
                move |ui, result| match result {
                    Ok(None) => {}
                    Ok(Some(path)) => match store::update(&id, |p| p.icon = Some(path)) {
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
            let _ = std::fs::remove_file(store::icon_path(&id));
            match store::update(&id, |p| p.icon = None) {
                Ok(()) => refresh(&ui),
                Err(e) => show(&ui, &e, true),
            }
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
                    match store::remove(&id) {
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
            let install = cleanup::detect_install();
            ui.set_uninstall_pacman(matches!(install, cleanup::Install::Pacman));
            ui.set_uninstall_command(cleanup::uninstall_command(&install).into());
            ui.set_uninstall_keep_command(cleanup::uninstall_keep_data_command(&install).into());
            ui.set_uninstall_open(true);
        }
    });

    ui.on_copy_text(|text| copy_to_clipboard(&text));

    ui.on_prev(|| run_engine(["prev"]));
    ui.on_next(|| run_engine(["next"]));
    ui.on_play_pause(|| run_engine(["pause"]));
    ui.on_stop(|| run_engine(["stop"]));

    ui.run()
}
