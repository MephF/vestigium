//! Código compartido por el motor (`ytm-lite`) y la ventana (`ytm-lite-gui`).

pub mod cleanup;
pub mod doctor;
pub mod instance;
pub mod log;
pub mod mpris;
pub mod mpv;
pub mod prefetch;
pub mod queue;
pub mod settings;
pub mod store;
pub mod warm;

/// Nombre visible de la aplicación.
pub const APP: &str = "YT Music Lite";
