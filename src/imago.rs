//! *Imago*: la imagen. Prepara la portada de la canción para la sala: un cuadrado nítido para la
//! funda y la etiqueta redonda del disco ya girada en cada fotograma.
//!
//! El renderizador por software de Slint no sabe girar imágenes (es lo que lo hace ligero), así
//! que el giro se calcula aquí una vez por canción: [`FRAMES`] etiquetas pequeñas, ~4 MB en
//! total, que la ventana alterna. Los surcos del disco son círculos y no hace falta girarlos.

use slint::{Rgba8Pixel, SharedPixelBuffer};

/// Decodifica una portada (JPEG). Fuera de la caché de imágenes de Slint: así no se queda en
/// memoria la miniatura grande, solo lo que se prepara a partir de ella.
pub fn decode(path: &std::path::Path) -> Option<SharedPixelBuffer<Rgba8Pixel>> {
    let image = image::open(path).ok()?.to_rgba8();
    let (w, h) = image.dimensions();
    Some(SharedPixelBuffer::clone_from_slice(image.as_raw(), w, h))
}

/// Fotogramas de una vuelta: a 33⅓ por segundo (6° cada uno) dan 33⅓ revoluciones por minuto.
/// Con 24 se notaban los saltos.
pub const FRAMES: usize = 60;

/// Recorta el cuadrado central de la portada y lo reduce a `side` px. Las miniaturas de YouTube
/// son 16:9 (a veces con franjas negras arriba y abajo hasta 4:3): el cuadrado mide lo que el
/// alto del contenido, `ancho × 9/16`.
pub fn square(src: &SharedPixelBuffer<Rgba8Pixel>, side: u32) -> SharedPixelBuffer<Rgba8Pixel> {
    let (w, h) = (src.width(), src.height());
    let crop = h.min(w * 9 / 16).max(1).min(w);
    let (x0, y0) = ((w - crop) / 2, (h - crop) / 2);
    let mut out = SharedPixelBuffer::<Rgba8Pixel>::new(side, side);
    let pixels = src.as_slice();
    let scale = crop as f32 / side as f32;
    let dst = out.make_mut_slice();
    for y in 0..side {
        for x in 0..side {
            // Promedio de los píxeles que caen en este (reducción de calidad, sin aliasing).
            let (sx0, sy0) = (x0 as f32 + x as f32 * scale, y0 as f32 + y as f32 * scale);
            let (sx1, sy1) = ((sx0 + scale).ceil() as u32, (sy0 + scale).ceil() as u32);
            let (mut r, mut g, mut b, mut n) = (0u32, 0u32, 0u32, 0u32);
            for sy in (sy0 as u32)..sy1.min(h).max(sy0 as u32 + 1) {
                for sx in (sx0 as u32)..sx1.min(w).max(sx0 as u32 + 1) {
                    let p = pixels[(sy.min(h - 1) * w + sx.min(w - 1)) as usize];
                    (r, g, b, n) = (r + p.r as u32, g + p.g as u32, b + p.b as u32, n + 1);
                }
            }
            let n = n.max(1);
            dst[(y * side + x) as usize] = Rgba8Pixel { r: (r / n) as u8, g: (g / n) as u8, b: (b / n) as u8, a: 255 };
        }
    }
    out
}

/// La etiqueta del disco: el cuadrado recortado en círculo, girado en [`FRAMES`] ángulos (en el
/// sentido de las agujas del reloj, como un tocadiscos).
pub fn label_frames(square: &SharedPixelBuffer<Rgba8Pixel>, size: u32) -> Vec<SharedPixelBuffer<Rgba8Pixel>> {
    (0..FRAMES).map(|i| rotated_label(square, size, i as f32 * std::f32::consts::TAU / FRAMES as f32)).collect()
}

fn rotated_label(src: &SharedPixelBuffer<Rgba8Pixel>, size: u32, angle: f32) -> SharedPixelBuffer<Rgba8Pixel> {
    let mut out = SharedPixelBuffer::<Rgba8Pixel>::new(size, size);
    let (sw, sh) = (src.width() as f32, src.height() as f32);
    let pixels = src.as_slice();
    let radius = size as f32 / 2.0;
    let (sin, cos) = (-angle).sin_cos();
    let scale = sw.min(sh) / size as f32;
    let dst = out.make_mut_slice();
    for y in 0..size {
        for x in 0..size {
            let (dx, dy) = (x as f32 + 0.5 - radius, y as f32 + 0.5 - radius);
            let distance = (dx * dx + dy * dy).sqrt();
            // Borde suave de un píxel.
            let coverage = (radius - distance + 0.5).clamp(0.0, 1.0);
            if coverage == 0.0 {
                continue;
            }
            // Gira hacia atrás para saber de dónde viene el píxel.
            let (rx, ry) = (dx * cos - dy * sin, dx * sin + dy * cos);
            let (sx, sy) = (sw / 2.0 + rx * scale - 0.5, sh / 2.0 + ry * scale - 0.5);
            let p = bilinear(pixels, src.width(), src.height(), sx, sy);
            // Píxel premultiplicado no: Slint espera RGBA normal en from_rgba8.
            dst[(y * size + x) as usize] = Rgba8Pixel { a: (coverage * 255.0) as u8, ..p };
        }
    }
    out
}

fn bilinear(pixels: &[Rgba8Pixel], w: u32, h: u32, x: f32, y: f32) -> Rgba8Pixel {
    let (x, y) = (x.clamp(0.0, (w - 1) as f32), y.clamp(0.0, (h - 1) as f32));
    let (x0, y0) = (x.floor() as u32, y.floor() as u32);
    let (x1, y1) = ((x0 + 1).min(w - 1), (y0 + 1).min(h - 1));
    let (fx, fy) = (x - x0 as f32, y - y0 as f32);
    let at = |x: u32, y: u32| pixels[(y * w + x) as usize];
    let mix = |a: u8, b: u8, c: u8, d: u8| {
        let top = a as f32 + (b as f32 - a as f32) * fx;
        let bottom = c as f32 + (d as f32 - c as f32) * fx;
        (top + (bottom - top) * fy).round() as u8
    };
    let (p00, p10, p01, p11) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
    Rgba8Pixel {
        r: mix(p00.r, p10.r, p01.r, p11.r),
        g: mix(p00.g, p10.g, p01.g, p11.g),
        b: mix(p00.b, p10.b, p01.b, p11.b),
        a: 255,
    }
}

/// Color del lomo de un disco en la estantería de la sala, siempre el mismo para cada canción:
/// tonos apagados de cartón, como los de una colección de verdad.
pub fn spine_color(id: &str) -> (u8, u8, u8) {
    const PALETTE: [(u8, u8, u8); 14] = [
        (0xe8, 0xdc, 0xc4), // crema
        (0xb5, 0x4a, 0x2c), // óxido
        (0x2f, 0x5d, 0x62), // azul petróleo
        (0xd8, 0xa1, 0x3c), // mostaza
        (0x24, 0x33, 0x5a), // marino
        (0x6b, 0x70, 0x3a), // oliva
        (0x7a, 0x26, 0x35), // borgoña
        (0x1d, 0x1b, 0x1a), // negro
        (0xc9, 0x6b, 0x3b), // naranja tostado
        (0x8f, 0xa3, 0x8a), // salvia
        (0x5a, 0x3d, 0x5c), // ciruela
        (0xa9, 0x9a, 0x86), // gris piedra
        (0x9c, 0x2f, 0x2f), // rojo
        (0x3e, 0x4a, 0x3c), // verde bosque
    ];
    // FNV-1a: estable entre versiones (a diferencia del hasher de la biblioteca estándar).
    let hash = id.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01b3));
    PALETTE[(hash % PALETTE.len() as u64) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, f: impl Fn(u32, u32) -> Rgba8Pixel) -> SharedPixelBuffer<Rgba8Pixel> {
        let mut b = SharedPixelBuffer::<Rgba8Pixel>::new(w, h);
        let px = b.make_mut_slice();
        for y in 0..h {
            for x in 0..w {
                px[(y * w + x) as usize] = f(x, y);
            }
        }
        b
    }

    #[test]
    fn recorta_el_cuadrado_del_contenido() {
        // 4:3 con franjas negras de 16:9 arriba y abajo: el cuadrado no debe tocarlas.
        let src = solid(480, 360, |_, y| {
            if (45..315).contains(&y) {
                Rgba8Pixel { r: 200, g: 10, b: 10, a: 255 }
            } else {
                Rgba8Pixel { r: 0, g: 0, b: 0, a: 255 }
            }
        });
        let sq = square(&src, 64);
        assert_eq!((sq.width(), sq.height()), (64, 64));
        assert!(sq.as_slice().iter().all(|p| p.r > 150), "sin franjas negras");
    }

    #[test]
    fn la_etiqueta_es_redonda_y_gira() {
        // Mitad izquierda roja, derecha azul: girada media vuelta, se invierten.
        let src = solid(64, 64, |x, _| {
            if x < 32 { Rgba8Pixel { r: 255, g: 0, b: 0, a: 255 } } else { Rgba8Pixel { r: 0, g: 0, b: 255, a: 255 } }
        });
        let frames = label_frames(&src, 32);
        assert_eq!(frames.len(), FRAMES);
        let at = |f: &SharedPixelBuffer<Rgba8Pixel>, x: u32, y: u32| f.as_slice()[(y * 32 + x) as usize];
        assert_eq!(at(&frames[0], 0, 0).a, 0, "las esquinas quedan transparentes");
        assert!(at(&frames[0], 8, 16).r > 200, "sin girar, la izquierda es roja");
        assert!(at(&frames[FRAMES / 2], 8, 16).b > 200, "media vuelta después, azul");
    }

    #[test]
    fn el_color_del_lomo_es_estable() {
        assert_eq!(spine_color("lmFPBG0wtYI"), spine_color("lmFPBG0wtYI"));
        let distinct: std::collections::HashSet<_> =
            ["a", "b", "c", "d", "e", "f", "g", "h"].iter().map(|id| spine_color(id)).collect();
        assert!(distinct.len() > 3, "colores variados");
    }
}
