//! *Annales*: la crónica de lo que pasó cada año. Aquí, el registro de errores.
//!
//! Registro de errores: `~/.local/state/vestigium/vestigium.log`.
//!
//! Cuando la ventana lanza el motor, su stderr va a /dev/null; sin este archivo un fallo no
//! dejaría rastro. Cada línea lleva fecha, programa y PID. Al pasar de [`MAX_BYTES`] el archivo
//! se renombra a `vestigium.log.1` (se pisa el anterior): como mucho ocupa el doble.

use std::io::Write;
use std::path::PathBuf;

const MAX_BYTES: u64 = 256 * 1024;

pub fn path() -> PathBuf {
    crate::tabularium::xdg_dir("XDG_STATE_HOME", ".local/state").join("vestigium.log")
}

fn program() -> String {
    std::env::args_os()
        .next()
        .map(PathBuf::from)
        .and_then(|p| Some(p.file_name()?.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "vestigium".into())
}

/// Fecha y hora local, `AAAA-MM-DD HH:MM:SS`.
pub fn timestamp() -> String {
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let now = unsafe { libc::time(std::ptr::null_mut()) };
    if unsafe { libc::localtime_r(&now, &mut tm) }.is_null() {
        return "????-??-?? ??:??:??".into();
    }
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec
    )
}

/// Escribe el error en stderr y lo añade al archivo de registro.
pub fn error(msg: &str) {
    let program = program();
    let msg = msg.trim_end();
    eprintln!("{program}: {msg}");
    // Varias líneas (p. ej. errores de varias listas) se sangran para que sigan siendo un solo registro.
    let msg = msg.replace('\n', "\n    ");
    let _ = append(&format!("{} {program}[{}]: {msg}\n", timestamp(), std::process::id()));
}

fn append(line: &str) -> std::io::Result<()> {
    let file = path();
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if std::fs::metadata(&file).is_ok_and(|m| m.len() > MAX_BYTES) {
        std::fs::rename(&file, file.with_extension("log.1"))?;
    }
    // O_APPEND y una sola escritura: líneas enteras aunque escriban el motor y `warm` a la vez.
    std::fs::OpenOptions::new().create(true).append(true).open(&file)?.write_all(line.as_bytes())
}

/// Registra los pánicos antes de que el programa termine (en release se aborta sin más).
pub fn install_panic_hook() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = append(&format!("{} {}[{}]: pánico: {info}\n", timestamp(), program(), std::process::id()));
        default(info);
    }));
}

/// Las últimas `n` líneas del registro.
pub fn tail(n: usize) -> Vec<String> {
    let text = std::fs::read_to_string(path()).unwrap_or_default();
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(n)..].iter().map(|l| (*l).to_owned()).collect()
}
