//! *Ordo*: el orden. El de las canciones en la cola.
//!
//! La cola vista desde fuera del motor (la ventana y `vestigium queue`), y las propiedades de mpv
//! con las que se comunican con él.
//!
//! El motor cambia las entradas precargadas por su URL directa de googlevideo, que no dice qué
//! video es: publica esa relación en [`IDS_PROP`]. Para pedirle cosas (saltar, temporizador) se
//! escribe en propiedades `user-data` que el motor observa.

use crate::organum::Mpv;
use crate::tabularium::Playlist;
use serde_json::{Value, json};

/// URL directa → ID de video, de las canciones precargadas. La escribe el motor.
pub const IDS_PROP: &str = "user-data/vestigium/ids";
/// `"<índice>:<marca>"`: el motor salta a esa entrada (resolviéndola antes si hace falta).
/// La marca hace que pedir dos veces el mismo salto sea un cambio de valor.
pub const JUMP_PROP: &str = "user-data/vestigium/jump";
/// `"<índice>:<marca>"`: el motor deja resuelta esa entrada, sin ponerla (para que suene al
/// momento si luego se elige).
pub const PREPARE_PROP: &str = "user-data/vestigium/prepare";
/// Momento (Unix, s) en que el motor detiene la música; 0 o ausente: sin temporizador.
pub const SLEEP_PROP: &str = "user-data/vestigium/sleep-at";
/// `true`: aleatorio; `false`: en el orden de la lista. Lo escriben la ventana, la terminal y el
/// widget de KDE; el motor lo observa y reordena la cola.
pub const SHUFFLE_PROP: &str = "user-data/vestigium/shuffle";
/// `true` mientras el motor espera a que vuelva internet (la cola queda detenida, no vacía).
pub const OFFLINE_PROP: &str = "user-data/vestigium/offline";

/// ¿Está el motor esperando a que vuelva internet?
pub async fn offline(mpv: &Mpv) -> bool {
    mpv.get(OFFLINE_PROP).await.ok().and_then(|v| v.as_bool()).unwrap_or(false)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Entry {
    pub video_id: Option<String>,
    pub title: String,
    /// Vacío si no se sabe.
    pub artist: String,
    /// En segundos; 0 si no se sabe.
    pub duration: u32,
    pub current: bool,
}

/// ID de video de una entrada de la cola.
pub fn video_id_of(filename: &str, ids: &Value) -> Option<String> {
    ids.get(filename).and_then(Value::as_str).map(str::to_owned).or_else(|| crate::tabularium::video_id(filename))
}

/// Arma la cola a partir de la propiedad `playlist` de mpv. `saved`: la lista guardada, de
/// donde salen títulos, artistas y duraciones; `current_title`: el que muestra mpv para la que
/// suena.
pub fn build(playlist: &Value, ids: &Value, saved: &Playlist, current_title: Option<&str>) -> Vec<Entry> {
    let items = playlist.as_array().map(Vec::as_slice).unwrap_or_default();
    items
        .iter()
        .enumerate()
        .map(|(i, it)| {
            let filename = it["filename"].as_str().unwrap_or_default();
            let current = it["current"].as_bool() == Some(true);
            let video_id = video_id_of(filename, ids);
            let title = video_id
                .as_ref()
                .and_then(|id| saved.titles.get(id).cloned())
                .or_else(|| current.then(|| current_title.map(str::to_owned)).flatten())
                .or_else(|| it["title"].as_str().map(str::to_owned))
                .filter(|t| !t.is_empty() && !t.starts_with("http"))
                .unwrap_or_else(|| format!("Canción {}", i + 1));
            let song = video_id.as_ref().and_then(|id| saved.songs.get(id)).cloned().unwrap_or_default();
            Entry { video_id, title, artist: song.artist, duration: song.duration, current }
        })
        .collect()
}

/// Texto para comparar al buscar: en minúsculas y sin tildes («Canción» y «cancion» son lo
/// mismo).
pub fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ñ' => 'n',
            'ç' => 'c',
            other => other,
        })
        .collect()
}

/// Posiciones de las canciones cuyo título o artista contienen todas las palabras buscadas,
/// sin distinguir tildes ni mayúsculas. Sin nada que buscar, todas.
pub fn search(entries: &[Entry], query: &str) -> Vec<usize> {
    let words: Vec<String> = fold(query).split_whitespace().map(str::to_owned).collect();
    entries
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            if words.is_empty() {
                return true;
            }
            let haystack = fold(&format!("{} {}", e.title, e.artist));
            words.iter().all(|w| haystack.contains(w.as_str()))
        })
        .map(|(i, _)| i)
        .collect()
}

/// Un momento de la canción escrito por una persona: «90», «1:30» o «1:02:05» (absoluto), o
/// con signo, «+10» o «-1:00», relativo a donde va. Devuelve los segundos y si es relativo.
pub fn parse_position(text: &str) -> Option<(f64, bool)> {
    let text = text.trim();
    let (sign, rest) = match text.as_bytes().first()? {
        b'+' => (1.0, &text[1..]),
        b'-' => (-1.0, &text[1..]),
        _ => (0.0, text),
    };
    let parts: Vec<&str> = rest.split(':').collect();
    if parts.len() > 3 || parts.iter().any(|p| p.is_empty()) {
        return None;
    }
    let mut seconds = 0.0;
    for (i, part) in parts.iter().enumerate() {
        let n: f64 = part.parse().ok().filter(|n: &f64| n.is_finite() && *n >= 0.0)?;
        // Los minutos y segundos que siguen a otro campo no pasan de 59.
        if i > 0 && n >= 60.0 {
            return None;
        }
        seconds = seconds * 60.0 + n;
    }
    Some(if sign == 0.0 { (seconds, false) } else { (sign * seconds, true) })
}

/// Dónde va la canción que suena y cuánto dura, en segundos. `None` si no suena nada o aún no
/// se sabe (mientras carga).
pub async fn position(mpv: &Mpv) -> Option<(f64, f64)> {
    let pos = mpv.get("time-pos").await.ok()?.as_f64()?;
    let duration = mpv.get("duration").await.ok()?.as_f64()?;
    Some((pos, duration))
}

/// Salta a un momento de la canción: absoluto, o relativo a donde va.
pub async fn seek(mpv: &Mpv, seconds: f64, relative: bool) -> Result<(), String> {
    let mode = if relative { "relative" } else { "absolute" };
    mpv.command(json!(["seek", seconds, mode])).await.map(drop)
}

/// Lee la cola del mpv en marcha.
pub async fn read(mpv: &Mpv, saved: &Playlist) -> Result<Vec<Entry>, String> {
    let playlist = mpv.get("playlist").await?;
    let ids = mpv.get(IDS_PROP).await.unwrap_or(Value::Null);
    let title = mpv.get("media-title").await.ok();
    Ok(build(&playlist, &ids, saved, title.as_ref().and_then(Value::as_str)))
}

/// ID de video de la canción que suena.
pub async fn current_video_id(mpv: &Mpv) -> Option<String> {
    let path = mpv.get("path").await.ok()?;
    let ids = mpv.get(IDS_PROP).await.unwrap_or(Value::Null);
    video_id_of(path.as_str()?, &ids)
}

/// El orden nuevo de la cola: en cada posición, el índice actual de la entrada que va ahí.
///
/// - Aleatorio: la que suena primero y detrás todas las demás barajadas (`below(n)`: un número
///   al azar en `0..n`).
/// - En orden: el de la lista guardada (`list`), siga sonando la que suena; las que no están en
///   ella van al final. Lo que viene después es la siguiente de la lista.
///
/// No se usa `playlist-unshuffle` de mpv: el motor cambia entradas por su URL precargada y mpv
/// pierde su lugar original.
pub fn shuffle_plan(
    ids: &[Option<String>],
    current: Option<usize>,
    list: &[String],
    shuffle: bool,
    mut below: impl FnMut(usize) -> usize,
) -> Vec<usize> {
    if shuffle {
        let mut rest: Vec<usize> = (0..ids.len()).filter(|&i| Some(i) != current).collect();
        for i in (1..rest.len()).rev() {
            rest.swap(i, below(i + 1));
        }
        current.into_iter().chain(rest).collect()
    } else {
        let place: std::collections::HashMap<&str, usize> =
            list.iter().enumerate().map(|(i, id)| (id.as_str(), i)).collect();
        let mut order: Vec<usize> = (0..ids.len()).collect();
        order.sort_by_key(|&i| ids[i].as_deref().and_then(|id| place.get(id)).copied().unwrap_or(usize::MAX));
        order
    }
}

/// Los `playlist-move` (desde, hasta) que llevan la cola al orden `plan`. Cada uno deja la
/// entrada justo en `hasta`: las anteriores ya están en su sitio.
pub fn moves(plan: &[usize]) -> Vec<(usize, usize)> {
    let mut now: Vec<usize> = (0..plan.len()).collect();
    let mut out = Vec::new();
    for (to, want) in plan.iter().enumerate() {
        let Some(from) = now.iter().position(|x| x == want) else { continue };
        if from != to {
            let item = now.remove(from);
            now.insert(to, item);
            out.push((from, to));
        }
    }
    out
}

/// Pide al motor que reproduzca en aleatorio o en orden.
pub async fn request_shuffle(mpv: &Mpv, on: bool) -> Result<(), String> {
    mpv.command(json!(["set_property", SHUFFLE_PROP, on])).await.map(drop)
}

/// Pide al motor que salte a la entrada `index` (desde 0).
pub async fn request_jump(mpv: &Mpv, index: usize) -> Result<(), String> {
    let mark = crate::praecursor::now_ms();
    mpv.command(json!(["set_property", JUMP_PROP, format!("{index}:{mark}")])).await.map(drop)
}

/// Pide al motor que deje resuelta la entrada `index` (desde 0), sin ponerla.
pub async fn request_prepare(mpv: &Mpv, index: usize) -> Result<(), String> {
    let mark = crate::praecursor::now_ms();
    mpv.command(json!(["set_property", PREPARE_PROP, format!("{index}:{mark}")])).await.map(drop)
}

/// Lee el índice de una petición de salto o de preparar (`"<índice>:<marca>"`).
pub fn parse_jump(value: &Value) -> Option<i64> {
    value.as_str()?.split(':').next()?.parse().ok()
}

/// Programa (o quita, con `None`) el temporizador del motor.
pub async fn set_sleep(mpv: &Mpv, minutes: Option<u64>) -> Result<u64, String> {
    let at = minutes.map_or(0, |m| crate::praecursor::now() + m * 60);
    mpv.command(json!(["set_property", SLEEP_PROP, at])).await.map(|_| at)
}

/// Segundos que faltan para que el temporizador detenga la música.
pub async fn sleep_remaining(mpv: &Mpv) -> Option<u64> {
    let at = mpv.get(SLEEP_PROP).await.ok()?.as_u64().filter(|&at| at > 0)?;
    Some(at.saturating_sub(crate::praecursor::now()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tabularium::Song;
    use std::collections::HashMap;

    #[test]
    fn arma_la_cola_con_titulos_e_ids() {
        let playlist = json!([
            {"filename": "https://music.youtube.com/watch?v=aaa"},
            {"filename": "https://rr1.googlevideo.com/videoplayback?x=1", "current": true, "playing": true},
            {"filename": "https://music.youtube.com/watch?v=ccc"},
            {"filename": "https://music.youtube.com/watch?v=ddd", "title": "De mpv"},
        ]);
        let ids = json!({"https://rr1.googlevideo.com/videoplayback?x=1": "bbb"});
        let saved = Playlist {
            titles: HashMap::from([("aaa".into(), "Primera".into()), ("bbb".into(), "Segunda".into())]),
            songs: HashMap::from([("bbb".into(), Song { artist: "Ella".into(), duration: 200 })]),
            ..Playlist::default()
        };
        let q = build(&playlist, &ids, &saved, Some("Título de mpv"));
        assert_eq!(q[0], Entry { video_id: Some("aaa".into()), title: "Primera".into(), ..Entry::default() });
        assert_eq!(
            q[1],
            Entry {
                video_id: Some("bbb".into()),
                title: "Segunda".into(),
                artist: "Ella".into(),
                duration: 200,
                current: true
            }
        );
        assert_eq!(q[2].title, "Canción 3");
        assert_eq!(q[3].title, "De mpv");
    }

    #[test]
    fn titulo_de_mpv_para_la_actual_si_no_esta_guardado() {
        let playlist = json!([{"filename": "https://music.youtube.com/watch?v=zzz", "current": true}]);
        let q = build(&playlist, &Value::Null, &Playlist::default(), Some("Suena ahora"));
        assert_eq!(q[0].title, "Suena ahora");
        let q = build(&playlist, &Value::Null, &Playlist::default(), Some("https://music.youtube.com/watch?v=zzz"));
        assert_eq!(q[0].title, "Canción 1");
    }

    #[test]
    fn busca_sin_tildes_ni_mayusculas() {
        let entry =
            |title: &str, artist: &str| Entry { title: title.into(), artist: artist.into(), ..Entry::default() };
        let list = [
            entry("Canción del Mariachi", "Antonio Banderas"),
            entry("La Leyenda Del Hada Y El Mago", "Rata Blanca"),
            entry("Estoy Bien", "PANTHER"),
        ];
        assert_eq!(search(&list, "cancion"), [0]);
        assert_eq!(search(&list, "CANCIÓN"), [0]);
        assert_eq!(search(&list, "rata"), [1], "también por artista");
        assert_eq!(search(&list, "hada mago"), [1], "todas las palabras, en cualquier orden");
        assert_eq!(search(&list, "hada bien"), Vec::<usize>::new());
        assert_eq!(search(&list, "  "), [0, 1, 2]);
    }

    #[test]
    fn busca_rapido_en_una_lista_grande() {
        let list: Vec<Entry> = (0..3301)
            .map(|i| Entry {
                title: format!("Canción número {i} (En Vivo) feat. Alguién Más"),
                artist: format!("Artista {i}"),
                ..Entry::default()
            })
            .collect();
        assert_eq!(search(&list, "numero 3300"), [3300]);
        // Una tecla no debería trabar la ventana. Cuenta la mejor de cinco pasadas: un pico de
        // carga del equipo no es lentitud de la búsqueda.
        let took = (0..5)
            .map(|_| {
                let start = std::time::Instant::now();
                search(&list, "numero 3300");
                start.elapsed()
            })
            .min()
            .unwrap();
        assert!(took.as_millis() < 50, "buscar en 3301 canciones tardó {took:?}");
    }

    #[test]
    fn momentos_de_la_cancion() {
        assert_eq!(parse_position("90"), Some((90.0, false)));
        assert_eq!(parse_position("1:30"), Some((90.0, false)));
        assert_eq!(parse_position("1:02:05"), Some((3725.0, false)));
        assert_eq!(parse_position("+10"), Some((10.0, true)));
        assert_eq!(parse_position("-1:00"), Some((-60.0, true)));
        assert_eq!(parse_position("0:07.5"), Some((7.5, false)));
        for bad in ["", "1:", "1:75", "a", "1:2:3:4", "--5", "inf"] {
            assert_eq!(parse_position(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn peticion_de_salto() {
        assert_eq!(parse_jump(&json!("12:1797391305123")), Some(12));
        assert_eq!(parse_jump(&json!("x")), None);
        assert_eq!(parse_jump(&Value::Null), None);
    }

    #[test]
    fn aleatorio_y_en_orden() {
        let list: Vec<String> = ["a", "b", "c", "d", "e"].iter().map(|s| s.to_string()).collect();
        let ids: Vec<Option<String>> = ["c", "a", "e", "b", "d"].iter().map(|s| Some(s.to_string())).collect();
        // En orden: el de la lista, sonando «e» (índice 2).
        let plan = shuffle_plan(&ids, Some(2), &list, false, |_| 0);
        assert_eq!(plan, vec![1, 3, 0, 4, 2], "a b c d e");
        // Aleatorio: la que suena primero y el resto barajado (con este «azar», rotado).
        let plan = shuffle_plan(&ids, Some(2), &list, true, |_| 0);
        assert_eq!(plan[0], 2);
        let mut rest = plan[1..].to_vec();
        rest.sort();
        assert_eq!(rest, vec![0, 1, 3, 4], "están todas, una vez");
        // Una que ya no está en la lista va al final.
        let ids = vec![Some("x".to_string()), Some("b".into()), None, Some("a".into())];
        assert_eq!(shuffle_plan(&ids, None, &list, false, |_| 0), vec![3, 1, 0, 2]);
    }

    #[test]
    fn movimientos_de_la_cola() {
        for plan in [vec![1, 3, 0, 4, 2], vec![0, 1, 2], vec![2, 1, 0], vec![4, 0, 3, 1, 2]] {
            let mut queue: Vec<usize> = (0..plan.len()).collect();
            // Como mpv: «playlist-move desde hasta» con desde > hasta deja la entrada en hasta.
            for (from, to) in moves(&plan) {
                assert!(from > to);
                let item = queue.remove(from);
                queue.insert(to, item);
            }
            assert_eq!(queue, plan);
        }
        assert!(moves(&[0, 1, 2]).is_empty(), "ya en orden: nada que mover");
    }
}
