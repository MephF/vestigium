#!/usr/bin/env python3
"""Genera los recursos de la sala de vinilos: el disco que gira y los efectos de sonido.

    python3 assets/generar-sala.py

- assets/sala/disco.svg (y disco.png, con rsvg-convert): un vinilo de surcos concéntricos, sin etiqueta. Los surcos son círculos,
  así que el disco se ve igual en cualquier ángulo: lo único que gira de verdad es la etiqueta
  con la portada (la ventana la dibuja encima). El brillo está quieto, como el de un disco real
  bajo una lámpara.
- La casa (pared, muebles, ventana) la genera assets/generar-casa.py.
- assets/sala/*.wav: sonidos cortos sintetizados aquí mismo (ruido filtrado y envolventes), sin
  grabaciones de terceros: funda.wav (el disco sale de su funda), guardar.wav (vuelve a ella) y
  aguja.wav (la aguja se posa y cruje el surco).

Solo usa la biblioteca estándar de Python y rsvg-convert (paquete librsvg). La semilla es fija: el resultado es siempre el mismo.
"""

import math
import subprocess
import random
import struct
import wave
from pathlib import Path

OUT = Path(__file__).resolve().parent / "sala"
RATE = 44100


def disco() -> str:
    size, c = 512, 256
    rings = []
    # Surcos: anillos finos, más juntos y algo irregulares, entre la etiqueta y el borde.
    rnd = random.Random(7)
    r = 104.0
    while r < 244:
        alpha = 0.05 + rnd.random() * 0.07
        rings.append(f'<circle cx="{c}" cy="{c}" r="{r:.1f}" fill="none" stroke="#fff" '
                     f'stroke-opacity="{alpha:.3f}" stroke-width="0.8"/>')
        r += 2.2 + rnd.random() * 1.6
    # Pistas: separaciones algo más oscuras y anchas entre canciones.
    for r in (140, 172, 206):
        rings.append(f'<circle cx="{c}" cy="{c}" r="{r}" fill="none" stroke="#000" stroke-opacity=".55" stroke-width="2.4"/>')
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 {size} {size}">
  <!-- Vinilo de la sala: surcos concéntricos, sin etiqueta. Generado por generar-sala.py -->
  <defs>
    <radialGradient id="cuerpo" cx=".5" cy=".5" r=".5">
      <stop offset=".38" stop-color="#151517"/><stop offset=".9" stop-color="#0d0d0f"/><stop offset="1" stop-color="#060607"/>
    </radialGradient>
    <linearGradient id="brillo" x1="0" y1="0" x2="1" y2="1">
      <stop offset=".18" stop-color="#ffd9a8" stop-opacity="0"/>
      <stop offset=".36" stop-color="#ffd9a8" stop-opacity=".13"/>
      <stop offset=".44" stop-color="#ffd9a8" stop-opacity="0"/>
      <stop offset=".6" stop-color="#ffd9a8" stop-opacity="0"/>
      <stop offset=".7" stop-color="#ffd9a8" stop-opacity=".07"/>
      <stop offset=".8" stop-color="#ffd9a8" stop-opacity="0"/>
    </linearGradient>
  </defs>
  <circle cx="{c}" cy="{c}" r="252" fill="url(#cuerpo)"/>
  {''.join(rings)}
  <circle cx="{c}" cy="{c}" r="250" fill="url(#brillo)"/>
  <circle cx="{c}" cy="{c}" r="251" fill="none" stroke="#000" stroke-width="2"/>
  <circle cx="{c}" cy="{c}" r="248.5" fill="none" stroke="#ffe2bf" stroke-opacity=".18" stroke-width="1.5"/>
  <circle cx="{c}" cy="{c}" r="98" fill="#0a0a0b"/>
</svg>
'''


def lowpass(xs, cutoff):
    a = 1 - math.exp(-2 * math.pi * cutoff / RATE)
    y, out = 0.0, []
    for x in xs:
        y += a * (x - y)
        out.append(y)
    return out


def highpass(xs, cutoff):
    low = lowpass(xs, cutoff)
    return [x - l for x, l in zip(xs, low)]


def envelope(n, attack, release, shape=1.0):
    out = []
    for i in range(n):
        t = i / n
        a = min(1.0, t / attack) if attack > 0 else 1.0
        r = min(1.0, (1 - t) / release) if release > 0 else 1.0
        out.append((a * r) ** shape)
    return out


def normalize(xs, peak_db):
    peak = max(abs(x) for x in xs) or 1.0
    gain = 10 ** (peak_db / 20) / peak
    return [x * gain for x in xs]


def write(name, xs):
    OUT.mkdir(exist_ok=True)
    with wave.open(str(OUT / name), "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(RATE)
        w.writeframes(b"".join(struct.pack("<h", int(max(-1, min(1, x)) * 32767)) for x in xs))


def slide(seconds, center, seed, peak_db):
    """Roce de cartón: ruido en una banda, que crece y se apaga, con un leve temblor."""
    rnd = random.Random(seed)
    n = int(seconds * RATE)
    noise = [rnd.uniform(-1, 1) for _ in range(n)]
    band = highpass(lowpass(noise, center * 1.8), center * 0.5)
    env = envelope(n, 0.25, 0.45, 1.6)
    wobble = [1 + 0.25 * math.sin(2 * math.pi * 9 * i / RATE + rnd.random() * 0.1) for i in range(n)]
    return normalize([b * e * w for b, e, w in zip(band, env, wobble)], peak_db)


def needle(seconds, seed, peak_db):
    """La aguja: un golpe grave y suave, y luego el crujido del surco que se apaga."""
    rnd = random.Random(seed)
    n = int(seconds * RATE)
    out = [0.0] * n
    # Golpe: seno grave que cae rápido.
    for i in range(int(0.09 * RATE)):
        t = i / RATE
        out[i] += 0.9 * math.sin(2 * math.pi * 70 * t) * math.exp(-t * 45)
    # Siseo de fondo, muy suave.
    hiss = highpass([rnd.uniform(-1, 1) for _ in range(n)], 2500)
    for i in range(n):
        out[i] += 0.035 * hiss[i]
    # Chasquidos: ráfagas cortas a ritmo irregular.
    i = int(0.05 * RATE)
    while i < n:
        length = rnd.randint(20, 90)
        amp = rnd.uniform(0.15, 0.6) * (1.6 if rnd.random() < 0.08 else 1)
        for k in range(length):
            if i + k < n:
                out[i + k] += amp * rnd.uniform(-1, 1) * math.exp(-k / (length / 4))
        i += int(rnd.expovariate(1 / 2600))
    fade = envelope(n, 0.0, 0.55, 1.3)
    return normalize([x * f for x, f in zip(out, fade)], peak_db)


def main():
    OUT.mkdir(exist_ok=True)
    (OUT / "disco.svg").write_text(disco())
    # El disco gira: la ventana lo repinta 13 veces por segundo y Slint vuelve a rasterizar un
    # SVG cada vez (~50 ms). En PNG solo se copia. 768 px: nítido hasta pantallas con escala 2.
    subprocess.run(["rsvg-convert", "-w", "768", "-h", "768", "-o", str(OUT / "disco.png"), str(OUT / "disco.svg")], check=True)
    write("funda.wav", slide(0.42, 1800, 1, -14))
    write("guardar.wav", slide(0.32, 1200, 2, -17))
    write("aguja.wav", needle(1.1, 3, -13))
    print("sala/: disco.svg, papel.svg, planta.svg, ventana.svg, lampara.svg, sillon.svg, funda.wav, guardar.wav, aguja.wav")


if __name__ == "__main__":
    main()
