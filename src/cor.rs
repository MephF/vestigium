//! *Cor*: el corazón. El motor que late mientras suena la música (de *cor, cordis* viene
//! *re-cordar*: volver a pasar por el corazón).
//!
//! vestigium: reproductor ultraligero de listas de YouTube Music.
//!
//! mpv (+ yt-dlp) reproduce el audio; este proceso lo controla por IPC y lo publica en D-Bus
//! como reproductor MPRIS, así KDE muestra título, portada y controles.

use serde_json::{Value, json};
use std::process::{ExitCode, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::process::Command;
use tokio::signal::unix::{SignalKind, signal};
use vestigium::nuntius::{self, OBSERVED, PATH, Player, Root, State};
use vestigium::praecursor::Stream;
use vestigium::{
    APP, annales, arbitrium, custos, lustratio, medicus, nexus, ordo, organum, praecursor, praeludium, tabularium,
};

const BUS_NAME: &str =
    if vestigium::OFFICINA { "org.mpris.MediaPlayer2.vestigium_officina" } else { "org.mpris.MediaPlayer2.vestigium" };

const USAGE_TEXT: &str = "\
vestigium · Vestigia manent
Tus listas de YouTube Music como una colección de vinilos: reproductor ultraligero

Uso:
  vestigium toggle <url> [opciones]   Reproduce la lista; si ya suena esa misma, la detiene
  vestigium play   <url> [opciones]   Reproduce la lista (reemplaza lo que esté sonando)
  vestigium stop                      Detiene la reproducción
  vestigium pause                     Pausa / reanuda
  vestigium shuffle [on|off]          Aleatorio o en orden (sin valor: cambia); se recuerda
  vestigium next | prev               Canción siguiente / anterior
  vestigium status                    Muestra qué está sonando
  vestigium queue                     Muestra la cola de canciones
  vestigium jump <n>                  Salta a la canción n de la cola
  vestigium prepare <n>               Deja lista la canción n de la cola, para que suene al saltar
  vestigium seek <momento>            Va a ese momento de la canción: 1:30, 90, +10 o -10
  vestigium volume [<0-100>]          Muestra o cambia el volumen (se recuerda)
  vestigium normalize [on|off]        Iguala el volumen entre canciones (activado por defecto)
  vestigium sleep [<minutos>|off]     Detiene la música dentro de unos minutos
  vestigium log [<n>]                 Muestra los últimos n errores registrados (30 por defecto)
  vestigium doctor                    Comprueba que mpv, yt-dlp y YouTube funcionan

Limpieza:
  vestigium clear-cache               Borra portadas y canciones de arranque y las prepara de nuevo
  vestigium purge [--yes]             Detiene la música y borra todas tus listas y datos
  vestigium uninstall                 Muestra el comando para desinstalar (copiar y pegar)

Listas guardadas (las mismas que ve vestigium-gui):
  vestigium add <url> [--name <texto>]  Guarda una lista (toma nombre y portada de YouTube)
  vestigium list                        Muestra las listas guardadas
  vestigium remove <id>                 Borra una lista guardada
  vestigium warm [<id>]                 Actualiza la lista y prepara su canción de arranque
                                       (todas si no hay id)
  vestigium warm <id> <video>           Prepara esa canción para empezar la lista por ella

Opciones:
  --name <texto>      Nombre de la lista (notificaciones y álbum en el widget)
  --icon <ruta>       Icono para las notificaciones
  --desktop <id>      Archivo .desktop sin extensión (KDE usa su icono para el reproductor)
  --shuffle           Reproducir en aleatorio (por defecto, lo último elegido con `shuffle`)
  --no-shuffle        Reproducir en el orden de la lista
  --start <id>        Empezar por esta canción (ID del video)
  -- <args de mpv>    Argumentos extra para mpv (p. ej. -- --volume=60)
";

/// La ayuda con el nombre de este canal (`vestigium` o `vestigium-officina`).
static USAGE: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| USAGE_TEXT.replace("vestigium", vestigium::ID));

#[derive(Default)]
struct Opts {
    url: String,
    name: String,
    icon: String,
    desktop: String,
    shuffle: bool,
    /// Canción por la que empezar (ID del video).
    start: Option<String>,
    mpv_args: Vec<String>,
}

fn parse_opts(args: &[String]) -> Result<Opts, String> {
    let mut o = Opts { shuffle: arbitrium::load().shuffle, ..Opts::default() };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().cloned().ok_or(format!("falta el valor de {a}"));
        match a.as_str() {
            "--name" => o.name = value()?,
            "--icon" => o.icon = value()?,
            "--desktop" => o.desktop = value()?,
            "--shuffle" => o.shuffle = true,
            "--no-shuffle" => o.shuffle = false,
            "--start" => o.start = Some(value()?),
            "--" => {
                o.mpv_args.extend(it.by_ref().cloned());
                break;
            }
            s if s.starts_with('-') => return Err(format!("opción desconocida: {s}")),
            s if o.url.is_empty() => o.url = s.to_owned(),
            s => return Err(format!("argumento de más: {s}")),
        }
    }
    if o.url.is_empty() {
        return Err("falta la URL de la lista".into());
    }
    if o.name.is_empty() {
        o.name = APP.into();
    }
    if o.icon.is_empty() {
        o.icon = "multimedia-player".into();
    }
    Ok(o)
}

fn notify(icon: &str, title: &str, body: &str) {
    let _ = Command::new("notify-send")
        .args(["-a", APP, "-i", icon, title, body])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
    annales::install_panic_hook();
    tabularium::migrate_legacy();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let paths = custos::paths();
    // Lo que lanza la ventana (sin terminal donde ver los errores) queda en el registro.
    let logged = matches!(args.first().map(String::as_str), Some("play" | "toggle" | "warm"));

    let result = match args.first().map(String::as_str) {
        Some(cmd @ ("play" | "toggle")) => match parse_opts(&args[1..]) {
            Ok(opts) => play(&paths, opts, cmd == "toggle").await,
            Err(e) => Err(format!("{e}\n\n{}", *USAGE)),
        },
        Some("stop") => {
            if !custos::stop(&paths).await {
                println!("No hay nada sonando.");
            }
            Ok(())
        }
        Some(cmd @ ("pause" | "next" | "prev")) => {
            let command = match cmd {
                "pause" => json!(["cycle", "pause"]),
                "next" => json!(["playlist-next"]),
                _ => json!(["playlist-prev"]),
            };
            match custos::connect(&paths).await {
                Some(mpv) => mpv.command(command).await.map(drop),
                None => Err("No hay nada sonando.".into()),
            }
        }
        Some("shuffle") => shuffle(&paths, args.get(1)).await,
        Some("status") => status(&paths).await,
        Some("queue") => print_queue(&paths).await,
        Some("jump") => match args.get(1).and_then(|n| n.parse::<usize>().ok()).filter(|&n| n > 0) {
            Some(n) => match custos::connect(&paths).await {
                Some(mpv) => ordo::request_jump(&mpv, n - 1).await,
                None => Err("No hay nada sonando.".into()),
            },
            None => return fail(&USAGE),
        },
        // La ventana, al pasar el ratón por un disco: que suene al momento si se elige.
        Some("prepare") => match args.get(1).and_then(|n| n.parse::<usize>().ok()).filter(|&n| n > 0) {
            Some(n) => match custos::connect(&paths).await {
                Some(mpv) => ordo::request_prepare(&mpv, n - 1).await,
                None => Err("No hay nada sonando.".into()),
            },
            None => return fail(&USAGE),
        },
        Some("seek") => match args.get(1).and_then(|t| ordo::parse_position(t)) {
            Some((seconds, relative)) => match custos::connect(&paths).await {
                Some(mpv) => {
                    ordo::seek(&mpv, seconds, relative).await.map_err(|_| "Ahora no suena ninguna canción.".into())
                }
                None => Err("No hay nada sonando.".into()),
            },
            None => return fail(&USAGE),
        },
        Some("volume") => volume(&paths, args.get(1)).await,
        Some("normalize") => normalize(&paths, args.get(1)).await,
        Some("sleep") => sleep_timer(&paths, args.get(1)).await,
        Some("add") => {
            let (url, name) = match &args[1..] {
                [url] => (url, None),
                [url, flag, name] if flag == "--name" => (url, Some(name.clone())),
                _ => return fail(&USAGE),
            };
            match tabularium::add(url, name) {
                Ok(p) => {
                    println!("Guardada: {} ({})", p.name, p.id);
                    Ok(())
                }
                Err(_) if !nexus::online().await => Err(NO_CONNECTION.into()),
                Err(e) => Err(e),
            }
        }
        Some("list") => {
            for p in tabularium::load() {
                let count = p.count.map(|c| format!(" — {c} canciones")).unwrap_or_default();
                println!("{}  {}{count}", p.id, p.name);
            }
            Ok(())
        }
        Some("warm") => match &args[1..] {
            // Una canción concreta: la de arranque de esa lista pasa a ser ella.
            [list, video] => praeludium::prepare_song(list, video).await,
            _ => warm_all(args.get(1).cloned()).await,
        },
        Some("clear-cache") => match lustratio::clear_cache() {
            Ok(()) => {
                println!("Caché borrada. Preparando de nuevo portadas y canciones de arranque…");
                warm_all(None).await
            }
            Err(e) => Err(e),
        },
        Some("purge") => match &args[1..] {
            [] => purge(false).await,
            [flag] if flag == "--yes" => purge(true).await,
            _ => return fail(&USAGE),
        },
        Some("uninstall") => {
            uninstall();
            Ok(())
        }
        Some("remove") => match args.get(1) {
            Some(id) => tabularium::remove(id).map(|p| println!("Borrada: {}", p.name)),
            None => return fail(&USAGE),
        },
        Some("log") => {
            let n = match args.get(1).map(|n| n.parse::<usize>()) {
                None => 30,
                Some(Ok(n)) => n,
                Some(Err(_)) => return fail(&USAGE),
            };
            let lines = annales::tail(n);
            if lines.is_empty() {
                println!("Sin errores registrados ({}).", annales::path().display());
            } else {
                println!("{}", lines.join("\n"));
            }
            Ok(())
        }
        Some("doctor") => return if medicus::run().await { ExitCode::SUCCESS } else { ExitCode::FAILURE },
        Some("-h" | "--help" | "help") => {
            print!("{}", *USAGE);
            Ok(())
        }
        _ => Err(USAGE.clone()),
    };

    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if logged && !e.contains(USAGE.as_str()) => {
            annales::error(&e);
            ExitCode::FAILURE
        }
        Err(e) => fail(&e),
    }
}

async fn print_queue(paths: &custos::Paths) -> Result<(), String> {
    let r = custos::running(paths).ok_or("No hay nada sonando.")?;
    let mpv = custos::connect(paths).await.ok_or("No se pudo conectar con mpv")?;
    let saved = tabularium::list_id(&r.url)
        .and_then(|id| tabularium::load().into_iter().find(|p| p.id == id))
        .unwrap_or_default();
    // Sin println!: con `| head` la tubería se cierra antes y println! entraría en pánico.
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    for (i, entry) in ordo::read(&mpv, &saved).await?.iter().enumerate() {
        let mark = if entry.current { "▶" } else { " " };
        let mut line = format!("{mark} {:>3}  {}", i + 1, entry.title);
        if !entry.artist.is_empty() {
            line += &format!(" · {}", entry.artist);
        }
        if entry.duration > 0 {
            line += &format!(" ({})", tabularium::format_duration(entry.duration));
        }
        if writeln!(out, "{line}").is_err() {
            break;
        }
    }
    Ok(())
}

async fn volume(paths: &custos::Paths, value: Option<&String>) -> Result<(), String> {
    let mpv = custos::connect(paths).await;
    let Some(value) = value else {
        let current = match &mpv {
            Some(mpv) => mpv.get("volume").await.ok().and_then(|v| v.as_f64()),
            None => arbitrium::load().volume,
        };
        println!("Volumen: {}", current.map_or("100 (por defecto)".into(), |v| format!("{v:.0}")));
        return Ok(());
    };
    let v: f64 = value.parse().ok().filter(|v| (0.0..=100.0).contains(v)).ok_or("El volumen va de 0 a 100.")?;
    match mpv {
        // El motor lo guarda al ver el cambio.
        Some(mpv) => mpv.command(json!(["set_property", "volume", v.round()])).await.map(drop),
        None => arbitrium::update(|s| s.volume = Some(v.round())).map(drop),
    }
}

async fn normalize(paths: &custos::Paths, value: Option<&String>) -> Result<(), String> {
    let on = match value.map(String::as_str) {
        None => {
            let on = arbitrium::load().normalize;
            println!("Igualar volumen: {}", if on { "activado" } else { "desactivado" });
            return Ok(());
        }
        Some("on") => true,
        Some("off") => false,
        Some(_) => return Err(USAGE.clone()),
    };
    arbitrium::update(|s| s.normalize = on)?;
    if let Some(mpv) = custos::connect(paths).await {
        // Se quita siempre antes de ponerlo, para no duplicarlo. Si no estaba, mpv da error.
        let _ = mpv.command(json!(["af", "remove", arbitrium::NORMALIZE_LABEL])).await;
        if on {
            mpv.command(json!(["af", "add", arbitrium::normalize_af()])).await?;
        }
    }
    Ok(())
}

/// `vestigium shuffle [on|off]`: sin valor, cambia de uno a otro. Se recuerda para la próxima
/// vez y, si algo suena, el motor reordena la cola.
async fn shuffle(paths: &custos::Paths, value: Option<&String>) -> Result<(), String> {
    let mpv = custos::connect(paths).await;
    let now = match &mpv {
        Some(mpv) => mpv.get(ordo::SHUFFLE_PROP).await.ok().and_then(|v| v.as_bool()),
        None => None,
    };
    let on = match value.map(String::as_str) {
        None => !now.unwrap_or(arbitrium::load().shuffle),
        Some("on") => true,
        Some("off") => false,
        Some(_) => return Err(USAGE.clone()),
    };
    arbitrium::update(|s| s.shuffle = on)?;
    if let Some(mpv) = mpv {
        ordo::request_shuffle(&mpv, on).await?;
    }
    println!("{}", if on { "Aleatorio" } else { "En orden" });
    Ok(())
}

/// Reordena la cola de mpv: aleatoria o en el orden de la lista guardada (`list_id`; un enlace
/// sin guardar no tiene orden al que volver).
async fn reorder(mpv: &organum::Mpv, list_id: Option<&str>, shuffle: bool) -> Result<(), String> {
    let list = list_id
        .and_then(|id| tabularium::load().into_iter().find(|p| p.id == id))
        .map(|p| p.entries)
        .unwrap_or_default();
    if !shuffle && list.is_empty() {
        return Ok(());
    }
    let playlist = mpv.get("playlist").await?;
    let names = mpv.get(ordo::IDS_PROP).await.unwrap_or(Value::Null);
    let items = playlist.as_array().map(Vec::as_slice).unwrap_or_default();
    let ids: Vec<Option<String>> =
        items.iter().map(|it| ordo::video_id_of(it["filename"].as_str().unwrap_or_default(), &names)).collect();
    let current = items.iter().position(|it| it["current"].as_bool() == Some(true));
    let plan = ordo::shuffle_plan(&ids, current, &list, shuffle, praeludium::randomizer());
    for (from, to) in ordo::moves(&plan) {
        mpv.command(json!(["playlist-move", from, to])).await?;
    }
    Ok(())
}

async fn sleep_timer(paths: &custos::Paths, value: Option<&String>) -> Result<(), String> {
    let mpv = custos::connect(paths).await.ok_or("No hay nada sonando.")?;
    let minutes = match value.map(String::as_str) {
        None => {
            match ordo::sleep_remaining(&mpv).await {
                Some(secs) => println!("La música se detiene en {} min.", secs.div_ceil(60)),
                None => println!("Sin temporizador."),
            }
            return Ok(());
        }
        Some("off") => None,
        Some(m) => Some(m.parse::<u64>().ok().filter(|&m| (1..=24 * 60).contains(&m)).ok_or(USAGE.as_str())?),
    };
    ordo::set_sleep(&mpv, minutes).await?;
    match minutes {
        Some(m) => println!("La música se detendrá en {m} min."),
        None => println!("Temporizador quitado."),
    }
    Ok(())
}

/// Actualiza las listas (una o todas) y prepara su canción de arranque.
async fn warm_all(only: Option<String>) -> Result<(), String> {
    let ids: Vec<String> = match only {
        Some(id) => vec![id],
        None => tabularium::load().into_iter().map(|p| p.id).collect(),
    };
    let mut errors = Vec::new();
    for id in ids {
        if let Err(e) = praeludium::prepare(&id, true, None).await {
            errors.push(format!("{id}: {e}"));
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(errors.join("\n")) }
}

/// `~/…` en vez de la ruta completa de la carpeta personal.
fn tilde(path: &std::path::Path) -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    match path.strip_prefix(&home) {
        Ok(rest) if !home.is_empty() => format!("~/{}", rest.display()),
        _ => path.display().to_string(),
    }
}

fn print_data_dirs() {
    for (dir, what) in lustratio::data_dirs() {
        let mark = if dir.exists() { "" } else { " (no existe)" };
        println!("  {:<28} {what}{mark}", tilde(&dir));
    }
}

async fn purge(confirmed: bool) -> Result<(), String> {
    if lustratio::existing_dirs().is_empty() {
        println!("No hay datos de {} que borrar.", vestigium::ID);
        return Ok(());
    }
    if !confirmed {
        println!("Se borrarán estas carpetas (tus listas guardadas no se pueden recuperar):");
        print_data_dirs();
        if unsafe { libc::isatty(0) } == 0 {
            return Err(format!("Sin terminal para confirmar: usa {} purge --yes", vestigium::ID));
        }
        print!("\n¿Borrar todo? Escribe «si» para confirmar: ");
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let mut answer = String::new();
        let _ = std::io::stdin().read_line(&mut answer);
        if !matches!(answer.trim().to_lowercase().as_str(), "si" | "sí") {
            println!("Cancelado: no se borró nada.");
            return Ok(());
        }
    }
    custos::stop(&custos::paths()).await;
    let removed = lustratio::purge()?;
    for dir in &removed {
        println!("Borrada: {}", tilde(dir));
    }
    Ok(())
}

fn uninstall() {
    let install = lustratio::detect_install();
    let how = match install {
        lustratio::Install::Pacman => "luego quita el paquete con pacman (pide tu contraseña)",
        lustratio::Install::Manual(_) => "luego borra los archivos del programa",
    };
    println!("Para desinstalar {APP}, copia y pega en una terminal:\n");
    println!("  {}\n", lustratio::uninstall_command(&install));
    println!("Primero detiene la música y borra tus listas y datos; {how}.\n");
    println!("Para quitar solo el programa y conservar tus listas:\n");
    println!("  {}\n", lustratio::uninstall_keep_data_command(&install));
    println!("Carpetas de datos de {}:", vestigium::ID);
    print_data_dirs();
}

fn fail(msg: &str) -> ExitCode {
    eprintln!("{}", msg.trim_end());
    ExitCode::FAILURE
}

async fn status(paths: &custos::Paths) -> Result<(), String> {
    let Some(r) = custos::running(paths) else {
        println!("No hay nada sonando.");
        return Ok(());
    };
    let mpv = custos::connect(paths).await.ok_or("No se pudo conectar con mpv")?;
    let get = |prop| {
        let mpv = mpv.clone();
        async move { mpv.get(prop).await.unwrap_or(Value::Null) }
    };
    let title = get("media-title").await;
    let paused = get("pause").await.as_bool().unwrap_or(false);
    let pos = get("playlist-pos-1").await;
    let count = get("playlist-count").await;
    println!("Lista:   {}", r.url);
    if ordo::offline(&mpv).await {
        println!("Estado:  sin conexión a internet; seguirá sola cuando vuelva");
        return Ok(());
    }
    println!("Canción: {} ({pos}/{count})", title.as_str().unwrap_or("?"));
    if let Some((at, duration)) = ordo::position(&mpv).await {
        let time = |s: f64| tabularium::format_duration(s.max(0.0).round() as u32);
        println!("Tiempo:  {} / {}", time(at), time(duration));
    }
    println!("Estado:  {}", if paused { "en pausa" } else { "sonando" });
    Ok(())
}

/// Cola armada por vestigium para una lista guardada (sin esperar a que mpv la expanda).
struct Queue {
    list_id: String,
    /// Canción de arranque ya resuelta: suena al instante.
    first: Option<Stream>,
    urls: Vec<String>,
}

fn build_queue(opts: &Opts) -> Option<Queue> {
    let list_id = tabularium::list_id(&opts.url)?;
    let saved = tabularium::load().into_iter().find(|p| p.id == list_id)?;
    if saved.entries.is_empty() {
        return None;
    }
    // Las que YouTube no da (Premium, edad, borradas) ni se intentan: serían silencios.
    let unavailable = praecursor::unavailable_songs();
    let mut ids: Vec<String> = saved.entries.into_iter().filter(|id| !unavailable.contains_key(id)).collect();
    if ids.is_empty() {
        return None;
    }
    let mut first = None;
    if opts.shuffle {
        praeludium::shuffle(&mut ids);
    }
    let start = opts.start.as_ref().and_then(|start| ids.iter().position(|id| id == start));
    match start {
        // Empieza por la canción pedida. En orden, después siguen las de detrás en la lista (y al
        // final, las de antes).
        Some(at) if opts.shuffle => {
            let start = ids.remove(at);
            ids.insert(0, start);
        }
        Some(at) => ids.rotate_left(at),
        None => {}
    }
    // La canción de arranque ya resuelta, si es la que toca: la primera (en orden, o la pedida
    // al elegir un disco, que la ventana prepara al pasar el ratón), o cualquiera en aleatorio.
    let usable = |s: &Stream| {
        if opts.shuffle && start.is_none() { ids.contains(&s.info.id) } else { ids.first() == Some(&s.info.id) }
    };
    if praeludium::load(&list_id).is_some_and(|s| usable(&s)) {
        first = praeludium::take(&list_id);
    }
    if let Some(f) = &first {
        ids.retain(|id| *id != f.info.id);
    }
    let urls = ids.iter().map(|id| tabularium::watch_url(id)).collect();
    Some(Queue { list_id, first, urls })
}

async fn play(paths: &custos::Paths, opts: Opts, toggle: bool) -> Result<(), String> {
    if let Some(r) = custos::running(paths) {
        custos::stop(paths).await;
        if toggle
            && tabularium::list_id(&r.url).or(Some(r.url.clone()))
                == tabularium::list_id(&opts.url).or(Some(opts.url.clone()))
        {
            notify(&opts.icon, &opts.name, "Detenido");
            return Ok(());
        }
    }
    // Sin internet, cada canción fallaría al instante. Se espera un poco por si la conexión está
    // volviendo (p. ej. al despertar el portátil, la wifi tarda unos segundos).
    if !nexus::online().await {
        eprintln!("{}: sin conexión a internet; esperando hasta {} s…", vestigium::ID, START_WAIT.as_secs());
        if !nexus::wait_online(START_WAIT).await {
            notify("dialog-error", &opts.name, NO_CONNECTION);
            return Err(NO_CONNECTION.into());
        }
    }
    let queue = build_queue(&opts);

    let _ = std::fs::remove_file(&paths.socket);
    let mut cmd = Command::new("mpv");
    cmd.args([
        "--no-video",
        "--no-terminal",
        "--force-window=no",
        "--audio-display=no",
        // No cargar scripts de /etc/mpv/scripts (p. ej. mpv-mpris): el MPRIS lo pone vestigium.
        "--load-scripts=no",
        "--ytdl-format=bestaudio",
        "--loop-playlist=inf",
        // Pasar a otra canción (siguiente, anterior, elegirla) la pone a sonar aunque hubiera
        // una pausa: nadie cambia de canción para dejarla en silencio.
        "--reset-on-next-file=pause",
        // Caché pequeña: por defecto mpv guarda hasta 150 MiB del stream en RAM. 4 MiB son ~4 min
        // de audio (de sobra: googlevideo sirve a varios MB/s) y 1 MiB permite retroceder ~1 min.
        "--demuxer-max-bytes=4MiB",
        "--demuxer-max-back-bytes=1MiB",
    ])
    .args(organum::lean_options().await)
    // Pocas zonas de memoria de glibc: evita que mpv acumule RAM sin devolverla tras muchas
    // horas (por defecto crea hasta 8 por núcleo, una por hilo que reserva memoria).
    .env("MALLOC_ARENA_MAX", "2")
    .arg(format!("--input-ipc-server={}", paths.socket.display()))
    // Volumen recordado e igualar volumen; los argumentos del usuario van después y mandan.
    .args(arbitrium::mpv_args(&arbitrium::load()))
    .args(&opts.mpv_args);
    if queue.is_some() {
        // mpv arranca vacío; vestigium le pasa la cola por IPC. Sale cuando la cola termina.
        cmd.arg("--idle=once");
    } else {
        // Enlace no guardado: mpv expande la lista con yt-dlp (más lento).
        cmd.arg("--idle=no").args(opts.shuffle.then_some("--shuffle")).arg("--").arg(&opts.url);
    }
    cmd.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).kill_on_drop(true);
    // Si vestigium muere de golpe, el kernel también termina mpv.
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
    let mut child = cmd.spawn().map_err(|e| format!("No se pudo iniciar mpv: {e}"))?;
    custos::write_info(paths, &opts.url).map_err(|e| e.to_string())?;

    let outcome = run_bridge(paths, &opts, queue, &mut child).await;

    let _ = child.start_kill();
    let _ = tokio::time::timeout(Duration::from_secs(3), child.wait()).await;
    custos::clear(paths);
    outcome
}

/// Mensaje cuando no hay internet.
const NO_CONNECTION: &str = "Sin conexión a internet. Conéctate y vuelve a intentarlo.";
/// Cuánto espera `play` a que vuelva la conexión antes de rendirse.
const START_WAIT: Duration = Duration::from_secs(20);

/// Canciones que fallaron seguidas y si el motor está esperando a que vuelva internet.
#[derive(Clone, Default)]
struct Offline {
    /// Entradas de la cola que no se pudieron abrir desde la última que sonó, en orden.
    failed: Arc<Mutex<Vec<i64>>>,
    waiting: Arc<AtomicBool>,
}

/// Sin internet: detiene la cola (sin vaciarla) para que mpv no recorra la lista entera fallando,
/// espera a que vuelva la conexión y sigue desde la primera canción que falló.
async fn wait_for_network(
    mpv: &organum::Mpv,
    iface: &zbus::object_server::InterfaceRef<Player>,
    prefetcher: &praecursor::Prefetcher,
    offline: &Offline,
    icon: &str,
    name: &str,
) -> Result<(), String> {
    let resume = offline.failed.lock().unwrap().first().copied();
    // Con idle=yes, mpv sigue abierto aunque se detenga la cola (con idle=once saldría).
    mpv.command(json!(["set_property", "idle", "yes"])).await?;
    mpv.command(json!(["stop", "keep-playlist"])).await?;
    mpv.command(json!(["set_property", ordo::OFFLINE_PROP, true])).await?;
    annales::error("sin conexión a internet: la música espera a que vuelva");
    notify(icon, name, "Sin conexión a internet. La música seguirá sola cuando vuelva.");
    while !nexus::online().await {
        tokio::time::sleep(nexus::RETRY).await;
    }
    let playlist = mpv.get("playlist").await?;
    let index = resume
        .and_then(|id| playlist.as_array()?.iter().position(|it| it["id"].as_i64() == Some(id)))
        .unwrap_or(0) as i64;
    mpv.command(json!(["set_property", ordo::OFFLINE_PROP, false])).await?;
    offline.failed.lock().unwrap().clear();
    annales::error("conexión recuperada: sigue la música");
    notify(icon, name, "Conexión recuperada: sigue la música.");
    // Como un salto desde la cola: si la URL caducó mientras tanto, se pide otra. idle=once se
    // restaura después: puesto con la cola detenida, mpv podría salir antes de retomarla.
    let jumped = prefetcher.jump(mpv, iface, index).await;
    mpv.command(json!(["set_property", "idle", "once"])).await?;
    jumped
}

async fn run_bridge(
    paths: &custos::Paths,
    opts: &Opts,
    queue: Option<Queue>,
    child: &mut tokio::process::Child,
) -> Result<(), String> {
    // mpv crea el socket al arrancar; se espera hasta 10 s.
    let mut tries = 0;
    let (mpv, mut events) = loop {
        match organum::Mpv::connect(&paths.socket).await {
            Ok(conn) => break conn,
            Err(e) => {
                if let Ok(Some(status)) = child.try_wait() {
                    return Err(format!("mpv terminó al arrancar ({status})"));
                }
                tries += 1;
                if tries > 100 {
                    return Err(format!("No se pudo conectar con mpv: {e}"));
                }
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
        }
    };

    for (i, prop) in OBSERVED.iter().enumerate() {
        mpv.observe(i as u64 + 1, prop).await?;
    }
    // Peticiones de la ventana o de la terminal (saltar a una canción, temporizador).
    let base = OBSERVED.len() as u64;
    mpv.observe(base + 1, ordo::JUMP_PROP).await?;
    mpv.observe(base + 2, ordo::SLEEP_PROP).await?;
    // Aleatorio o en orden: se anuncia el de ahora y se observa por si lo cambian.
    mpv.command(json!(["set_property", ordo::SHUFFLE_PROP, opts.shuffle])).await?;
    mpv.observe(base + 3, ordo::SHUFFLE_PROP).await?;
    mpv.observe(base + 4, ordo::PREPARE_PROP).await?;
    // Los errores de mpv (no puede abrir una URL, falla yt-dlp dentro de mpv…) van al registro.
    mpv.command(json!(["request_log_messages", "error"])).await?;

    let root = Root { mpv: mpv.clone(), identity: opts.name.clone(), desktop_entry: opts.desktop.clone() };
    let player = Player {
        mpv: mpv.clone(),
        state: State { shuffle: opts.shuffle, volume: 1.0, ..State::default() },
        playlist_name: if opts.name == APP { String::new() } else { opts.name.clone() },
    };
    let conn = zbus::connection::Builder::session()
        .and_then(|b| b.serve_at(PATH, root))
        .and_then(|b| b.serve_at(PATH, player))
        .map_err(|e| e.to_string())?
        .build()
        .await
        .map_err(|e| format!("No se pudo conectar a D-Bus: {e}"))?;
    if conn.request_name(BUS_NAME).await.is_err() {
        let fallback = format!("{BUS_NAME}.instance{}", std::process::id());
        conn.request_name(fallback).await.map_err(|e| e.to_string())?;
    }
    let iface = conn.object_server().interface::<_, Player>(PATH).await.map_err(|e| e.to_string())?;

    let list_id = queue.as_ref().map(|q| q.list_id.clone());
    let mut first_id = None;
    if let Some(mut q) = queue {
        // Sin canción de arranque preparada: la primera la resuelve vestigium (~2 s con el cliente
        // sin anuncios) en vez de mpv (~9 s). Si falla, mpv lo intenta a su manera.
        if q.first.is_none() && !q.urls.is_empty() {
            match praecursor::resolve_now(&q.urls[0]).await {
                Ok(stream) => {
                    q.urls.remove(0);
                    q.first = Some(stream);
                }
                Err(e) => annales::error(&format!("primera canción: {}", e.message)),
            }
        }
        if let Some(first) = q.first {
            first_id = Some(first.info.id.clone());
            let options = first.file_options();
            first.wait_ready().await; // solo espera si se preparó hace menos de 3 s
            iface.get_mut().await.state.resolved.insert(first.direct_url.clone(), first.info);
            nuntius::publish_ids(&mpv, &iface).await;
            mpv.command(json!(["loadfile", first.direct_url, "append-play", -1, options])).await?;
        }
        for (i, url) in q.urls.iter().enumerate() {
            let flag = if i == 0 && first_id.is_none() { "append-play" } else { "append" };
            mpv.command(json!(["loadfile", url, flag])).await?;
        }
    }

    notify(&opts.icon, &opts.name, if opts.shuffle { "Reproduciendo en aleatorio" } else { "Reproduciendo" });

    let mut sigterm = signal(SignalKind::terminate()).map_err(|e| e.to_string())?;
    let mut sigint = signal(SignalKind::interrupt()).map_err(|e| e.to_string())?;
    let prefetcher = praecursor::Prefetcher::default();
    // Si mpv sale sin haber cargado ninguna canción, la lista no existe o es privada.
    let mut loaded = false;
    // Detenido a propósito (señal o temporizador): no es un error aunque no sonara nada.
    let mut stopped = false;
    let mut sleep_at: Option<tokio::time::Instant> = None;
    let mut saved_volume = arbitrium::load().volume;
    // Hasta que suena la primera canción no se lanza nada más con yt-dlp: competiría con ella.
    let mut started = false;
    let offline = Offline::default();
    let mut shuffled = opts.shuffle;
    // Mientras se reordena la cola, cada `playlist-move` cambia la posición: no se precarga hasta
    // terminar.
    let reordering = Arc::new(AtomicBool::new(false));
    loop {
        tokio::select! {
            ev = events.recv() => match ev {
                None | Some(organum::Event::Shutdown) => break,
                // Los de `ipc_N` son clientes (la ventana, la terminal) que se desconectaron: no son fallos.
                Some(organum::Event::Log { prefix, .. }) if prefix.starts_with("ipc") => {}
                Some(organum::Event::Log { prefix, level, text }) => annales::error(&format!("mpv [{prefix}] {level}: {text}")),
                // Una canción que no se pudo abrir. Sin internet, se espera a que vuelva; con
                // internet, si era una precargada, se pide otra URL y se vuelve a ella.
                Some(organum::Event::LoadFailed { entry_id }) => {
                    offline.failed.lock().unwrap().push(entry_id);
                    let (mpv, iface, prefetcher, offline) = (mpv.clone(), iface.clone(), prefetcher.clone(), offline.clone());
                    let (icon, name) = (opts.icon.clone(), opts.name.clone());
                    tokio::spawn(async move {
                        if offline.waiting.load(Ordering::SeqCst) {
                            return;
                        }
                        if !nexus::online().await {
                            if !offline.waiting.swap(true, Ordering::SeqCst) {
                                if let Err(e) = wait_for_network(&mpv, &iface, &prefetcher, &offline, &icon, &name).await {
                                    annales::error(&format!("esperar la conexión: {e}"));
                                }
                                offline.waiting.store(false, Ordering::SeqCst);
                            }
                            return;
                        }
                        if let Err(e) = prefetcher.recover(&mpv, &iface, entry_id).await {
                            annales::error(&format!("recuperar canción: {e}"));
                        }
                    });
                }
                Some(ev) => {
                    // Precargar la siguiente al cambiar de canción, al expandirse la lista y al
                    // reanudar (tras una pausa larga la URL precargada puede estar por caducar).
                    let mut wants_prefetch = false;
                    // Algo suena: los fallos anteriores ya no cuentan.
                    if matches!(ev, organum::Event::PlaybackRestart) && !offline.waiting.load(Ordering::SeqCst) {
                        offline.failed.lock().unwrap().clear();
                    }
                    if matches!(ev, organum::Event::PlaybackRestart) && !started {
                        started = true;
                        wants_prefetch = true;
                        // Releer la lista de YouTube, ajustar la cola en vivo (canciones añadidas o
                        // quitadas) y preparar la canción de arranque de la próxima vez.
                        if let Some(id) = list_id.clone() {
                            let exclude = first_id.clone();
                            let (mpv, iface, prefetcher) = (mpv.clone(), iface.clone(), prefetcher.clone());
                            tokio::spawn(async move {
                                let list = id.clone();
                                match tokio::task::spawn_blocking(move || tabularium::refresh(&list)).await {
                                    Ok(Ok(p)) => match prefetcher.sync_queue(&mpv, &iface, &p.entries).await {
                                        Ok((0, 0)) => {}
                                        Ok((added, removed)) => eprintln!("vestigium: cola actualizada: +{added} −{removed}"),
                                        Err(e) => annales::error(&format!("actualizar cola: {e}")),
                                    },
                                    Ok(Err(e)) => annales::error(&format!("releer la lista: {e}")),
                                    Err(e) => annales::error(&format!("releer la lista: {e}")),
                                }
                                if let Err(e) = praeludium::prepare(&id, false, exclude.as_deref()).await {
                                    annales::error(&format!("canción de arranque: {e}"));
                                }
                            });
                        }
                    }
                    if let organum::Event::PropertyChange { name, data } = &ev {
                        match name.as_str() {
                            ordo::JUMP_PROP => {
                                if let Some(index) = ordo::parse_jump(data) {
                                    let (mpv, iface, prefetcher) = (mpv.clone(), iface.clone(), prefetcher.clone());
                                    tokio::spawn(async move {
                                        if let Err(e) = prefetcher.jump(&mpv, &iface, index).await {
                                            annales::error(&format!("saltar: {e}"));
                                        }
                                    });
                                }
                                continue;
                            }
                            ordo::PREPARE_PROP => {
                                if let Some(index) = ordo::parse_jump(data) {
                                    let (mpv, iface, prefetcher) = (mpv.clone(), iface.clone(), prefetcher.clone());
                                    tokio::spawn(async move {
                                        if let Err(e) = prefetcher.prepare(&mpv, &iface, index).await {
                                            annales::error(&format!("preparar: {e}"));
                                        }
                                    });
                                }
                                continue;
                            }
                            ordo::SHUFFLE_PROP => {
                                if let Some(on) = data.as_bool().filter(|&on| on != shuffled) {
                                    shuffled = on;
                                    if let Err(e) = arbitrium::update(|s| s.shuffle = on) {
                                        annales::error(&format!("guardar aleatorio: {e}"));
                                    }
                                    {
                                        let mut player = iface.get_mut().await;
                                        player.state.shuffle = on;
                                        let _ = player.shuffle_changed(iface.signal_emitter()).await;
                                    }
                                    let (mpv, iface, prefetcher, busy) =
                                        (mpv.clone(), iface.clone(), prefetcher.clone(), reordering.clone());
                                    let list = list_id.clone();
                                    busy.store(true, Ordering::SeqCst);
                                    tokio::spawn(async move {
                                        if let Err(e) = reorder(&mpv, list.as_deref(), on).await {
                                            annales::error(&format!("reordenar la cola: {e}"));
                                        }
                                        busy.store(false, Ordering::SeqCst);
                                        // Lo que viene ahora es otra canción: se precarga.
                                        prefetcher.spawn(mpv, iface);
                                    });
                                }
                                continue;
                            }
                            ordo::SLEEP_PROP => {
                                let now = praecursor::now();
                                sleep_at = data.as_u64().filter(|&at| at > now).map(|at| {
                                    tokio::time::Instant::now() + Duration::from_secs(at - now)
                                });
                                continue;
                            }
                            // Se recuerda el volumen para la próxima sesión.
                            "volume" => {
                                let volume = data.as_f64().map(f64::round);
                                if volume.is_some() && volume != saved_volume {
                                    match arbitrium::update(|s| s.volume = volume) {
                                        Ok(_) => saved_volume = volume,
                                        Err(e) => annales::error(&format!("guardar el volumen: {e}")),
                                    }
                                }
                            }
                            _ => {}
                        }
                        loaded |= name == "path" && data.as_str().is_some_and(|p| p.contains("v=") || p.contains("googlevideo"));
                        wants_prefetch = matches!(name.as_str(), "playlist-pos" | "playlist-count")
                            || (name == "pause" && data == &json!(false));
                    }
                    if let Err(e) = nuntius::handle_event(&iface, &mpv, ev).await {
                        annales::error(&format!("error de D-Bus: {e}"));
                    }
                    if wants_prefetch && started && !reordering.load(Ordering::SeqCst) {
                        prefetcher.spawn(mpv.clone(), iface.clone());
                    }
                }
            },
            _ = child.wait() => break,
            _ = sigterm.recv() => { stopped = true; let _ = mpv.command(json!(["quit"])).await; }
            _ = sigint.recv() => { stopped = true; let _ = mpv.command(json!(["quit"])).await; }
            _ = async {
                match sleep_at {
                    Some(at) => tokio::time::sleep_until(at).await,
                    None => std::future::pending().await,
                }
            } => {
                sleep_at = None;
                stopped = true;
                notify(&opts.icon, &opts.name, "Temporizador: música detenida");
                let _ = mpv.command(json!(["quit"])).await;
            }
        }
    }
    if !loaded && !stopped {
        let msg =
            "No se pudo cargar la lista. Revisa que el enlace esté completo y que la lista sea pública o no listada.";
        notify("dialog-error", &opts.name, msg);
        return Err(msg.into());
    }
    Ok(())
}
