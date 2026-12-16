use std::path::Path;
use std::process::Command;

fn main() {
    // Tema oscuro fijo para que combine con Breeze oscuro.
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent-dark".into())
        // Los tests de clics buscan los botones por su nombre: necesitan la información de
        // depuración de Slint. Solo en desarrollo, para no engordar el binario de release.
        .with_debug_info(std::env::var("PROFILE").as_deref() == Ok("debug"));
    slint_build::compile_with_config("ui/vestigium.slint", config).expect("no se pudo compilar la interfaz de Slint");

    println!("cargo:rustc-env=VESTIGIUM_VERSION={}", version());
    // Recalcularla con cada commit o cambio de rama, si hay repositorio.
    for path in [".git/HEAD", ".git/refs", ".git/packed-refs"] {
        if Path::new(path).exists() {
            println!("cargo:rerun-if-changed={path}");
        }
    }
}

/// La versión tal como la muestra pacman, que sale de `git describe` igual que en los
/// PKGBUILD: 0.1.0 en una versión publicada, 0.1.0.r7.gec7ad87 siete commits después. Sin
/// repositorio (el tarball), la de Cargo.toml.
fn version() -> String {
    let described = Command::new("git")
        .args(["describe", "--tags", "--match", "v*"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_string());
    let Some(described) = described else {
        return std::env::var("CARGO_PKG_VERSION").unwrap_or_default();
    };
    let mut version = described.trim_start_matches('v').to_string();
    for pre in ["alpha", "beta", "rc"] {
        version = version.replace(&format!("-{pre}."), pre);
    }
    // 0.1.0-7-gec7ad87 → 0.1.0.r7.gec7ad87
    let parts: Vec<&str> = version.rsplitn(3, '-').collect();
    match parts.as_slice() {
        [hash, commits, base] if hash.starts_with('g') && commits.parse::<u32>().is_ok() => {
            format!("{base}.r{commits}.{hash}")
        }
        _ => version,
    }
}
