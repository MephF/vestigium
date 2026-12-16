//! *Lustratio*: el rito romano de purificación. Limpia la caché y borra tus datos.
//!
//! Borrar la caché, borrar todos los datos y el comando para desinstalar.
//!
//! pacman desinstala como root y no puede (ni debe, según las normas de Arch) tocar las carpetas
//! personales, así que el borrado de datos lo hace la propia aplicación: `vestigium purge`.

use crate::tabularium;
use std::path::{Path, PathBuf};

/// Las carpetas con datos de vestigium, con lo que guarda cada una. No incluye la de estado en
/// `$XDG_RUNTIME_DIR`: la crea cualquier comando y desaparece al apagar.
pub fn data_dirs() -> Vec<(PathBuf, &'static str)> {
    let config = tabularium::config_file().parent().map(Path::to_path_buf).unwrap_or_default();
    vec![
        (config, "tus listas guardadas"),
        (tabularium::cache_dir(), "portadas y canciones de arranque"),
        (tabularium::xdg_dir("XDG_DATA_HOME", ".local/share"), "imágenes personalizadas"),
        (crate::annales::path().parent().map(Path::to_path_buf).unwrap_or_default(), "registro de errores"),
    ]
}

/// Las carpetas de [`data_dirs`] que existen ahora.
pub fn existing_dirs() -> Vec<(PathBuf, &'static str)> {
    data_dirs().into_iter().filter(|(dir, _)| dir.is_absolute() && dir.exists()).collect()
}

/// Borra `~/.cache/vestigium` (portadas de YouTube y canciones de arranque). Se vuelven a generar
/// con `vestigium warm`.
pub fn clear_cache() -> Result<(), String> {
    remove_dir(&tabularium::cache_dir())
}

/// Borra todas las carpetas de vestigium (y la de estado). Hay que detener la reproducción antes.
pub fn purge() -> Result<Vec<PathBuf>, String> {
    let mut removed = Vec::new();
    for (dir, _) in existing_dirs() {
        remove_dir(&dir)?;
        removed.push(dir);
    }
    remove_dir(&crate::custos::runtime_dir())?;
    Ok(removed)
}

fn remove_dir(dir: &Path) -> Result<(), String> {
    // Por si una variable XDG mal puesta apuntara a algo que no es de vestigium.
    if dir.file_name().is_none_or(|name| name != crate::ID) {
        return Err(format!("No se borra {}: no es una carpeta de {}", dir.display(), crate::ID));
    }
    match std::fs::remove_dir_all(dir) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("No se pudo borrar {}: {e}", dir.display())),
    }
}

/// Cómo está instalado vestigium, para saber cómo quitarlo.
pub enum Install {
    /// Paquete de pacman.
    Pacman,
    /// Copiado a mano: estos son los archivos a borrar.
    Manual(Vec<PathBuf>),
}

pub fn detect_install() -> Install {
    let exe = std::env::current_exe().ok();
    let owned = std::process::Command::new("pacman")
        .args(["-Qqo", &format!("/usr/bin/{}", crate::ID)])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    let in_usr = exe.as_ref().is_some_and(|e| e.starts_with("/usr/"));
    if owned && (in_usr || exe.is_none()) {
        return Install::Pacman;
    }
    let bin = exe.and_then(|e| e.parent().map(Path::to_path_buf)).unwrap_or_else(|| "/usr/local/bin".into());
    let share = tabularium::xdg_dir("XDG_DATA_HOME", ".local/share");
    let share = share.parent().map(Path::to_path_buf).unwrap_or_default();
    Install::Manual(vec![
        bin.join(crate::ID),
        bin.join(crate::GUI),
        share.join(format!("applications/{}.desktop", crate::ID)),
        share.join(format!("icons/hicolor/scalable/apps/{}.svg", crate::ID)),
    ])
}

/// Comillas simples de shell, solo si hacen falta.
fn sh_quote(path: &Path) -> String {
    let s = path.to_string_lossy();
    if s.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+".contains(c)) {
        s.into_owned()
    } else {
        format!("'{}'", s.replace('\'', r"'\''"))
    }
}

/// Comando para pegar en una terminal: borra los datos y quita el programa.
pub fn uninstall_command(install: &Install) -> String {
    match install {
        Install::Pacman => format!("{id} purge --yes && sudo pacman -R {id}", id = crate::ID),
        Install::Manual(files) => {
            let files: Vec<String> = files.iter().map(|f| sh_quote(f)).collect();
            format!("{} purge --yes && rm -f {}", files[0], files.join(" "))
        }
    }
}

/// Lo mismo, pero conservando las listas y demás datos.
pub fn uninstall_keep_data_command(install: &Install) -> String {
    match install {
        Install::Pacman => format!("sudo pacman -R {}", crate::ID),
        Install::Manual(files) => {
            format!("rm -f {}", files.iter().map(|f| sh_quote(f)).collect::<Vec<_>>().join(" "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn comillas_de_shell() {
        assert_eq!(sh_quote(Path::new("/home/ana/.local/bin/vestigium")), "/home/ana/.local/bin/vestigium");
        assert_eq!(sh_quote(Path::new("/home/ana maría/bin")), "'/home/ana maría/bin'");
        assert_eq!(sh_quote(Path::new("/tmp/it's")), r"'/tmp/it'\''s'");
    }

    #[test]
    fn comando_de_desinstalar() {
        // En la Officina, el paquete y el comando se llaman vestigium-officina.
        let id = crate::ID;
        assert_eq!(uninstall_command(&Install::Pacman), format!("{id} purge --yes && sudo pacman -R {id}"));
        assert_eq!(uninstall_keep_data_command(&Install::Pacman), format!("sudo pacman -R {id}"));
        let manual = Install::Manual(vec!["/opt/b/vestigium".into(), "/opt/b/vestigium-gui".into()]);
        assert_eq!(
            uninstall_command(&manual),
            "/opt/b/vestigium purge --yes && rm -f /opt/b/vestigium /opt/b/vestigium-gui"
        );
        assert_eq!(uninstall_keep_data_command(&manual), "rm -f /opt/b/vestigium /opt/b/vestigium-gui");
    }

    #[test]
    fn solo_borra_carpetas_de_vestigium() {
        assert!(remove_dir(Path::new("/home/ana/.config")).is_err());
        assert!(remove_dir(&Path::new("/nonexistent-vestigium-test").join(crate::ID)).is_ok());
        // Cada versión solo borra sus propias carpetas: la estable no toca las de la Officina, ni al revés.
        let other = if crate::OFFICINA { "vestigium" } else { "vestigium-officina" };
        assert!(remove_dir(&Path::new("/nonexistent-vestigium-test").join(other)).is_err());
    }
}
