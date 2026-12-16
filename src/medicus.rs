//! *Medicus*: el médico. Diagnostica qué falla.
//!
//! `vestigium doctor`: comprueba que todo lo que necesita vestigium está instalado y funciona.
//!
//! La ventana usa [`ytdlp_warning`] para avisar cuando yt-dlp lleva mucho sin actualizarse:
//! YouTube cambia a menudo y un yt-dlp viejo es la causa más común de que nada suene.

use crate::praecursor::{self, CLIENTS};
use crate::{annales, organum, tabularium};
use std::process::{Command, Stdio};
use std::time::Instant;

/// Días a partir de los cuales se avisa de que yt-dlp está desactualizado.
pub const YTDLP_MAX_AGE_DAYS: i64 = 30;

/// Video de prueba si no hay listas guardadas («Me at the zoo»: el primero de YouTube).
const TEST_VIDEO: &str = "jNQXAC9IVRw";

/// Primera línea de `programa <args>`, si el programa existe y termina bien.
fn first_line(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).stdin(Stdio::null()).stderr(Stdio::null()).output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    out.status.success().then(|| text.lines().next().unwrap_or_default().trim().to_owned())
}

/// El número de versión dentro de una línea como `mpv v0.42.0 Copyright…` o `ffmpeg version n8.0 …`.
pub fn version_token(line: &str) -> Option<&str> {
    line.split_whitespace()
        .map(|t| t.trim_start_matches(['v', 'n']))
        .find(|t| t.starts_with(|c: char| c.is_ascii_digit()))
}

pub fn ytdlp_version() -> Option<String> {
    first_line("yt-dlp", &["--version"])
}

/// Días desde 1970-01-01 de una fecha del calendario gregoriano (algoritmo de H. Hinnant).
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

pub fn today() -> i64 {
    (praecursor::now() / 86_400) as i64
}

/// Antigüedad en días de una versión de yt-dlp (`2026.12.12`, `2026.12.12.1`, nightly
/// `2026.12.12.233604`…), que es su fecha de publicación.
pub fn ytdlp_age_days(version: &str, today: i64) -> Option<i64> {
    let mut parts = version.trim().split('.').map(|p| p.parse::<i64>().ok());
    let (year, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    if !(2000..3000).contains(&year) || !(1..=12).contains(&month) || !(1..=31).contains(&day) {
        return None;
    }
    Some((today - days_from_civil(year, month, day)).max(0))
}

/// Aviso para la ventana si yt-dlp falta o está desactualizado. Tarda ~0,3 s (arranca Python).
pub fn ytdlp_warning() -> Option<String> {
    let Some(version) = ytdlp_version() else {
        return Some("No se encontró yt-dlp: sin él no suena nada. Instálalo: sudo pacman -S yt-dlp".into());
    };
    let age = ytdlp_age_days(&version, today())?;
    (age > YTDLP_MAX_AGE_DAYS)
        .then(|| format!("yt-dlp tiene {age} días. Si algo falla, actualízalo: sudo pacman -Syu yt-dlp"))
}

#[derive(Clone, Copy, PartialEq)]
enum Level {
    Ok,
    Warn,
    Fail,
}

struct Report {
    worst: Level,
}

impl Report {
    fn line(&mut self, level: Level, what: &str, detail: &str) {
        let mark = match level {
            Level::Ok => "✓",
            Level::Warn => "!",
            Level::Fail => "✗",
        };
        println!("{mark} {what}: {detail}");
        if level == Level::Fail || (level == Level::Warn && self.worst == Level::Ok) {
            self.worst = level;
        }
    }

    /// Un programa externo: falta → `missing` (falla o aviso, según lo imprescindible que sea).
    fn program(&mut self, name: &str, args: &[&str], missing: Level, role: &str) -> Option<String> {
        match first_line(name, args) {
            Some(line) => {
                let version = version_token(&line).unwrap_or("instalado").to_owned();
                self.line(Level::Ok, name, &format!("{version} — {role}"));
                Some(version)
            }
            None => {
                self.line(missing, name, &format!("no encontrado — {role}"));
                None
            }
        }
    }
}

/// Pide a YouTube un trozo de la URL de audio, como haría mpv. Devuelve el código HTTP.
fn http_status(url: &str, user_agent: Option<&str>) -> Option<u16> {
    let mut cmd = Command::new("curl");
    cmd.args(["-s", "-o", "/dev/null", "-w", "%{http_code}", "-r", "0-1023", "-m", "15"]);
    if let Some(ua) = user_agent {
        cmd.args(["-A", ua]);
    }
    let out = cmd.arg(url).stdin(Stdio::null()).output().ok()?;
    String::from_utf8_lossy(&out.stdout).trim().parse().ok()
}

/// Prueba un cliente de YouTube de punta a punta: yt-dlp da la URL y googlevideo la sirve.
async fn check_client(r: &mut Report, client: Option<&str>, video: &str, missing: Level) -> bool {
    let name = format!("cliente {}", client.unwrap_or("por defecto de yt-dlp"));
    let start = Instant::now();
    let stream = match praecursor::resolve_with(&tabularium::watch_url(video), client).await {
        Ok(stream) => stream,
        Err(e) => {
            r.line(missing, &name, &e.message);
            return false;
        }
    };
    let secs = start.elapsed().as_secs_f64();
    let wait = stream.ready_at_ms.saturating_sub(praecursor::now() * 1000) as f64 / 1000.0;
    stream.wait_ready().await;
    let ad = if wait > 0.5 { format!(", espera {wait:.0} s de anuncio") } else { ", sin anuncio".into() };
    match http_status(&stream.direct_url, stream.user_agent.as_deref()) {
        Some(code @ (200 | 206)) => {
            let secs = format!("{secs:.1}").replace('.', ",");
            // A veces YouTube da una URL que solo sirve el primer ~1 MB (ver praecursor::serves_whole).
            let partial = praecursor::serves_whole(&stream).await == Some(false);
            let whole = if partial {
                "pero solo el principio de esta URL (pasa a veces; vestigium pide otra)"
            } else {
                "entera"
            };
            r.line(Level::Ok, &name, &format!("URL en {secs} s{ad}; YouTube la sirve {whole} (HTTP {code})"));
            true
        }
        Some(code) => {
            r.line(missing, &name, &format!("yt-dlp da la URL, pero YouTube responde HTTP {code}"));
            false
        }
        None => {
            r.line(missing, &name, "no se pudo pedir la URL de audio (¿falta curl o no hay conexión?)");
            false
        }
    }
}

/// Imprime el diagnóstico. Devuelve `false` si algo imprescindible falla.
pub async fn run() -> bool {
    let mut r = Report { worst: Level::Ok };

    println!("Programas");
    let mpv_found = r.program("mpv", &["--version"], Level::Fail, "reproduce el audio").is_some();
    let ytdlp = r.program("yt-dlp", &["--version"], Level::Fail, "obtiene el audio de YouTube");
    r.program("deno", &["--version"], Level::Warn, "yt-dlp lo usa para descifrar las URL de YouTube");
    r.program("curl", &["--version"], Level::Warn, "descarga portadas; doctor lo usa para probar el audio");
    r.program("ffmpeg", &["-version"], Level::Warn, "recorta las imágenes personalizadas");
    r.program("notify-send", &["--version"], Level::Warn, "notificaciones");
    r.program("kdialog", &["--version"], Level::Warn, "diálogos de la ventana");

    println!("\nEstado");
    if let Some(version) = &ytdlp {
        match ytdlp_age_days(version, today()) {
            Some(age) if age > YTDLP_MAX_AGE_DAYS => r.line(
                Level::Warn,
                "yt-dlp",
                &format!("tiene {age} días; actualízalo (sudo pacman -Syu yt-dlp): YouTube cambia a menudo"),
            ),
            Some(age) => r.line(Level::Ok, "yt-dlp", &format!("al día (publicado hace {age} días)")),
            None => r.line(Level::Warn, "yt-dlp", &format!("versión «{version}» sin fecha reconocible")),
        }
    }
    if mpv_found {
        let unknown = organum::unknown_lean_options().await;
        if unknown.is_empty() {
            r.line(Level::Ok, "opciones de mpv", "las reconoce todas");
        } else {
            r.line(
                Level::Warn,
                "opciones de mpv",
                &format!(
                    "esta versión no reconoce {}; sigue sonando, pero mpv usa algo más de RAM",
                    unknown.join(", ")
                ),
            );
        }
    }
    match zbus::Connection::session().await {
        Ok(_) => r.line(Level::Ok, "D-Bus", "sesión disponible (controles en el escritorio)"),
        Err(e) => r.line(Level::Warn, "D-Bus", &format!("sin sesión ({e}): no habrá widget ni teclas multimedia")),
    }

    if ytdlp.is_some() {
        let video = tabularium::load().into_iter().find_map(|p| p.entries.into_iter().next());
        let video = video.as_deref().unwrap_or(TEST_VIDEO);
        println!("\nYouTube (video {video})");
        // Si el primer cliente falla se usa el siguiente: solo es grave si fallan todos.
        let mut works = false;
        for (i, client) in CLIENTS.iter().enumerate() {
            let last = i + 1 == CLIENTS.len();
            let missing = if last && !works { Level::Fail } else { Level::Warn };
            works |= check_client(&mut r, *client, video, missing).await;
            if works {
                break;
            }
        }
    }

    let errors = annales::tail(usize::MAX);
    println!("\nRegistro: {}", annales::path().display());
    let today = &annales::timestamp()[..10];
    let recent = errors.iter().filter(|l| l.starts_with(today)).count();
    match errors.last() {
        Some(last) => println!("  {recent} errores hoy. Último:\n  {last}\n  ({} log para ver más)", crate::ID),
        None => println!("  sin errores"),
    }

    println!();
    match r.worst {
        Level::Ok => println!("Todo en orden."),
        Level::Warn => println!("Funciona, con avisos."),
        Level::Fail => println!("Hay problemas que impiden reproducir."),
    }
    r.worst != Level::Fail
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert_eq!(version_token("mpv v0.42.0 Copyright © 2000-2026"), Some("0.42.0"));
        assert_eq!(version_token("ffmpeg version n8.0.1 Copyright"), Some("8.0.1"));
        assert_eq!(version_token("deno 2.5.6 (stable, release)"), Some("2.5.6"));
        assert_eq!(version_token("2026.12.12"), Some("2026.12.12"));
        assert_eq!(version_token("notify-send"), None);
    }

    #[test]
    fn civil_days() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 3, 1), 11_017);
        assert_eq!(days_from_civil(2026, 12, 15), 20_802);
    }

    #[test]
    fn ytdlp_age() {
        let today = days_from_civil(2026, 12, 15);
        assert_eq!(ytdlp_age_days("2026.12.12", today), Some(3));
        assert_eq!(ytdlp_age_days("2026.12.12.1", today), Some(3));
        assert_eq!(ytdlp_age_days("2026.10.01.233604\n", today), Some(75));
        assert_eq!(ytdlp_age_days("2027.01.01", today), Some(0));
        assert_eq!(ytdlp_age_days("1.2.3", today), None);
        assert_eq!(ytdlp_age_days("abc", today), None);
    }
}
