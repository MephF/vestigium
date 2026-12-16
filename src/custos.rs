//! *Custos*: el guardián. Vigila que haya una sola instancia a la vez.
//!
//! Una sola instancia a la vez: archivos de estado en `$XDG_RUNTIME_DIR/vestigium/`.

use crate::organum::Mpv;
use serde_json::json;
use std::path::PathBuf;
use std::time::Duration;

pub struct Paths {
    pub socket: PathBuf,
    info: PathBuf,
}

pub struct Running {
    pub pid: u32,
    pub url: String,
}

/// `$XDG_RUNTIME_DIR/vestigium` (no la crea).
pub fn runtime_dir() -> PathBuf {
    std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(format!("/tmp/{}-{}", crate::ID, unsafe { libc::getuid() })))
        .join(crate::ID)
}

pub fn paths() -> Paths {
    let dir = runtime_dir();
    let _ = std::fs::create_dir_all(&dir);
    Paths { socket: dir.join("mpv.sock"), info: dir.join("instance") }
}

fn alive(pid: u32) -> bool {
    // comm guarda solo los 15 primeros bytes del nombre («vestigium-offic»). Instalado, el motor
    // se llama como el paquete; compilado con cargo, como el binario.
    let comm = |name: &str| name[..name.len().min(15)].to_owned();
    std::fs::read_to_string(format!("/proc/{pid}/comm"))
        .is_ok_and(|c| c.trim() == comm(crate::ID) || c.trim() == comm(env!("CARGO_PKG_NAME")))
}

/// La instancia que está sonando, si la hay (ignora archivos de una instancia muerta).
pub fn running(p: &Paths) -> Option<Running> {
    let text = std::fs::read_to_string(&p.info).ok()?;
    let (pid, url) = text.split_once('\n')?;
    let pid: u32 = pid.parse().ok()?;
    alive(pid).then(|| Running { pid, url: url.trim().to_owned() })
}

pub fn write_info(p: &Paths, url: &str) -> std::io::Result<()> {
    std::fs::write(&p.info, format!("{}\n{url}\n", std::process::id()))
}

/// Borra los archivos de estado si siguen siendo de este proceso.
pub fn clear(p: &Paths) {
    if running(p).is_some_and(|r| r.pid == std::process::id()) || running(p).is_none() {
        let _ = std::fs::remove_file(&p.info);
        let _ = std::fs::remove_file(&p.socket);
    }
}

/// Conecta con el mpv de la instancia en marcha.
pub async fn connect(p: &Paths) -> Option<Mpv> {
    running(p)?;
    Mpv::connect(&p.socket).await.ok().map(|(mpv, _events)| mpv)
}

/// Detiene la instancia en marcha y espera a que termine. Devuelve si había una.
pub async fn stop(p: &Paths) -> bool {
    let Some(r) = running(p) else { return false };
    if let Some(mpv) = connect(p).await {
        let _ = mpv.command(json!(["quit"])).await;
    }
    for _ in 0..50 {
        if !alive(r.pid) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    unsafe { libc::kill(r.pid as i32, libc::SIGTERM) };
    true
}
