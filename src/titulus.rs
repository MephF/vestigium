//! *Titulus*: la etiqueta con los datos de una obra. Aquí, la ficha de cada canción: título,
//! artistas, álbum y fecha de salida.
//!
//! No cuesta ninguna petición de más: el motor ya le pide a yt-dlp todos los datos de cada
//! canción al prepararla ([`crate::praecursor`]) y aquí se guarda lo que interesa, en
//! `~/.cache/vestigium/fichas/<id>.json` (unos 300 bytes cada una). La ventana la lee para la
//! sala; si una canción no pasó por el motor, la pide ella con [`fetch`].

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::process::Stdio;

/// Fichas que se conservan: las más recientes.
const KEEP: usize = 400;

#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Details {
    pub title: String,
    /// Sin repetir y en orden. Vacío si YouTube no lo sabe (se usa el canal).
    pub artists: Vec<String>,
    pub album: Option<String>,
    /// Fecha de salida: `AAAAMMDD` o solo el año `AAAA`.
    pub released: Option<String>,
    /// Fecha en que se subió el video (`AAAAMMDD`), si no se sabe la de salida.
    pub uploaded: Option<String>,
    pub channel: Option<String>,
    /// Segundos (0: no se sabe).
    pub duration: u32,
    pub views: Option<u64>,
}

impl Details {
    /// Los artistas para mostrar: los que dice YouTube o, si no, el nombre del canal.
    pub fn artist_line(&self) -> String {
        if !self.artists.is_empty() {
            return self.artists.join(", ");
        }
        self.channel.as_deref().map(crate::tabularium::artist_of_channel).unwrap_or_default()
    }
}

/// La ficha a partir de lo que devuelve `yt-dlp -J`. Devuelve también el ID del video.
pub fn from_info(v: &Value) -> Option<(String, Details)> {
    let id = v["id"].as_str().filter(|id| !id.is_empty())?.to_owned();
    let text = |key: &str| v[key].as_str().map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
    let mut artists: Vec<String> = Vec::new();
    let listed: Vec<String> = match v["artists"].as_array().or(v["creators"].as_array()) {
        Some(list) => list.iter().filter_map(|a| a.as_str()).map(|a| a.trim().to_owned()).collect(),
        None => text("artist").map(|a| a.split(", ").map(str::to_owned).collect()).unwrap_or_default(),
    };
    for artist in listed {
        if !artist.is_empty() && !artists.contains(&artist) {
            artists.push(artist);
        }
    }
    let released = text("release_date").or_else(|| v["release_year"].as_u64().map(|y| y.to_string()));
    let details = Details {
        title: text("track").or_else(|| text("title")).unwrap_or_default(),
        artists,
        album: text("album"),
        uploaded: if released.is_none() { text("upload_date") } else { None },
        released,
        channel: text("channel").or_else(|| text("uploader")),
        duration: v["duration"].as_f64().map_or(0, |d| d.round() as u32),
        views: v["view_count"].as_u64(),
    };
    Some((id, details))
}

fn dir() -> PathBuf {
    crate::tabularium::cache_dir().join("fichas")
}

fn file(id: &str) -> Option<PathBuf> {
    // Un ID de YouTube: letras, números, - y _. Nada que pueda salirse de la carpeta.
    let valid =
        !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    valid.then(|| dir().join(format!("{id}.json")))
}

/// Guarda la ficha de lo que devolvió yt-dlp. Los errores se ignoran: es solo una caché.
pub fn save(info: &Value) {
    let Some((id, details)) = from_info(info) else { return };
    let Some(path) = file(&id) else { return };
    let _ = std::fs::create_dir_all(dir());
    let tmp = path.with_extension("part");
    if serde_json::to_vec(&details).is_ok_and(|bytes| std::fs::write(&tmp, bytes).is_ok()) {
        let _ = std::fs::rename(&tmp, &path);
        prune();
    }
}

pub fn load(id: &str) -> Option<Details> {
    serde_json::from_slice(&std::fs::read(file(id)?).ok()?).ok()
}

/// Pide la ficha a yt-dlp (~2 s) y la guarda. Para canciones que el motor no preparó.
pub async fn fetch(id: &str) -> Option<Details> {
    file(id)?;
    let out = tokio::process::Command::new("yt-dlp")
        .args(["-J", "--no-playlist", "--no-warnings", "--skip-download"])
        .arg(crate::tabularium::watch_url(id))
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .await
        .ok()
        .filter(|o| o.status.success())?;
    let info: Value = serde_json::from_slice(&out.stdout).ok()?;
    save(&info);
    from_info(&info).map(|(_, d)| d)
}

/// Deja solo las [`KEEP`] fichas más recientes.
fn prune() {
    let Ok(entries) = std::fs::read_dir(dir()) else { return };
    let mut files: Vec<(std::time::SystemTime, PathBuf)> =
        entries.flatten().filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path()))).collect();
    if files.len() <= KEEP {
        return;
    }
    files.sort_by_key(|f| std::cmp::Reverse(f.0));
    for (_, path) in files.into_iter().skip(KEEP) {
        let _ = std::fs::remove_file(path);
    }
}

const MONTHS: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// `20201011` → «11 de octubre de 2020»; `2020` → «2020».
pub fn format_date(date: &str) -> String {
    let digits = date.len() == 8 && date.chars().all(|c| c.is_ascii_digit());
    if !digits {
        return date.to_owned();
    }
    let (year, month, day) =
        (&date[..4], date[4..6].parse::<usize>().unwrap_or(0), date[6..].parse::<u32>().unwrap_or(0));
    match MONTHS.get(month.wrapping_sub(1)) {
        Some(name) if day > 0 => format!("{day} de {name} de {year}"),
        _ => year.to_owned(),
    }
}

/// 2320527 → «2,3 M»; 15200 → «15 mil»; 830 → «830».
pub fn format_views(views: u64) -> String {
    match views {
        v if v >= 1_000_000 => format!("{:.1} M", v as f64 / 1e6).replace('.', ","),
        v if v >= 10_000 => format!("{} mil", v / 1000),
        v => v.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn ficha_de_una_cancion() {
        let info = json!({
            "id": "lmFPBG0wtYI", "title": "Estoy Bien", "track": "Estoy Bien",
            "artists": ["Panther", "Panther"], "album": "Estoy Bien",
            "release_date": "20201011", "upload_date": "20201117",
            "channel": "PANTHER", "duration": 168.0, "view_count": 2320527
        });
        let (id, d) = from_info(&info).unwrap();
        assert_eq!(id, "lmFPBG0wtYI");
        assert_eq!(d.artists, ["Panther"], "sin repetir");
        assert_eq!(d.released.as_deref(), Some("20201011"));
        assert_eq!(d.uploaded, None, "con fecha de salida no hace falta la de subida");
        assert_eq!(d.duration, 168);
    }

    #[test]
    fn ficha_de_un_video() {
        let info = json!({
            "id": "F4neLJQC1_E", "title": "Dua Lipa: Tiny Desk (Home) Concert",
            "upload_date": "20201204", "channel": "NPR Music", "duration": 958
        });
        let (_, d) = from_info(&info).unwrap();
        assert_eq!(d.title, "Dua Lipa: Tiny Desk (Home) Concert");
        assert!(d.artists.is_empty());
        assert_eq!(d.artist_line(), "NPR Music", "sin artistas, el canal");
        assert_eq!(d.uploaded.as_deref(), Some("20201204"));
        assert!(from_info(&json!({ "title": "sin id" })).is_none());
    }

    #[test]
    fn fechas_y_reproducciones() {
        assert_eq!(format_date("20201011"), "11 de octubre de 2020");
        assert_eq!(format_date("20190301"), "1 de marzo de 2019");
        assert_eq!(format_date("2020"), "2020");
        assert_eq!(format_date("20201300"), "2020");
        assert_eq!(format_views(2_320_527), "2,3 M");
        assert_eq!(format_views(15_200), "15 mil");
        assert_eq!(format_views(830), "830");
    }

    #[test]
    fn solo_ids_validos() {
        assert!(file("lmFPBG0wtYI").is_some());
        assert!(file("../../etc/passwd").is_none());
        assert!(file("").is_none());
    }
}
