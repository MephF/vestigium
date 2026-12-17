#!/usr/bin/env python3
"""Genera los recursos de la sala de vinilos: el disco que gira y los efectos de sonido.

    python3 assets/generar-sala.py

- assets/sala/disco.svg (y disco.png, con rsvg-convert): un vinilo de surcos concéntricos, sin etiqueta. Los surcos son círculos,
  así que el disco se ve igual en cualquier ángulo: lo único que gira de verdad es la etiqueta
  con la portada (la ventana la dibuja encima). El brillo está quieto, como el de un disco real
  bajo una lámpara.
- assets/sala/papel.svg y planta.svg: el papel de pared (en mosaico) y una planta.
- assets/sala/ventana.svg, lampara.svg y sillon.svg: el salón del inicio (una ventana de noche
  con cortinas, una lámpara de pie encendida y un sillón).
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


def papel() -> str:
    """Papel de pared en mosaico: rayas finas y un motivo de hojas muy tenue, en tonos cálidos."""
    return '''<svg xmlns="http://www.w3.org/2000/svg" width="56" height="112" viewBox="0 0 56 112">
  <!-- Papel de pared de la sala (se repite). Generado por generar-sala.py -->
  <rect width="56" height="112" fill="#000" fill-opacity="0"/>
  <rect x="0" width="1" height="112" fill="#ffd9a8" fill-opacity=".05"/>
  <rect x="27.5" width="1" height="112" fill="#ffd9a8" fill-opacity=".025"/>
  <g fill="#ffd9a8" fill-opacity=".03">
    <path d="M28 14c6 6 6 14 0 20c-6-6-6-14 0-20z"/>
    <path d="M28 34c-7 1-12-3-14-9c7-1 12 3 14 9z"/>
    <path d="M28 34c7 1 12-3 14-9c-7-1-12 3-14 9z"/>
    <path d="M0 70c6 6 6 14 0 20c-6-6-6-14 0-20z"/>
    <path d="M56 70c6 6 6 14 0 20c-6-6-6-14 0-20z"/>
  </g>
</svg>
'''


def planta() -> str:
    """Un poto en su maceta de barro, con ramas que cuelgan por el borde del mueble."""
    rnd = random.Random(11)
    leaves = []

    def leaf(x, y, angle, size, shade):
        greens = ["#3f7d4a", "#4f9157", "#2f6a3c", "#5aa060", "#376f40"]
        color = greens[shade % len(greens)]
        leaves.append(
            f'<g transform="translate({x:.1f} {y:.1f}) rotate({angle:.0f}) scale({size:.2f})">'
            f'<path d="M0 0C-9-4-14-14-10-22C-6-28 0-25 0-20C0-25 6-28 10-22C14-14 9-4 0 0z" fill="{color}"/>'
            f'<path d="M0-2L0-19" stroke="#1f4a2a" stroke-opacity=".55" stroke-width="1"/></g>'
        )

    # Hojas de la mata, sobre la maceta.
    for i in range(16):
        a = -80 + i * 10 + rnd.uniform(-6, 6)
        r = 18 + rnd.uniform(0, 26)
        x = 100 + r * math.sin(math.radians(a))
        y = 128 - abs(r * math.cos(math.radians(a))) * 0.8 - rnd.uniform(0, 6)
        leaf(x, y, a + rnd.uniform(-20, 20), rnd.uniform(0.8, 1.15), i)
    # Ramas que cuelgan a los lados.
    vines = []
    for side, length in ((-1, 9), (1, 6)):
        px, py = 100 + side * 26, 128
        path = [f"M{px} {py}"]
        for k in range(length):
            px += side * rnd.uniform(4, 9)
            py += rnd.uniform(9, 14)
            path.append(f"L{px:.1f} {py:.1f}")
            leaf(px, py + 4, 180 + side * rnd.uniform(10, 40), rnd.uniform(0.6, 0.85), k + (side > 0))
        vines.append(f'<path d="{" ".join(path)}" fill="none" stroke="#2f6a3c" stroke-width="1.6"/>')
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="200" height="260" viewBox="0 0 200 260">
  <!-- Planta de la sala. Generado por generar-sala.py -->
  <defs>
    <linearGradient id="barro" x1="0" x2="1">
      <stop offset="0" stop-color="#9a4f2e"/><stop offset=".55" stop-color="#c06a3e"/><stop offset="1" stop-color="#7d3f24"/>
    </linearGradient>
  </defs>
  {"".join(vines)}
  <path d="M72 128H128L122 176H78Z" fill="url(#barro)"/>
  <rect x="68" y="120" width="64" height="12" rx="2" fill="#b0603a"/>
  <rect x="68" y="120" width="64" height="3" rx="1.5" fill="#d9895a" fill-opacity=".6"/>
  <ellipse cx="100" cy="122" rx="28" ry="3" fill="#3a2418"/>
  {"".join(leaves)}
</svg>
'''


def ventana() -> str:
    """Una ventana de noche con cortinas de terciopelo: cielo, luna y la ciudad a lo lejos."""
    rnd = random.Random(23)
    stars = []
    for _ in range(22):
        x, y = rnd.uniform(48, 192), rnd.uniform(48, 200)
        if (x - 150) ** 2 + (y - 96) ** 2 < 30 ** 2:
            continue
        stars.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="{rnd.uniform(0.5, 1.3):.2f}" fill="#fff" '
                     f'fill-opacity="{rnd.uniform(0.35, 0.9):.2f}"/>')
    city = []
    x = 44.0
    while x < 196:
        w = rnd.uniform(10, 24)
        h = rnd.uniform(18, 62)
        top = 286 - h
        city.append(f'<rect x="{x:.1f}" y="{top:.1f}" width="{w:.1f}" height="{h:.1f}" fill="#070b14"/>')
        for wy in range(int(top) + 5, 282, 7):
            for wx in range(int(x) + 3, int(x + w) - 3, 5):
                if rnd.random() < 0.22:
                    city.append(f'<rect x="{wx}" y="{wy}" width="2" height="3" fill="#ffc96e" '
                                f'fill-opacity="{rnd.uniform(0.45, 0.9):.2f}"/>')
        x += w + rnd.uniform(0, 3)
    curtain = ('M6 18L80 18C72 92 48 170 42 212C50 252 62 300 66 338L2 338'
               'C4 292 8 252 8 212C6 150 6 82 6 18Z')
    rings = "".join(f'<circle cx="{10 + i * 11}" cy="16" r="3.2" fill="none" stroke="#c9a45f" stroke-width="1.4"/>'
                    for i in range(7))
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="240" height="340" viewBox="0 0 240 340">
  <!-- Ventana del salón. Generado por generar-sala.py -->
  <defs>
    <linearGradient id="cielo" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#08101e"/><stop offset=".65" stop-color="#18294a"/><stop offset="1" stop-color="#3b3a58"/>
    </linearGradient>
    <radialGradient id="halo"><stop offset="0" stop-color="#f6e7c1" stop-opacity=".32"/><stop offset="1" stop-color="#f6e7c1" stop-opacity="0"/></radialGradient>
    <linearGradient id="reflejo" x1="0" y1="0" x2="1" y2="1">
      <stop offset=".25" stop-color="#fff" stop-opacity="0"/><stop offset=".4" stop-color="#fff" stop-opacity=".06"/>
      <stop offset=".5" stop-color="#fff" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="tela" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="13" y2="0" spreadMethod="reflect">
      <stop offset="0" stop-color="#3f1015"/><stop offset=".55" stop-color="#6e2128"/><stop offset="1" stop-color="#8a3036"/>
    </linearGradient>
    <linearGradient id="sombra-tela" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#000" stop-opacity=".35"/><stop offset=".25" stop-color="#000" stop-opacity="0"/>
      <stop offset=".8" stop-color="#000" stop-opacity="0"/><stop offset="1" stop-color="#000" stop-opacity=".3"/>
    </linearGradient>
    <linearGradient id="laton" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#e2c27a"/><stop offset="1" stop-color="#8a6a3a"/>
    </linearGradient>
    <clipPath id="vidrio"><rect x="44" y="44" width="152" height="242"/></clipPath>
  </defs>
  <rect x="34" y="34" width="172" height="262" rx="3" fill="#3f281b"/>
  <g clip-path="url(#vidrio)">
    <rect x="44" y="44" width="152" height="242" fill="url(#cielo)"/>
    {"".join(stars)}
    <circle cx="150" cy="96" r="52" fill="url(#halo)"/>
    <circle cx="150" cy="96" r="15" fill="#f1e3bd"/>
    <circle cx="145" cy="92" r="3.5" fill="#d9c79c" fill-opacity=".6"/>
    <circle cx="155" cy="101" r="2.5" fill="#d9c79c" fill-opacity=".5"/>
    {"".join(city)}
    <rect x="44" y="44" width="152" height="242" fill="url(#reflejo)"/>
  </g>
  <rect x="117" y="44" width="6" height="242" fill="#4a3020"/>
  <rect x="44" y="150" width="152" height="6" fill="#4a3020"/>
  <rect x="38" y="38" width="164" height="254" fill="none" stroke="#000" stroke-opacity=".35" stroke-width="2"/>
  <rect x="26" y="290" width="188" height="11" rx="2" fill="#6b4427"/>
  <rect x="26" y="290" width="188" height="2.5" rx="1" fill="#a87650" fill-opacity=".7"/>
  <g>
    <path d="{curtain}" fill="url(#tela)"/>
    <path d="{curtain}" fill="url(#sombra-tela)"/>
    <rect x="6" y="206" width="38" height="9" rx="3" fill="#b8924f" transform="rotate(-6 25 210)"/>
  </g>
  <g transform="translate(240 0) scale(-1 1)">
    <path d="{curtain}" fill="url(#tela)"/>
    <path d="{curtain}" fill="url(#sombra-tela)"/>
    <rect x="6" y="206" width="38" height="9" rx="3" fill="#b8924f" transform="rotate(-6 25 210)"/>
  </g>
  {rings}
  <g transform="translate(240 0) scale(-1 1)">{rings}</g>
  <rect x="0" y="11" width="240" height="5" rx="2.5" fill="url(#laton)"/>
  <circle cx="4" cy="13.5" r="5" fill="url(#laton)"/>
  <circle cx="236" cy="13.5" r="5" fill="url(#laton)"/>
</svg>
'''


def lampara() -> str:
    """Una lámpara de pie encendida, con pantalla de tela."""
    pleats = "".join(f'<path d="M{50 + i * 6} 30L{26 + i * 11} 118" stroke="#8a6a3a" stroke-opacity=".12" stroke-width="1"/>'
                     for i in range(11))
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="160" height="480" viewBox="0 0 160 480">
  <!-- Lámpara de pie del salón. Generado por generar-sala.py -->
  <defs>
    <linearGradient id="pantalla" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#cdb184"/><stop offset=".7" stop-color="#f0d9a8"/><stop offset="1" stop-color="#ffe9bd"/>
    </linearGradient>
    <linearGradient id="laton" x1="0" x2="1">
      <stop offset="0" stop-color="#7a5c30"/><stop offset=".45" stop-color="#d8b670"/><stop offset="1" stop-color="#6a4f28"/>
    </linearGradient>
    <radialGradient id="luz" cx=".5" cy=".5" r=".5">
      <stop offset="0" stop-color="#ffd28a" stop-opacity=".45"/><stop offset="1" stop-color="#ffd28a" stop-opacity="0"/>
    </radialGradient>
  </defs>
  <ellipse cx="80" cy="470" rx="58" ry="6" fill="#000" fill-opacity=".45"/>
  <ellipse cx="80" cy="122" rx="74" ry="46" fill="url(#luz)"/>
  <rect x="78" y="112" width="4" height="350" fill="url(#laton)"/>
  <rect x="75" y="262" width="10" height="7" rx="2" fill="url(#laton)"/>
  <ellipse cx="80" cy="463" rx="38" ry="8" fill="#4d3a1f"/>
  <ellipse cx="80" cy="460" rx="36" ry="6" fill="url(#laton)"/>
  <path d="M46 30L114 30L140 118L20 118Z" fill="url(#pantalla)"/>
  {pleats}
  <ellipse cx="80" cy="30" rx="34" ry="3" fill="#8a6a3a"/>
  <path d="M20 118L140 118" stroke="#fff3d6" stroke-width="2.5" stroke-linecap="round"/>
</svg>
'''


def sillon() -> str:
    """Un sillón de terciopelo verde azulado, con un cojín."""
    buttons = "".join(f'<circle cx="{x}" cy="{y}" r="2.2" fill="#14282a"/>'
                      for y in (52, 82, 112) for x in ((95, 150, 205) if y != 82 else (122, 178)))
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="300" height="250" viewBox="0 0 300 250">
  <!-- Sillón del salón. Generado por generar-sala.py -->
  <defs>
    <linearGradient id="terciopelo" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#3a6468"/><stop offset="1" stop-color="#1d3739"/>
    </linearGradient>
    <linearGradient id="brazo" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#447176"/><stop offset=".25" stop-color="#2f5357"/><stop offset="1" stop-color="#1a3133"/>
    </linearGradient>
    <linearGradient id="cojin" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="#d4a24a"/><stop offset="1" stop-color="#8f6524"/>
    </linearGradient>
  </defs>
  <ellipse cx="150" cy="240" rx="132" ry="8" fill="#000" fill-opacity=".45"/>
  <path d="M58 216L64 240L72 240L72 216Z" fill="#3a2416"/>
  <path d="M242 216L236 240L228 240L228 216Z" fill="#3a2416"/>
  <path d="M60 34Q150 2 240 34L246 156L54 156Z" fill="url(#terciopelo)"/>
  <path d="M66 36Q150 8 234 36" fill="none" stroke="#5d8a8e" stroke-opacity=".5" stroke-width="2"/>
  {buttons}
  <rect x="68" y="146" width="164" height="44" rx="14" fill="#294b4e"/>
  <rect x="74" y="148" width="152" height="4" rx="2" fill="#5d8a8e" fill-opacity=".45"/>
  <g transform="rotate(-12 120 140)">
    <rect x="92" y="112" width="58" height="46" rx="12" fill="url(#cojin)"/>
    <path d="M100 135L142 135" stroke="#6e4c18" stroke-opacity=".5" stroke-width="1.5"/>
  </g>
  <rect x="40" y="184" width="220" height="34" rx="9" fill="#203d40"/>
  <rect x="20" y="98" width="60" height="120" rx="27" fill="url(#brazo)"/>
  <rect x="220" y="98" width="60" height="120" rx="27" fill="url(#brazo)"/>
  <ellipse cx="50" cy="106" rx="22" ry="5" fill="#6a9a9e" fill-opacity=".35"/>
  <ellipse cx="250" cy="106" rx="22" ry="5" fill="#6a9a9e" fill-opacity=".35"/>
</svg>
'''


# ---- Sonido ----------------------------------------------------------------------------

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
    (OUT / "papel.svg").write_text(papel())
    (OUT / "planta.svg").write_text(planta())
    (OUT / "ventana.svg").write_text(ventana())
    (OUT / "lampara.svg").write_text(lampara())
    (OUT / "sillon.svg").write_text(sillon())
    write("funda.wav", slide(0.42, 1800, 1, -14))
    write("guardar.wav", slide(0.32, 1200, 2, -17))
    write("aguja.wav", needle(1.1, 3, -13))
    print("sala/: disco.svg, papel.svg, planta.svg, ventana.svg, lampara.svg, sillon.svg, funda.wav, guardar.wav, aguja.wav")


if __name__ == "__main__":
    main()
