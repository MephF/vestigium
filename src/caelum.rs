//! Caelum: el cielo que se ve por la ventana de la casa. Sigue la hora real del equipo: el sol
//! y la luna están donde estarían de verdad (con la fase real de la luna), el color del cielo
//! cambia del amanecer a la noche, cada día trae sus nubes, y de noche hay estrellas y alguna
//! estrella fugaz, muchas más en las noches de lluvia de meteoros. Muy de vez en cuando hay un
//! eclipse.
//!
//! Todo se dibuja aquí, en píxeles, y la ventana solo copia las imágenes: el cielo se rehace una
//! vez por minuto y las nubes cada diez, así que no cuesta nada mientras suena la música.

use slint::{Rgba8Pixel, SharedPixelBuffer};
use std::f64::consts::PI;

/// Un instante y un lugar: la hora del equipo y, a partir de su zona horaria, más o menos dónde está.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    /// Segundos desde 1970 (UTC).
    pub unix: i64,
    /// Diferencia con UTC de la hora local, en segundos.
    pub offset: i64,
    pub lat: f64,
    pub lon: f64,
}

impl Moment {
    /// La hora y el minuto locales, para el reloj de la pared.
    pub fn clock(&self) -> (i32, i32) {
        let local = (self.unix + self.offset).rem_euclid(86_400);
        ((local / 3600) as i32, (local / 60 % 60) as i32)
    }
}

/// Qué tapa al sol o a la luna.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Eclipse {
    None,
    /// La luna tapa el sol: se hace de noche a mediodía y se ve la corona.
    Solar,
    /// La sombra de la Tierra vuelve roja la luna llena.
    Lunar,
}

/// El estado del cielo en un instante.
#[derive(Clone, Copy, Debug)]
pub struct Sky {
    /// Altura del sol sobre el horizonte, en grados.
    pub sun_alt: f64,
    /// Dónde cae el sol a lo ancho de la ventana (0: izquierda, 1: derecha).
    pub sun_x: f64,
    pub moon_alt: f64,
    pub moon_x: f64,
    /// Fase de la luna: 0 nueva, 0,25 creciente, 0,5 llena, 0,75 menguante.
    pub phase: f64,
    /// 0 de día, 1 de noche cerrada.
    pub night: f64,
    /// Cuánto cielo tapan las nubes hoy (0–1).
    pub clouds: f64,
    /// Noche de lluvia de meteoros.
    pub shower: bool,
    pub eclipse: Eclipse,
    /// Número del día local (cambia a medianoche): semilla de las nubes y la ciudad.
    pub day: i64,
}

// ---- Dónde y cuándo -------------------------------------------------------------------------

/// Algunas zonas horarias y su ciudad (latitud, longitud). Para el resto, la longitud sale de la
/// diferencia horaria y la latitud se supone templada: el cielo se ve bien igual.
const PLACES: &[(&str, f64, f64)] = &[
    ("America/Bogota", 4.6, -74.1),
    ("America/Mexico_City", 19.4, -99.1),
    ("America/Lima", -12.0, -77.0),
    ("America/Caracas", 10.5, -66.9),
    ("America/Guayaquil", -2.2, -79.9),
    ("America/Santiago", -33.4, -70.7),
    ("America/Argentina/Buenos_Aires", -34.6, -58.4),
    ("America/Montevideo", -34.9, -56.2),
    ("America/La_Paz", -16.5, -68.1),
    ("America/Asuncion", -25.3, -57.6),
    ("America/Panama", 9.0, -79.5),
    ("America/Costa_Rica", 9.9, -84.1),
    ("America/Guatemala", 14.6, -90.5),
    ("America/Havana", 23.1, -82.4),
    ("America/Santo_Domingo", 18.5, -69.9),
    ("America/Puerto_Rico", 18.5, -66.1),
    ("America/New_York", 40.7, -74.0),
    ("America/Chicago", 41.9, -87.6),
    ("America/Los_Angeles", 34.1, -118.2),
    ("America/Sao_Paulo", -23.5, -46.6),
    ("Europe/Madrid", 40.4, -3.7),
    ("Europe/London", 51.5, -0.1),
    ("Europe/Paris", 48.9, 2.4),
    ("Europe/Berlin", 52.5, 13.4),
    ("Europe/Rome", 41.9, 12.5),
    ("Atlantic/Canary", 28.1, -15.4),
];

/// El nombre de la zona horaria del equipo (`America/Bogota`), si se sabe.
fn zone_name() -> Option<String> {
    if let Ok(tz) = std::env::var("TZ") {
        let tz = tz.trim_start_matches(':');
        if !tz.is_empty() && !tz.starts_with('/') {
            return Some(tz.to_owned());
        }
    }
    let link = std::fs::read_link("/etc/localtime").ok()?;
    let link = link.to_string_lossy();
    link.split_once("zoneinfo/").map(|(_, zone)| zone.to_owned())
}

/// Latitud y longitud aproximadas del equipo.
pub fn place(zone: Option<&str>, offset: i64) -> (f64, f64) {
    zone.and_then(|z| PLACES.iter().find(|(name, ..)| *name == z))
        .map(|&(_, lat, lon)| (lat, lon))
        .unwrap_or((if offset < 0 { 20.0 } else { 40.0 }, offset as f64 / 3600.0 * 15.0))
}

/// Ahora, en este equipo.
pub fn now() -> Moment {
    let unix =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    let t = unix as libc::time_t;
    let offset = if unsafe { libc::localtime_r(&t, &mut tm) }.is_null() { 0 } else { tm.tm_gmtoff };
    let (lat, lon) = place(zone_name().as_deref(), offset);
    Moment { unix, offset, lat, lon }
}

// ---- Astronomía (aproximada: basta para una ventana) ----------------------------------------

/// Días desde el mediodía del 1 de enero de 2000 (J2000).
fn days(unix: i64) -> f64 {
    unix as f64 / 86400.0 - 10957.5
}

fn deg(x: f64) -> f64 {
    x.to_radians()
}

/// Altura (grados) y ángulo horario (grados, negativo antes de pasar por el sur) de un astro con
/// esa ascensión recta y declinación (grados).
fn horizon(m: &Moment, ra: f64, dec: f64) -> (f64, f64) {
    let d = days(m.unix);
    let gmst = (280.460_618_37 + 360.985_647_366_29 * d).rem_euclid(360.0);
    let hour = (gmst + m.lon - ra + 180.0).rem_euclid(360.0) - 180.0;
    let (lat, dec) = (deg(m.lat), deg(dec));
    let alt = (lat.sin() * dec.sin() + lat.cos() * dec.cos() * deg(hour).cos()).asin().to_degrees();
    (alt, hour)
}

/// Ascensión recta y declinación de un punto de la eclíptica (grados).
fn ecliptic(d: f64, lon: f64, lat: f64) -> (f64, f64) {
    let e = deg(23.439 - 0.000_000_4 * d);
    let (l, b) = (deg(lon), deg(lat));
    let ra = (l.sin() * e.cos() - b.tan() * e.sin()).atan2(l.cos()).to_degrees();
    let dec = (b.sin() * e.cos() + b.cos() * e.sin() * l.sin()).asin().to_degrees();
    (ra, dec)
}

fn sun_longitude(d: f64) -> f64 {
    let l = 280.460 + 0.985_647_4 * d;
    let g = deg(357.528 + 0.985_600_3 * d);
    l + 1.915 * g.sin() + 0.020 * (2.0 * g).sin()
}

/// Fase de la luna (0 nueva, 0,5 llena), contando lunaciones desde una luna nueva conocida.
pub fn moon_phase(unix: i64) -> f64 {
    const NEW_MOON: f64 = 947_182_440.0; // 6 de enero de 2000, 18:14 UTC
    const SYNODIC: f64 = 29.530_588_853 * 86400.0;
    ((unix as f64 - NEW_MOON) / SYNODIC).rem_euclid(1.0)
}

/// Del ángulo horario a la posición en la ventana: sale por la izquierda, se pone por la derecha.
fn across(hour: f64) -> f64 {
    (0.5 + hour / 200.0).clamp(-0.2, 1.2)
}

/// Lluvias de meteoros del año (mes, primer día, último día).
const SHOWERS: &[(u32, u32, u32)] = &[
    (1, 2, 4),    // Cuadrántidas
    (4, 21, 23),  // Líridas
    (5, 5, 7),    // Eta Acuáridas
    (8, 11, 13),  // Perseidas
    (10, 20, 22), // Oriónidas
    (11, 16, 18), // Leónidas
    (12, 13, 15), // Gemínidas
];

/// Mes y día de un número de día (días desde 1970).
fn month_day(day: i64) -> (u32, u32) {
    // Algoritmo de Howard Hinnant (civil_from_days).
    let z = day + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (m, d)
}

/// Un número que parece al azar pero siempre es el mismo para la misma entrada.
fn hash(mut x: u64) -> u64 {
    x ^= x >> 33;
    x = x.wrapping_mul(0xff51_afd7_ed55_8ccd);
    x ^= x >> 33;
    x = x.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    x ^ (x >> 33)
}

fn unit(x: u64) -> f64 {
    (hash(x) >> 11) as f64 / (1u64 << 53) as f64
}

/// Cuánto cielo tapan las nubes ese día: casi siempre algo, a veces nada, a veces todo.
fn day_clouds(day: i64) -> f64 {
    let r = unit(day as u64 ^ 0xc10d);
    match r {
        r if r < 0.25 => 0.05,
        r if r < 0.65 => 0.3 + (r - 0.25) * 0.5,
        r if r < 0.9 => 0.55 + (r - 0.65) * 0.6,
        _ => 0.85,
    }
}

/// El cielo en ese momento. `eclipse` fuerza uno (la sorpresa de la ventana); si no, hay uno de
/// verdad rara vez: un día de cada ~300, a mediodía el solar o a medianoche el lunar con luna llena.
pub fn sky(m: &Moment, forced: Eclipse) -> Sky {
    let d = days(m.unix);
    let local = m.unix + m.offset;
    let day = local.div_euclid(86400);
    let sun_lon = sun_longitude(d);
    let (ra, dec) = ecliptic(d, sun_lon, 0.0);
    let (sun_alt, sun_hour) = horizon(m, ra, dec);
    let phase = moon_phase(m.unix);
    // La luna va por detrás del sol tanto como su fase (sin su inclinación de 5°: da igual aquí).
    let (mra, mdec) = ecliptic(d, sun_lon + phase * 360.0, 0.0);
    let (moon_alt, moon_hour) = horizon(m, mra, mdec);
    let (month, mday) = month_day(day);
    let shower = SHOWERS.iter().any(|&(mo, a, b)| mo == month && (a..=b).contains(&mday));
    let rare = unit(day as u64 ^ 0xec1) < 1.0 / 300.0;
    let hour = local.rem_euclid(86400) as f64 / 3600.0;
    let eclipse = match forced {
        Eclipse::None if rare && sun_alt > 20.0 && (12.0..12.5).contains(&hour) => Eclipse::Solar,
        Eclipse::None if rare && moon_alt > 10.0 && (0.0..0.75).contains(&hour) => Eclipse::Lunar,
        other => other,
    };
    let mut night = ((6.0 - sun_alt) / 18.0).clamp(0.0, 1.0);
    if eclipse == Eclipse::Solar {
        night = night.max(0.82);
    }
    Sky {
        sun_alt,
        sun_x: across(sun_hour),
        moon_alt,
        moon_x: across(moon_hour),
        phase: if eclipse == Eclipse::Lunar { 0.5 } else { phase },
        night,
        clouds: day_clouds(day),
        shower,
        eclipse,
        day,
    }
}

// ---- Colores --------------------------------------------------------------------------------

type Rgb = [f64; 3];

fn hex(c: u32) -> Rgb {
    [((c >> 16) & 255) as f64 / 255.0, ((c >> 8) & 255) as f64 / 255.0, (c & 255) as f64 / 255.0]
}

fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn smooth(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Color del cielo arriba (cenit) y junto al horizonte, según la altura del sol.
fn sky_colors(sun_alt: f64) -> (Rgb, Rgb) {
    // (altura del sol, cenit, horizonte)
    const KEYS: &[(f64, u32, u32)] = &[
        (-18.0, 0x03050d, 0x0a1024),
        (-10.0, 0x08112b, 0x1f2150),
        (-5.0, 0x15224e, 0x7a3d6e),
        (-1.0, 0x24407a, 0xe0705a),
        (3.0, 0x3561a6, 0xf4a463),
        (9.0, 0x3d78c4, 0xf2d3a0),
        (20.0, 0x3a7fd2, 0xb6d8f0),
        (45.0, 0x2f74cf, 0xc4e2f6),
    ];
    let first = KEYS[0];
    if sun_alt <= first.0 {
        return (hex(first.1), hex(first.2));
    }
    for w in KEYS.windows(2) {
        let (a, b) = (w[0], w[1]);
        if sun_alt <= b.0 {
            let t = smooth((sun_alt - a.0) / (b.0 - a.0));
            return (mix(hex(a.1), hex(b.1), t), mix(hex(a.2), hex(b.2), t));
        }
    }
    let last = KEYS[KEYS.len() - 1];
    (hex(last.1), hex(last.2))
}

/// Color de la luz que entra por la ventana a la habitación, y cuánta entra (0–1).
pub fn daylight(sky: &Sky) -> ([u8; 3], f64) {
    let (zenith, horizon) = sky_colors(sky.sun_alt);
    let c = mix(zenith, horizon, 0.55);
    let c = mix(c, [0.55, 0.58, 0.62], sky.clouds * 0.5);
    let amount = (1.0 - sky.night) * (1.0 - sky.clouds * 0.35);
    ([(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8], amount)
}

// ---- Dibujo ---------------------------------------------------------------------------------

struct Canvas {
    w: usize,
    h: usize,
    px: Vec<[f64; 4]>, // premultiplicado
}

impl Canvas {
    fn new(w: usize, h: usize) -> Self {
        Canvas { w, h, px: vec![[0.0; 4]; w * h] }
    }

    /// Pinta encima (color sin premultiplicar y opacidad).
    fn blend(&mut self, x: usize, y: usize, c: Rgb, a: f64) {
        if x >= self.w || y >= self.h || a <= 0.0 {
            return;
        }
        let a = a.min(1.0);
        let p = &mut self.px[y * self.w + x];
        for i in 0..3 {
            p[i] = c[i] * a + p[i] * (1.0 - a);
        }
        p[3] = a + p[3] * (1.0 - a);
    }

    /// Suma luz (para brillos y halos).
    fn add(&mut self, x: usize, y: usize, c: Rgb, a: f64) {
        if x >= self.w || y >= self.h || a <= 0.0 {
            return;
        }
        let p = &mut self.px[y * self.w + x];
        for i in 0..3 {
            p[i] = (p[i] + c[i] * a).min(1.0);
        }
        p[3] = (p[3] + a).min(1.0);
    }

    /// Un disco suavizado, con una función que da el color de cada punto (coordenadas -1..1).
    fn disc(&mut self, cx: f64, cy: f64, r: f64, mut shade: impl FnMut(f64, f64) -> Option<(Rgb, f64)>) {
        let (x0, x1) = ((cx - r - 1.0).max(0.0) as usize, ((cx + r + 2.0).max(0.0) as usize).min(self.w));
        let (y0, y1) = ((cy - r - 1.0).max(0.0) as usize, ((cy + r + 2.0).max(0.0) as usize).min(self.h));
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                let dist = (dx * dx + dy * dy).sqrt();
                let edge = (r - dist + 0.5).clamp(0.0, 1.0);
                if edge <= 0.0 {
                    continue;
                }
                if let Some((c, a)) = shade(dx / r, dy / r) {
                    self.blend(x, y, c, a * edge);
                }
            }
        }
    }

    /// Un halo de luz alrededor de un punto.
    fn glow(&mut self, cx: f64, cy: f64, r: f64, c: Rgb, strength: f64) {
        let (x0, x1) = ((cx - r).max(0.0) as usize, ((cx + r).max(0.0) as usize).min(self.w));
        let (y0, y1) = ((cy - r).max(0.0) as usize, ((cy + r).max(0.0) as usize).min(self.h));
        for y in y0..y1 {
            for x in x0..x1 {
                let (dx, dy) = (x as f64 - cx, y as f64 - cy);
                let t = 1.0 - (dx * dx + dy * dy).sqrt() / r;
                if t > 0.0 {
                    self.add(x, y, c, strength * t * t * t);
                }
            }
        }
    }

    fn finish(self) -> SharedPixelBuffer<Rgba8Pixel> {
        let mut out = SharedPixelBuffer::<Rgba8Pixel>::new(self.w as u32, self.h as u32);
        for (o, p) in out.make_mut_slice().iter_mut().zip(&self.px) {
            let a = p[3].clamp(0.0, 1.0);
            let un = |v: f64| if a > 0.0 { (v / a * 255.0).round().clamp(0.0, 255.0) as u8 } else { 0 };
            *o = Rgba8Pixel { r: un(p[0]), g: un(p[1]), b: un(p[2]), a: (a * 255.0).round() as u8 };
        }
        out
    }
}

/// Ruido suave (valor interpolado) que se repite cada `period` unidades en x.
fn noise(x: f64, y: f64, period: i64, seed: u64) -> f64 {
    let (xi, yi) = (x.floor() as i64, y.floor() as i64);
    let (fx, fy) = (x - xi as f64, y - yi as f64);
    let corner = |i: i64, j: i64| {
        let i = i.rem_euclid(period.max(1));
        unit(seed ^ (i as u64).wrapping_mul(0x9e37_79b9) ^ (j as u64).wrapping_mul(0x85eb_ca6b))
    };
    let (sx, sy) = (smooth(fx), smooth(fy));
    let top = corner(xi, yi) + (corner(xi + 1, yi) - corner(xi, yi)) * sx;
    let bottom = corner(xi, yi + 1) + (corner(xi + 1, yi + 1) - corner(xi, yi + 1)) * sx;
    top + (bottom - top) * sy
}

/// Ruido fractal: varias capas de `noise`, cada una el doble de fina.
fn fbm(x: f64, y: f64, period: i64, seed: u64, octaves: u32) -> f64 {
    let (mut sum, mut amp, mut norm, mut f) = (0.0, 0.5, 0.0, 1i64);
    for o in 0..octaves {
        sum += amp * noise(x * f as f64, y * f as f64, period * f, seed.wrapping_add(o as u64 * 7919));
        norm += amp;
        amp *= 0.5;
        f *= 2;
    }
    sum / norm
}

/// Altura sobre el horizonte (grados) → fila de la imagen. El horizonte queda a 3/4 del alto.
fn alt_to_y(alt: f64, h: f64) -> f64 {
    let horizon = h * 0.78;
    horizon - (alt / 75.0).clamp(-0.3, 1.0) * horizon * 0.86
}

/// El cielo de la ventana (sin nubes): degradado, estrellas, sol o luna, montañas y ciudad.
pub fn render(sky: &Sky, w: u32, h: u32) -> SharedPixelBuffer<Rgba8Pixel> {
    let (w, h) = (w.clamp(16, 2048) as usize, h.clamp(16, 2048) as usize);
    let (wf, hf) = (w as f64, h as f64);
    let mut c = Canvas::new(w, h);
    let (zenith, horizon) = sky_colors(sky.sun_alt);
    let grey = mix(zenith, [0.42, 0.45, 0.5], 0.0);
    let overcast = (sky.clouds - 0.6).max(0.0) * 1.6;
    let (mut zenith, mut horizon) =
        (mix(zenith, grey, overcast * 0.4), mix(horizon, mix(grey, horizon, 0.5), overcast * 0.4));
    if sky.eclipse == Eclipse::Solar {
        // A mediodía se hace de noche, con un atardecer en todo el horizonte.
        zenith = mix(zenith, hex(0x0b1533), 0.85);
        horizon = mix(horizon, hex(0xd9825a), 0.7);
    }
    let sun = (sky.sun_x * wf, alt_to_y(sky.sun_alt, hf));
    let scale = wf.min(hf);

    // Degradado, con el horizonte más claro del lado del sol al amanecer y al atardecer.
    let golden = (1.0 - (sky.sun_alt.abs() / 12.0)).clamp(0.0, 1.0);
    for y in 0..h {
        let t = smooth(y as f64 / (hf * 0.78));
        for x in 0..w {
            let mut col = mix(zenith, horizon, t.powf(1.4));
            if golden > 0.0 {
                let dx = (x as f64 - sun.0) / wf;
                let near = (1.0 - dx.abs() * 1.6).max(0.0) * t * t;
                col = mix(col, hex(0xffb36b), near * golden * 0.55);
            }
            c.blend(x, y, col, 1.0);
        }
    }

    // Estrellas, y una franja tenue de la Vía Láctea en las noches cerradas.
    let stars = sky.night.powf(1.6) * (1.0 - sky.clouds * 0.5);
    if stars > 0.02 {
        let seed = 0x57a2;
        let count = (wf * hf / 700.0) as u64;
        for i in 0..count {
            let x = unit(seed ^ (i * 3)) * wf;
            let y = unit(seed ^ (i * 3 + 1)) * hf * 0.74;
            let b = unit(seed ^ (i * 3 + 2));
            let size = if b > 0.97 {
                1.6
            } else if b > 0.85 {
                1.1
            } else {
                0.7
            };
            let tint = mix([1.0, 1.0, 1.0], if i % 7 == 0 { hex(0xffd9a8) } else { hex(0xcfe0ff) }, 0.5);
            let a = stars * (0.25 + b * 0.75) * (1.0 - y / (hf * 0.9));
            c.disc(x, y, size, |_, _| Some((tint, a)));
            if b > 0.985 {
                c.glow(x, y, 6.0, tint, a * 0.25);
            }
        }
        if sky.night > 0.85 {
            for y in 0..(h * 3 / 4) {
                for x in 0..w {
                    let band = ((x as f64 / wf) * 0.8 + (y as f64 / hf) * 0.6 - 0.75).abs();
                    if band < 0.18 {
                        let n = fbm(x as f64 / 22.0, y as f64 / 22.0, 1 << 20, 0x3a1, 4);
                        let a = (0.18 - band) / 0.18 * n * n * 0.18 * stars;
                        c.add(x, y, hex(0xbfc8ff), a);
                    }
                }
            }
        }
    }

    // La luna: su fase real, con mares, luz cenicienta en la parte oscura y un halo.
    if sky.moon_alt > -4.0 {
        let (mx, my) = (sky.moon_x * wf, alt_to_y(sky.moon_alt, hf));
        let r = scale * 0.065;
        let lit_amount = 0.5 - 0.5 * (2.0 * PI * sky.phase).cos();
        let blood = sky.eclipse == Eclipse::Lunar;
        let surface = if blood { hex(0xb8452a) } else { hex(0xf3ead2) };
        c.glow(
            mx,
            my,
            r * 5.0,
            if blood { hex(0x8a2a18) } else { hex(0xdfe6ff) },
            (0.12 + 0.2 * lit_amount) * sky.night,
        );
        let k = (2.0 * PI * sky.phase).cos();
        let waxing = sky.phase < 0.5;
        c.disc(mx, my, r, |x, y| {
            let half = (1.0 - y * y).max(0.0).sqrt();
            let lit = if waxing { x > k * half } else { x < -k * half };
            let mare = fbm((x + 3.0) * 2.2, (y + 5.0) * 2.2, 1 << 20, 0x300f, 3);
            let mare = ((mare - 0.45) * 2.4).clamp(0.0, 0.35);
            let rim = 1.0 - 0.25 * (x * x + y * y);
            let base = mix(surface, hex(0x8f8a7a), mare);
            let shade = [base[0] * rim, base[1] * rim, base[2] * rim];
            // De día la luna es pálida y la parte oscura no se ve.
            let day = 1.0 - sky.night;
            if lit || blood {
                Some((mix(shade, zenith, day * 0.45), 1.0 - day * 0.45))
            } else {
                Some((mix(zenith, shade, 0.12), 0.92 * (1.0 - day)))
            }
        });
    }

    // El sol: un disco blanco y cálido con su halo, más naranja y grande junto al horizonte.
    if sky.sun_alt > -3.0 {
        let r = scale * 0.055 * (1.0 + golden * 0.2);
        let core = mix(hex(0xfff6dc), hex(0xffa64a), golden);
        if sky.eclipse == Eclipse::Solar {
            // La corona, y la luna encima, negra.
            c.glow(sun.0, sun.1, r * 4.5, hex(0xe8eeff), 0.55);
            c.disc(sun.0, sun.1, r * 1.12, |_, _| Some((hex(0xfdfcf4), 0.95)));
            c.disc(sun.0 + r * 0.02, sun.1, r, |_, _| Some((hex(0x05060a), 1.0)));
            c.glow(sun.0 + r * 0.8, sun.1 - r * 0.6, r * 0.7, hex(0xffffff), 0.9);
        } else {
            c.glow(sun.0, sun.1, r * 9.0, core, 0.35 * (1.0 - sky.clouds * 0.5));
            c.glow(sun.0, sun.1, r * 3.0, hex(0xfffbe8), 0.55);
            c.disc(sun.0, sun.1, r, |_, _| Some((mix(hex(0xfffef6), core, 0.35), 1.0)));
        }
    }

    // Montañas a lo lejos (dos capas, la de atrás más clara por la bruma) y la ciudad al pie,
    // con ventanas que se encienden al caer la noche.
    let haze = mix(horizon, zenith, 0.25);
    let dark = mix(zenith, hex(0x02030a), 0.55);
    for (layer, seed, top, amp, tint) in [(0, 0x7001u64, 0.62, 0.1, 0.55), (1, 0x7002, 0.7, 0.07, 0.8)] {
        let col = mix(haze, dark, tint);
        for x in 0..w {
            let n = fbm(x as f64 / (wf / 3.0), layer as f64 * 10.0, 1 << 20, seed, 4);
            let ridge = hf * (top + amp - n * amp * 2.0);
            for y in (ridge.max(0.0) as usize)..h {
                let a = (y as f64 - ridge + 1.0).clamp(0.0, 1.0);
                c.blend(x, y, col, a);
            }
        }
    }
    let city = mix(mix(dark, hex(0x020308), 0.6), mix(haze, dark, 0.7), 1.0 - sky.night);
    let lights = sky.night.powf(0.8);
    let mut x = 0.0;
    let mut i = 0u64;
    let seed = 0xc17e ^ (sky.day as u64).wrapping_mul(3);
    while x < wf {
        let bw = (0.04 + unit(0xc17e ^ (i * 5)) * 0.07) * wf;
        let bh = (0.04 + unit(0xc17e ^ (i * 5 + 1)).powf(2.0) * 0.16) * hf;
        let top = hf - bh;
        for y in (top.max(0.0) as usize)..h {
            for xx in (x as usize)..((x + bw) as usize).min(w) {
                c.blend(xx, y, city, 1.0);
            }
        }
        if lights > 0.05 {
            let mut wy = top + 4.0;
            let mut row = 0u64;
            while wy < hf - 3.0 {
                let mut wx = x + 3.0;
                let mut col = 0u64;
                while wx < x + bw - 4.0 {
                    let on = unit(seed ^ i << 20 ^ row << 10 ^ col);
                    if on < 0.3 * lights {
                        let warm = if on < 0.06 { hex(0xbfe3ff) } else { hex(0xffcc7a) };
                        for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2), (1, 2)] {
                            c.blend(wx as usize + dx, wy as usize + dy, warm, 0.85 * lights);
                        }
                    }
                    wx += 5.0;
                    col += 1;
                }
                wy += 7.0;
                row += 1;
            }
        }
        x += bw + unit(0xc17e ^ (i * 5 + 2)) * 3.0;
        i += 1;
    }
    c.finish()
}

/// Las nubes del día, en una tira que se repite a lo ancho (la ventana la desplaza despacio).
/// Iluminadas desde el lado del sol: blancas de día, rosas y naranjas al atardecer, grises
/// azuladas de noche.
pub fn clouds(sky: &Sky, w: u32, h: u32) -> SharedPixelBuffer<Rgba8Pixel> {
    let (w, h) = (w.clamp(16, 4096) as usize, h.clamp(16, 2048) as usize);
    let mut c = Canvas::new(w, h);
    let golden = (1.0 - (sky.sun_alt.abs() / 12.0)).clamp(0.0, 1.0);
    let (zenith, horizon) = sky_colors(sky.sun_alt);
    let day = 1.0 - sky.night;
    let lit = mix(mix(hex(0x5a6480), hex(0xffffff), day), hex(0xffb38a), golden * 0.8);
    let shade = mix(mix(hex(0x1a1f33), hex(0x9aa6b8), day), mix(hex(0x8a4f6a), horizon, 0.3), golden * 0.6);
    let shade = mix(shade, zenith, 0.25);
    let threshold = 0.62 - sky.clouds * 0.32;
    let cell = (h as f64 / 2.2).max(8.0);
    let period = (w as f64 / cell).round().max(1.0) as i64;
    let seed = (sky.day as u64).wrapping_mul(0x9e37) ^ 0xc1;
    for y in 0..h {
        // Más nubes arriba que junto al horizonte; ninguna sobre las montañas.
        let fade = 1.0 - smooth((y as f64 / h as f64 - 0.55) / 0.3);
        for x in 0..w {
            let (u, v) = (x as f64 / w as f64 * period as f64, y as f64 / cell);
            let n = fbm(u, v * 1.8, period, seed, 5);
            let d = ((n - threshold) / 0.18).clamp(0.0, 1.0) * fade;
            if d <= 0.0 {
                continue;
            }
            // La luz llega desde arriba: la parte baja de cada nube, más oscura.
            let below = fbm(u, (v + 0.12) * 1.8, period, seed, 5);
            let light = (0.55 + (n - below) * 6.0).clamp(0.0, 1.0);
            c.blend(x, y, mix(shade, lit, light), d * 0.92);
        }
    }
    c.finish()
}

/// Una estrella fugaz: una estela en diagonal que se apaga hacia atrás (la cabeza abajo a la derecha).
pub fn meteor(w: u32, h: u32) -> SharedPixelBuffer<Rgba8Pixel> {
    let (w, h) = (w.max(8) as usize, h.max(4) as usize);
    let mut c = Canvas::new(w, h);
    let steps = w * 3;
    for i in 0..steps {
        let t = i as f64 / steps as f64;
        let (x, y) = (t * (w as f64 - 3.0) + 1.0, t * (h as f64 - 3.0) + 1.0);
        let a = t.powf(2.2);
        c.disc(x, y, 0.6 + t * 0.9, |_, _| Some((mix(hex(0x9fc4ff), hex(0xffffff), t), a * 0.5)));
    }
    c.glow(w as f64 - 2.5, h as f64 - 2.5, 5.0, hex(0xffffff), 0.6);
    c.finish()
}

// ---- El reloj de la ventana -----------------------------------------------------------------

/// Lo que la ventana tiene que hacer en este segundo.
pub struct Tick {
    pub sky: Sky,
    /// Dónde está el sol en el vidrio (0–1), si se ve.
    pub sun: Option<(f64, f64)>,
    /// Una estrella fugaz nueva, desde ese punto del vidrio (0–1).
    pub meteor: Option<(f64, f64)>,
    /// Hay que volver a dibujar el cielo (cambió el minuto o el tamaño).
    pub redraw_sky: bool,
    /// Hay que volver a dibujar las nubes (cada diez minutos, o cambió el tamaño).
    pub redraw_clouds: bool,
}

/// Lleva la cuenta de cuándo redibujar, las estrellas fugaces y el secreto del sol: cinco
/// clics seguidos en él traen un eclipse de dos minutos (de luna, si es de noche).
#[derive(Default)]
pub struct Driver {
    minute: i64,
    size: (u32, u32),
    cloud_slot: i64,
    cloud_size: (u32, u32),
    clicks: Vec<i64>,
    forced: Option<(Eclipse, i64)>,
    seed: u64,
    last_eclipse: bool,
}

impl Driver {
    /// Llamar una vez por segundo con la hora y el tamaño del vidrio en píxeles.
    pub fn tick(&mut self, m: &Moment, w: u32, h: u32) -> Tick {
        let forced = match self.forced {
            Some((kind, until)) if m.unix < until => kind,
            _ => {
                self.forced = None;
                Eclipse::None
            }
        };
        let sky = sky(m, forced);
        let eclipse = sky.eclipse != Eclipse::None;
        let minute = m.unix.div_euclid(60);
        let slot = m.unix.div_euclid(600);
        let redraw_sky =
            w > 0 && h > 0 && (minute != self.minute || (w, h) != self.size || eclipse != self.last_eclipse);
        let redraw_clouds =
            w > 0 && h > 0 && (slot != self.cloud_slot || (w, h) != self.cloud_size || eclipse != self.last_eclipse);
        if redraw_sky {
            self.minute = minute;
            self.size = (w, h);
        }
        if redraw_clouds {
            self.cloud_slot = slot;
            self.cloud_size = (w, h);
        }
        self.last_eclipse = eclipse;
        // Estrellas fugaces: una cada ~40 s de noche; en las lluvias de meteoros, una cada ~5 s.
        self.seed = self.seed.wrapping_add(1);
        let roll = unit(self.seed ^ m.unix as u64 ^ 0x5ee7);
        let rate = if sky.shower { 1.0 / 5.0 } else { 1.0 / 40.0 };
        let meteor = (sky.night > 0.7 && roll < rate * (1.0 - sky.clouds * 0.6))
            .then(|| (unit(self.seed ^ 0xa1 ^ m.unix as u64) * 0.7, unit(self.seed ^ 0xb2 ^ m.unix as u64) * 0.35));
        let sun = (sky.sun_alt > -3.0 && h > 0).then(|| (sky.sun_x, alt_to_y(sky.sun_alt, h as f64) / h as f64));
        Tick { sky, sun, meteor, redraw_sky, redraw_clouds }
    }

    /// Un clic en el sol. Devuelve true si con él empieza el eclipse.
    pub fn sun_clicked(&mut self, m: &Moment) -> bool {
        let now = m.unix * 1000;
        self.clicks.retain(|&t| now - t < 4000);
        self.clicks.push(now);
        if self.clicks.len() >= 5 && self.forced.is_none() {
            self.clicks.clear();
            let sky = sky(m, Eclipse::None);
            let kind = if sky.sun_alt > 0.0 { Eclipse::Solar } else { Eclipse::Lunar };
            self.forced = Some((kind, m.unix + 120));
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(utc: &str, offset_h: i64, lat: f64, lon: f64) -> Moment {
        // "AAAA-MM-DD HH:MM" en UTC.
        let (date, time) = utc.split_once(' ').unwrap();
        let p: Vec<i64> = date.split('-').chain(time.split(':')).map(|s| s.parse().unwrap()).collect();
        let (y, m, d) = (p[0], p[1], p[2]);
        let (y2, m2) = if m <= 2 { (y - 1, m + 9) } else { (y, m - 3) };
        let era = y2.div_euclid(400);
        let yoe = y2 - era * 400;
        let doy = (153 * m2 + 2) / 5 + d - 1;
        let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
        let days = era * 146_097 + doe - 719_468;
        Moment { unix: days * 86400 + p[3] * 3600 + p[4] * 60, offset: offset_h * 3600, lat, lon }
    }

    #[test]
    fn el_sol_sale_y_se_pone_en_bogota() {
        let bogota = |utc| sky(&at(utc, -5, 4.6, -74.1), Eclipse::None);
        // Mediodía local (17:00 UTC): alto y en el centro. Medianoche: bajo tierra.
        let noon = bogota("2026-12-17 17:00");
        assert!(noon.sun_alt > 55.0, "{}", noon.sun_alt);
        assert!((noon.sun_x - 0.5).abs() < 0.1, "{}", noon.sun_x);
        assert_eq!(noon.night, 0.0);
        let midnight = bogota("2026-12-18 05:00");
        assert!(midnight.sun_alt < -50.0);
        assert_eq!(midnight.night, 1.0);
        // A las 6 de la mañana está saliendo por la izquierda; a las 6 de la tarde, poniéndose a la derecha.
        let dawn = bogota("2026-12-17 11:00");
        assert!(dawn.sun_alt.abs() < 6.0 && dawn.sun_x < 0.1, "{dawn:?}");
        let dusk = bogota("2026-12-17 23:00");
        assert!(dusk.sun_alt.abs() < 6.0 && dusk.sun_x > 0.9, "{dusk:?}");
    }

    #[test]
    fn la_hora_del_reloj() {
        // 2026-12-17 20:35 UTC son las 15:35 en Bogotá (UTC−5).
        let m = Moment { unix: 1_797_539_700, offset: -5 * 3600, lat: 4.6, lon: -74.1 };
        assert_eq!(m.clock(), (15, 35));
        assert_eq!(Moment { unix: 60, offset: -3600, ..m }.clock(), (23, 1), "antes de medianoche UTC");
    }

    #[test]
    fn fases_de_la_luna() {
        // Luna llena el 24 de diciembre de 2026 (01:28 UTC) y nueva el 9 (00:52 UTC).
        let full = moon_phase(at("2026-12-24 01:28", 0, 0.0, 0.0).unix);
        assert!((full - 0.5).abs() < 0.02, "{full}");
        let new = moon_phase(at("2026-12-09 00:52", 0, 0.0, 0.0).unix);
        assert!(new < 0.02 || new > 0.98, "{new}");
    }

    #[test]
    fn lluvias_de_meteoros_y_dias() {
        assert_eq!(month_day(at("2026-12-14 12:00", 0, 0.0, 0.0).unix.div_euclid(86400)), (12, 14));
        assert!(sky(&at("2026-12-14 07:00", -5, 4.6, -74.1), Eclipse::None).shower, "Gemínidas");
        assert!(!sky(&at("2026-12-20 07:00", -5, 4.6, -74.1), Eclipse::None).shower);
    }

    #[test]
    fn el_reloj_redibuja_solo_cuando_toca() {
        let mut d = Driver::default();
        let m = at("2026-12-17 17:00", -5, 4.6, -74.1);
        let t = d.tick(&m, 300, 200);
        assert!(t.redraw_sky && t.redraw_clouds);
        assert!(t.sun.is_some(), "a mediodía se ve el sol");
        let t = d.tick(&Moment { unix: m.unix + 1, ..m }, 300, 200);
        assert!(!t.redraw_sky && !t.redraw_clouds, "el mismo minuto no se redibuja");
        let t = d.tick(&Moment { unix: m.unix + 61, ..m }, 300, 200);
        assert!(t.redraw_sky && !t.redraw_clouds, "otro minuto: solo el cielo");
        // Cinco clics en el sol: eclipse.
        for _ in 0..4 {
            assert!(!d.sun_clicked(&Moment { unix: m.unix + 62, ..m }));
        }
        assert!(d.sun_clicked(&Moment { unix: m.unix + 63, ..m }));
        let t = d.tick(&Moment { unix: m.unix + 67, ..m }, 300, 200);
        assert_eq!(t.sky.eclipse, Eclipse::Solar);
        assert!(t.redraw_sky, "el eclipse se dibuja al momento");
        let t = d.tick(&Moment { unix: m.unix + 67 + 130, ..m }, 300, 200);
        assert_eq!(t.sky.eclipse, Eclipse::None, "y se acaba");
    }

    #[test]
    fn zonas_horarias() {
        assert_eq!(place(Some("America/Bogota"), -5 * 3600), (4.6, -74.1));
        let (lat, lon) = place(Some("Asia/Tokyo"), 9 * 3600);
        assert_eq!((lat, lon), (40.0, 135.0));
    }

    #[test]
    fn dibuja_sin_salirse() {
        for utc in ["2026-12-17 17:00", "2026-12-17 23:10", "2026-12-18 05:00"] {
            let s = sky(&at(utc, -5, 4.6, -74.1), Eclipse::None);
            let img = render(&s, 120, 160);
            assert_eq!((img.width(), img.height()), (120, 160));
            assert!(img.as_slice().iter().all(|p| p.a == 255), "el cielo es opaco");
            let cl = clouds(&Sky { clouds: 0.9, ..s }, 240, 100);
            assert!(cl.as_slice().iter().any(|p| p.a > 0), "un día nublado tiene nubes");
        }
        let eclipse = sky(&at("2026-12-17 17:00", -5, 4.6, -74.1), Eclipse::Solar);
        assert!(eclipse.night > 0.8, "el eclipse oscurece el cielo");
        let _ = meteor(60, 30);
    }
}
