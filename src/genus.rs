//! *Genus*: el género y el año de cada canción, para ordenar los cajones de la sala.
//!
//! YouTube no dice el género, y el año solo canción por canción. Se le pregunta a
//! [MusicBrainz](https://musicbrainz.org), una base de datos libre y sin cuenta: primero la
//! grabación (de ahí el año de salida y quién es el artista) y luego el artista (sus géneros).
//! Solo se envían el título y el artista, a lo sumo una petición por segundo (lo que pide
//! MusicBrainz), y solo cuando el usuario ordena por género o década. Cada respuesta se guarda en
//! `~/.cache/vestigium/generos/`: una canción no se vuelve a preguntar.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

/// Lo que se sabe de una canción. `None` en ambos: se preguntó y no se encontró.
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
pub struct Info {
    pub year: Option<i32>,
    /// Uno de los géneros de [`BUCKETS`], en español.
    pub genre: Option<String>,
}

fn dir() -> PathBuf {
    crate::tabularium::cache_dir().join("generos")
}

fn valid(id: &str) -> bool {
    !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Lo guardado de una canción; `None` si aún no se ha preguntado.
pub fn load(video_id: &str) -> Option<Info> {
    if !valid(video_id) {
        return None;
    }
    let text = std::fs::read_to_string(dir().join(format!("{video_id}.json"))).ok()?;
    serde_json::from_str(&text).ok()
}

fn save(video_id: &str, info: &Info) {
    if !valid(video_id) {
        return;
    }
    let _ = std::fs::create_dir_all(dir());
    if let Ok(text) = serde_json::to_string(info) {
        let _ = std::fs::write(dir().join(format!("{video_id}.json")), text);
    }
}

/// Géneros de los artistas ya consultados (por su ID de MusicBrainz).
fn artist_file(mbid: &str) -> Option<PathBuf> {
    valid(mbid).then(|| dir().join(format!("artista-{mbid}.json")))
}

// ---- Del título de YouTube al artista y la canción -------------------------------------------

/// Quita lo que YouTube añade al título: «(Official Video)», «[Lyrics]», «| Remastered»...
pub fn clean_title(title: &str) -> String {
    const NOISE: &[&str] = &[
        "official",
        "video",
        "audio",
        "lyric",
        "letra",
        "remaster",
        "visualizer",
        "live",
        "en vivo",
        "hd",
        "4k",
        "mv",
        "clip",
        "oficial",
    ];
    let mut out = String::new();
    let mut depth = 0;
    let mut chunk = String::new();
    for c in title.chars() {
        match c {
            '(' | '[' => {
                if depth == 0 {
                    out.push_str(&chunk);
                    chunk.clear();
                }
                depth += 1;
                chunk.push(c);
            }
            ')' | ']' if depth > 0 => {
                depth -= 1;
                chunk.push(c);
                if depth == 0 {
                    let lower = chunk.to_lowercase();
                    if !NOISE.iter().any(|n| lower.contains(n)) {
                        out.push_str(&chunk);
                    }
                    chunk.clear();
                }
            }
            _ => chunk.push(c),
        }
    }
    out.push_str(&chunk);
    let out = out.split(" | ").next().unwrap_or("").to_owned();
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// El artista y la canción (si se sabe) a partir del título y del artista que dio YouTube.
/// «Artista - Canción» manda sobre el canal; «Artista: Tiny Desk Concert» es un concierto, sin
/// canción.
pub fn guess(title: &str, artist: &str) -> (String, Option<String>) {
    let title = clean_title(title);
    let artist = artist.trim().trim_end_matches(" - Topic").trim();
    if let Some((left, right)) = title.split_once(" - ") {
        return (left.trim().to_owned(), Some(right.trim().to_owned()));
    }
    if let Some((left, right)) = title.split_once(": ") {
        let lower = right.to_lowercase();
        if ["tiny desk", "concert", "concierto", "session", "sesión", "live", "en vivo"]
            .iter()
            .any(|w| lower.contains(w))
        {
            return (left.trim().to_owned(), None);
        }
    }
    (artist.to_owned(), Some(title))
}

// ---- Géneros ---------------------------------------------------------------------------------

/// Los cajones de géneros, y las palabras de MusicBrainz que van a cada uno (la primera que
/// aparezca manda: lo específico va antes que lo general).
pub const BUCKETS: &[(&str, &[&str])] = &[
    (
        "Regional mexicano",
        &["regional mexican", "corrido", "banda", "norteño", "norteno", "mariachi", "ranchera", "sierreño", "grupero"],
    ),
    ("Reguetón", &["reggaeton", "reguetón", "dembow", "latin trap", "perreo"]),
    ("Salsa y tropical", &["salsa", "bachata", "merengue", "cumbia", "vallenato", "tropical", "son cubano", "bolero"]),
    ("Metal", &["metal"]),
    ("Hip hop", &["hip hop", "rap", "trap", "drill", "grime"]),
    ("R&B y soul", &["r&b", "rnb", "soul", "neo soul", "motown"]),
    ("Funk y disco", &["funk", "disco", "boogie"]),
    ("Jazz", &["jazz", "bossa nova", "swing", "bebop"]),
    ("Blues", &["blues"]),
    (
        "Electrónica",
        &[
            "electronic",
            "house",
            "techno",
            "edm",
            "trance",
            "dubstep",
            "drum and bass",
            "synth",
            "ambient",
            "downtempo",
            "electro",
        ],
    ),
    ("Reggae", &["reggae", "dancehall", "ska", "dub"]),
    ("Clásica", &["classical", "baroque", "opera", "orchestral", "romantic era", "chamber"]),
    ("Country y folk", &["country", "folk", "americana", "bluegrass", "singer-songwriter"]),
    ("Rock", &["rock", "punk", "grunge", "shoegaze", "post-punk", "new wave", "alternative"]),
    ("Latina", &["latin", "flamenco", "tango", "nueva canción", "trova", "andean"]),
    ("Pop", &["pop", "k-pop", "j-pop", "dance", "idol"]),
];

/// El cajón de una lista de géneros con sus votos: el que más votos suma (si empatan, el que
/// va antes en [`BUCKETS`]).
pub fn bucket(genres: &[(String, u32)]) -> Option<String> {
    let mut totals = vec![0u32; BUCKETS.len()];
    for (name, count) in genres {
        let name = name.to_lowercase();
        if let Some(i) = BUCKETS.iter().position(|(_, words)| words.iter().any(|w| name.contains(w))) {
            totals[i] += (*count).max(1);
        }
    }
    let best = totals.iter().enumerate().max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(&a.0)))?;
    (*best.1 > 0).then(|| BUCKETS[best.0].0.to_owned())
}

// ---- MusicBrainz -----------------------------------------------------------------------------

const UA: &str = concat!("Vestigium/", env!("CARGO_PKG_VERSION"), " ( https://github.com/MephF/vestigium )");

fn encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Lucene: las comillas y barras del texto, escapadas.
fn quoted(s: &str) -> String {
    format!("\"{}\"", s.replace(['\\', '"'], " "))
}

/// Una petición a MusicBrainz. Espera lo necesario para no pasar de una por segundo y, si el
/// servidor está ocupado (pasa a menudo), lo intenta otras dos veces, cada vez más tarde.
async fn get(path: &str) -> Option<Value> {
    for attempt in 0..3u64 {
        if attempt > 0 {
            tokio::time::sleep(Duration::from_secs(3 * attempt)).await;
        }
        if let Some(v) = get_once(path).await {
            return Some(v);
        }
    }
    None
}

async fn get_once(path: &str) -> Option<Value> {
    use std::sync::Mutex;
    use std::time::Instant;
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let wait = {
        let mut last = LAST.lock().ok()?;
        let now = Instant::now();
        let next = last.map(|t| t + Duration::from_millis(1100)).filter(|&t| t > now).unwrap_or(now);
        *last = Some(next);
        next - now
    };
    tokio::time::sleep(wait).await;
    let url = format!("https://musicbrainz.org/ws/2/{path}");
    let out = tokio::process::Command::new("curl")
        .args(["-sf", "--max-time", "12", "-H", "Accept: application/json", "-A", UA, &url])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .await
        .ok()?;
    out.status.success().then_some(())?;
    // Cuando está muy cargado responde {"error": "...busy..."}: como si no hubiera respondido.
    let v: Value = serde_json::from_slice(&out.stdout).ok()?;
    v.get("error").is_none().then_some(v)
}

/// El año y el ID del primer artista de la grabación. Una canción suele tener varias grabaciones
/// (en vivo, remasterizada...): de las que coinciden bien, el año más antiguo.
pub fn parse_recording(v: &Value) -> Option<(Option<i32>, Option<String>)> {
    let recs = v["recordings"].as_array()?;
    let good: Vec<&Value> = recs.iter().filter(|r| r["score"].as_u64().unwrap_or(100) >= 90).collect();
    let good = if good.is_empty() {
        recs.iter().filter(|r| r["score"].as_u64().unwrap_or(100) >= 80).take(1).collect()
    } else {
        good
    };
    let first = good.first()?;
    let year_of = |d: &str| d.get(..4)?.parse::<i32>().ok().filter(|y| (1900..=2100).contains(y));
    let year = good
        .iter()
        .flat_map(|r| {
            let own = r["first-release-date"].as_str().and_then(year_of);
            let releases =
                r["releases"].as_array().into_iter().flatten().filter_map(|x| x["date"].as_str().and_then(year_of));
            own.into_iter().chain(releases)
        })
        .min();
    let artist = first["artist-credit"][0]["artist"]["id"].as_str().map(str::to_owned);
    Some((year, artist))
}

pub fn parse_artist_search(v: &Value) -> Option<String> {
    let a = v["artists"].as_array()?.iter().find(|a| a["score"].as_u64().unwrap_or(100) >= 90)?;
    a["id"].as_str().map(str::to_owned)
}

/// Géneros (o, si no hay, etiquetas) de un artista, con sus votos.
pub fn parse_genres(v: &Value) -> Vec<(String, u32)> {
    let list = |key: &str| -> Vec<(String, u32)> {
        v[key]
            .as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|g| Some((g["name"].as_str()?.to_owned(), g["count"].as_u64().unwrap_or(1) as u32)))
                    .collect()
            })
            .unwrap_or_default()
    };
    let genres = list("genres");
    if genres.is_empty() { list("tags") } else { genres }
}

async fn artist_genres(mbid: &str) -> Vec<(String, u32)> {
    let file = artist_file(mbid);
    if let Some(saved) = file.as_ref().and_then(|f| std::fs::read_to_string(f).ok()) {
        return serde_json::from_str(&saved).unwrap_or_default();
    }
    let Some(v) = get(&format!("artist/{mbid}?inc=genres+tags&fmt=json")).await else { return Vec::new() };
    let genres = parse_genres(&v);
    if let Some(file) = file {
        let _ = std::fs::create_dir_all(dir());
        if let Ok(text) = serde_json::to_string(&genres) {
            let _ = std::fs::write(file, text);
        }
    }
    genres
}

/// Pregunta a MusicBrainz por una canción y guarda la respuesta. `fallback_year`: el de la ficha
/// de YouTube, si no aparece en MusicBrainz. Devuelve `None` sin guardar si no hubo conexión.
pub async fn lookup(video_id: &str, title: &str, artist: &str, fallback_year: Option<i32>) -> Option<Info> {
    let (artist, song) = guess(title, artist);
    if artist.is_empty() {
        let info = Info { year: fallback_year, genre: None };
        save(video_id, &info);
        return Some(info);
    }
    let (year, mbid) = match &song {
        Some(song) => {
            let q = format!("recording:{} AND artist:{}", quoted(song), quoted(&artist));
            let v = get(&format!("recording/?query={}&fmt=json&limit=5", encode(&q))).await?;
            parse_recording(&v).unwrap_or((None, None))
        }
        None => (None, None),
    };
    let mbid = match mbid {
        Some(id) => Some(id),
        None => {
            let q = format!("artist:{}", quoted(&artist));
            let v = get(&format!("artist/?query={}&fmt=json&limit=3", encode(&q))).await?;
            parse_artist_search(&v)
        }
    };
    let genre = match mbid {
        Some(id) => bucket(&artist_genres(&id).await),
        None => None,
    };
    let info = Info { year: year.or(fallback_year), genre };
    save(video_id, &info);
    Some(info)
}

// ---- Los cajones -----------------------------------------------------------------------------

/// Discos que caben en un cajón del mueble de la sala.
pub const PER_CUBE: usize = 10;

/// Cómo se ordenan los cajones.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    /// Como en la lista (o la cola), sin grupos.
    List,
    /// Por artista, con la inicial en cada cajón.
    Artist,
    Decade,
    Genre,
    Duration,
}

impl Sort {
    pub const ALL: [Sort; 5] = [Sort::List, Sort::Artist, Sort::Decade, Sort::Genre, Sort::Duration];

    pub fn key(self) -> &'static str {
        match self {
            Sort::List => "lista",
            Sort::Artist => "artista",
            Sort::Decade => "decada",
            Sort::Genre => "genero",
            Sort::Duration => "duracion",
        }
    }

    pub fn from_key(key: &str) -> Sort {
        Sort::ALL.into_iter().find(|s| s.key() == key).unwrap_or(Sort::List)
    }

    /// Necesita preguntar a MusicBrainz.
    pub fn needs_lookup(self) -> bool {
        matches!(self, Sort::Decade | Sort::Genre)
    }
}

/// Lo que hace falta saber de cada disco para ordenarlo.
#[derive(Clone, Debug, Default)]
pub struct Item {
    pub title: String,
    pub artist: String,
    pub year: Option<i32>,
    pub genre: Option<String>,
    /// Segundos (0: no se sabe).
    pub duration: u32,
}

/// Para comparar sin tildes ni mayúsculas.
fn fold(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'ä' | 'â' | 'Á' | 'À' | 'Ä' | 'Â' => 'a',
            'é' | 'è' | 'ë' | 'ê' | 'É' | 'È' | 'Ë' | 'Ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' | 'Í' | 'Ì' | 'Ï' | 'Î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' | 'Ó' | 'Ò' | 'Ö' | 'Ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' | 'Ú' | 'Ù' | 'Ü' | 'Û' => 'u',
            'ñ' | 'Ñ' => 'n',
            c => c.to_ascii_lowercase(),
        })
        .collect()
}

fn initial(artist: &str) -> String {
    let artist = fold(artist);
    let artist = artist.strip_prefix("the ").unwrap_or(&artist);
    match artist.chars().next() {
        Some(c) if c.is_ascii_alphabetic() => c.to_ascii_uppercase().to_string(),
        _ => "#".into(),
    }
}

fn decade(year: Option<i32>) -> (i32, String) {
    match year {
        Some(y) if y < 2000 => (y / 10 * 10, format!("Años {}", y / 10 % 10 * 10)),
        Some(y) => (y / 10 * 10, format!("Años {}", y / 10 * 10)),
        None => (i32::MAX, "Sin año".into()),
    }
}

fn duration_group(secs: u32) -> (u32, &'static str) {
    match secs {
        0 => (9, "Sin duración"),
        s if s < 180 => (0, "Menos de 3 min"),
        s if s < 240 => (1, "3 a 4 min"),
        s if s < 300 => (2, "4 a 5 min"),
        s if s < 480 => (3, "5 a 8 min"),
        _ => (4, "Más de 8 min"),
    }
}

/// Cajón y sitio de cada disco, y las etiquetas `(cajón, texto)`.
pub type Arrangement = (Vec<(usize, usize)>, Vec<(usize, String)>);

/// Dónde va cada disco: su cajón y su sitio dentro (en el mismo orden que `items`), y la
/// etiqueta de cada cajón que la lleva. En «artista» varias iniciales comparten cajón si caben
/// («A–C»); en los demás, cada grupo empieza cajón.
pub fn arrange(items: &[Item], sort: Sort) -> Arrangement {
    let mut order: Vec<usize> = (0..items.len()).collect();
    // Clave de grupo (para ordenar) y su etiqueta.
    let group = |i: usize| -> (String, String) {
        let it = &items[i];
        match sort {
            Sort::List => (String::new(), String::new()),
            Sort::Artist => {
                let l = initial(&it.artist);
                (if l == "#" { "~".into() } else { l.clone() }, l)
            }
            Sort::Decade => {
                let (k, label) = decade(it.year);
                (format!("{k:010}"), label)
            }
            Sort::Genre => match &it.genre {
                Some(g) => (fold(g), g.clone()),
                None => ("~".into(), "Sin género".into()),
            },
            Sort::Duration => {
                let (k, label) = duration_group(it.duration);
                (k.to_string(), label.into())
            }
        }
    };
    if sort != Sort::List {
        order.sort_by_cached_key(|&i| {
            let it = &items[i];
            let within = match sort {
                Sort::Decade => format!("{:05}", it.year.unwrap_or(0)),
                Sort::Duration => format!("{:06}", it.duration),
                _ => String::new(),
            };
            (group(i).0, within, fold(&it.artist), fold(&it.title))
        });
    }
    let mut places = vec![(0, 0); items.len()];
    let mut labels: Vec<(usize, String)> = Vec::new();
    let (mut cube, mut pos) = (0usize, 0usize);
    let mut k = 0;
    while k < order.len() {
        let (key, label) = group(order[k]);
        let len = order[k..].iter().take_while(|&&i| group(i).0 == key).count();
        let packs = sort == Sort::Artist || sort == Sort::List;
        if pos > 0 && (!packs || (len <= PER_CUBE && pos + len > PER_CUBE)) {
            cube += 1;
            pos = 0;
        }
        for &i in &order[k..k + len] {
            if pos == PER_CUBE {
                cube += 1;
                pos = 0;
            }
            if sort != Sort::List {
                match labels.iter_mut().find(|(c, _)| *c == cube) {
                    Some((_, text)) if sort == Sort::Artist && !text.ends_with(&label) => {
                        let first = text.split('–').next().unwrap_or("").to_owned();
                        *text = format!("{first}–{label}");
                    }
                    Some(_) => {}
                    None => labels.push((cube, label.clone())),
                }
            }
            places[i] = (cube, pos);
            pos += 1;
        }
        k += len;
    }
    (places, labels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn titulos_de_youtube() {
        assert_eq!(clean_title("Soda Stereo - De Música Ligera (Official Video)"), "Soda Stereo - De Música Ligera");
        assert_eq!(clean_title("Bohemian Rhapsody [Remastered 2011] | Queen"), "Bohemian Rhapsody");
        assert_eq!(clean_title("Canción (feat. Alguien)"), "Canción (feat. Alguien)");
        assert_eq!(
            guess("Soda Stereo - De Música Ligera (Official Video)", "Soda Stereo VEVO"),
            ("Soda Stereo".into(), Some("De Música Ligera".into()))
        );
        assert_eq!(guess("Carín León: Tiny Desk Concert", "NPR Music"), ("Carín León".into(), None));
        assert_eq!(guess("Estoy Bien", "Panther - Topic"), ("Panther".into(), Some("Estoy Bien".into())));
    }

    #[test]
    fn generos_a_cajones() {
        let g = |list: &[(&str, u32)]| bucket(&list.iter().map(|(n, c)| (n.to_string(), *c)).collect::<Vec<_>>());
        assert_eq!(g(&[("regional mexican", 5), ("pop", 2)]).as_deref(), Some("Regional mexicano"));
        assert_eq!(g(&[("pop rock", 3), ("rock", 4), ("pop", 2)]).as_deref(), Some("Rock"));
        assert_eq!(g(&[("hip hop", 2), ("pop rap", 1), ("pop", 1)]).as_deref(), Some("Hip hop"));
        assert_eq!(g(&[("vocal", 1)]), None);
        assert_eq!(g(&[]), None);
    }

    fn item(artist: &str, year: Option<i32>, genre: Option<&str>, duration: u32) -> Item {
        Item { title: "t".into(), artist: artist.into(), year, genre: genre.map(str::to_owned), duration }
    }

    #[test]
    fn cajones_por_decada_y_genero() {
        let items = vec![
            item("Soda Stereo", Some(1990), Some("Rock"), 200),
            item("Panther", Some(2020), None, 170),
            item("Héroes del Silencio", Some(1988), Some("Rock"), 400),
            item("Carín León", None, Some("Regional mexicano"), 900),
        ];
        let (places, labels) = arrange(&items, Sort::Decade);
        assert_eq!(places, vec![(1, 0), (2, 0), (0, 0), (3, 0)], "80, 90, 2020 y sin año, cada una en su cajón");
        assert_eq!(
            labels,
            vec![(0, "Años 80".into()), (1, "Años 90".into()), (2, "Años 2020".into()), (3, "Sin año".into())]
        );
        let (places, labels) = arrange(&items, Sort::Genre);
        assert_eq!(places[0].0, places[2].0, "los dos de rock, juntos");
        assert_eq!(labels.last().unwrap().1, "Sin género", "lo desconocido, al final");
        let (_, labels) = arrange(&items, Sort::Duration);
        assert_eq!(labels.first().unwrap().1, "Menos de 3 min");
        let (places, labels) = arrange(&items, Sort::List);
        assert_eq!(places, vec![(0, 0), (0, 1), (0, 2), (0, 3)]);
        assert!(labels.is_empty());
    }

    #[test]
    fn cajones_por_artista() {
        let mut items: Vec<Item> = ["Árbol", "ABBA", "Bersuit", "Café Tacvba", "The Beatles", "2Pac"]
            .iter()
            .map(|a| item(a, None, None, 0))
            .collect();
        let (places, labels) = arrange(&items, Sort::Artist);
        assert!(places.iter().all(|p| p.0 == 0), "caben todos en un cajón");
        assert_eq!(labels, vec![(0, "A–#".into())]);
        // Doce con la A no caben en uno: siguen en el siguiente, con la misma letra.
        items = (0..12)
            .map(|_| item("Aterciopelados", None, None, 0))
            .chain([item("Bomba Estéreo", None, None, 0)])
            .collect();
        let (places, labels) = arrange(&items, Sort::Artist);
        assert_eq!(places[11], (1, 1));
        assert_eq!(places[12], (1, 2), "la B cabe junto a las últimas A");
        assert_eq!(labels, vec![(0, "A".into()), (1, "A–B".into())]);
    }

    #[test]
    fn respuestas_de_musicbrainz() {
        let rec = json!({"recordings": [
            {"score": 98, "first-release-date": "2008-06-01", "artist-credit": [{"artist": {"id": "abc-123"}}]},
            {"score": 60, "first-release-date": "1970", "artist-credit": [{"artist": {"id": "malo"}}]},
            {"score": 95, "first-release-date": "1990-06-01", "artist-credit": [{"artist": {"id": "otra"}}]}
        ]});
        assert_eq!(parse_recording(&rec), Some((Some(1990), Some("abc-123".into()))));
        let rec = json!({"recordings": [{"score": 100, "releases": [{"date": "1999-02"}, {"date": "1987"}], "artist-credit": []}]});
        assert_eq!(parse_recording(&rec), Some((Some(1987), None)));
        assert_eq!(parse_artist_search(&json!({"artists": [{"score": 100, "id": "x1"}]})).as_deref(), Some("x1"));
        let a = json!({"genres": [], "tags": [{"name": "salsa", "count": 3}]});
        assert_eq!(parse_genres(&a), vec![("salsa".to_string(), 3)]);
        assert_eq!(encode("a b\"á"), "a%20b%22%C3%A1");
    }
}
