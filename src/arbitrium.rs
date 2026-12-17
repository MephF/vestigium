//! *Arbitrium*: el albedrío. Tus preferencias, a tu arbitrio.
//!
//! Preferencias que se recuerdan entre sesiones: `~/.config/vestigium/settings.json`.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Etiqueta del filtro en mpv, para quitarlo o ponerlo con la música sonando.
pub const NORMALIZE_LABEL: &str = "@vestnorm";

/// Iguala el volumen entre canciones (los Tiny Desk varían hasta 6 dB). Medido con 6 de ellos:
/// la diferencia de volumen percibido baja de 6,1 a 1,5 dB y gasta el 0,1 % de un núcleo
/// (`loudnorm` iguala peor y gasta 40 veces más). Ventana de 7,5 s (15 tramos de 0,5 s): ajusta
/// el volumen de forma gradual, sin «bombear» dentro de una canción. `r` fija el volumen medio
/// objetivo; `p` y `m` limitan el pico y la ganancia máxima.
pub const NORMALIZE_FILTER: &str = "dynaudnorm=f=500:g=15:p=0.9:m=10:r=0.18";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// Volumen de mpv (0–100). `None`: el de mpv por defecto.
    #[serde(default)]
    pub volume: Option<f64>,
    /// Igualar el volumen entre canciones.
    #[serde(default = "yes")]
    pub normalize: bool,
    /// Animaciones y efectos de sonido de la sala (el disco que gira, el que sale de su funda).
    #[serde(default = "yes")]
    pub effects: bool,
    /// Cómo se ordenan los cajones de la sala: `lista`, `artista`, `decada`, `genero` o `duracion`.
    #[serde(default = "by_list")]
    pub room_sort: String,
    /// Reproducir en aleatorio. Por defecto, en el orden de la lista.
    #[serde(default)]
    pub shuffle: bool,
}

fn by_list() -> String {
    "lista".into()
}

fn yes() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings { volume: None, normalize: true, effects: true, room_sort: by_list(), shuffle: false }
    }
}

pub fn path() -> PathBuf {
    crate::tabularium::xdg_dir("XDG_CONFIG_HOME", ".config").join("settings.json")
}

pub fn load() -> Settings {
    std::fs::read_to_string(path()).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// Aplica un cambio y guarda (solo si cambió algo).
pub fn update(change: impl FnOnce(&mut Settings)) -> Result<Settings, String> {
    let old = load();
    let mut new = old.clone();
    change(&mut new);
    if new != old {
        let file = path();
        if let Some(dir) = file.parent() {
            std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
        }
        let tmp = file.with_extension("json.tmp");
        let json = serde_json::to_string_pretty(&new).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, json).and_then(|_| std::fs::rename(&tmp, &file)).map_err(|e| e.to_string())?;
    }
    Ok(new)
}

/// El filtro con su etiqueta, como lo espera `--af` o el comando `af add` de mpv.
pub fn normalize_af() -> String {
    format!("{NORMALIZE_LABEL}:{NORMALIZE_FILTER}")
}

/// Opciones de mpv para arrancar con las preferencias guardadas.
pub fn mpv_args(s: &Settings) -> Vec<String> {
    let mut args = Vec::new();
    if let Some(v) = s.volume {
        args.push(format!("--volume={}", v.clamp(0.0, 100.0).round()));
    }
    if s.normalize {
        args.push(format!("--af={}", normalize_af()));
    }
    args
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn por_defecto_iguala_y_no_fija_volumen() {
        let s: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s, Settings::default());
        assert_eq!(mpv_args(&s), vec![format!("--af={}", normalize_af())]);
    }

    #[test]
    fn volumen_guardado() {
        let s = Settings { volume: Some(63.4), normalize: false, ..Settings::default() };
        assert_eq!(mpv_args(&s), vec!["--volume=63".to_owned()]);
        let s = Settings { volume: Some(140.0), normalize: false, ..Settings::default() };
        assert_eq!(mpv_args(&s), vec!["--volume=100".to_owned()]);
    }
}
