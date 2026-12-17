#!/usr/bin/env python3
"""Genera la casa de Vestigium, de estilo moderno de mediados de siglo (años 50–70): nogal,
mostaza, verde azulado y naranja quemado.

    python3 assets/generar-casa.py

Cada pieza se dibuja en SVG (con filtros de ruido para la veta de la madera y el yeso) y se
pasa a PNG con rsvg-convert: la ventana solo copia píxeles, sin rasterizar SVG en cada
fotograma. Salen en assets/casa/:

- nogal.png: pared de listones verticales de nogal (en mosaico).
- yeso.png: pared de yeso pintado verde azulado (en mosaico).
- suelo.png: tarima de roble (en mosaico).
- alfombra.png: alfombra geométrica.
- aparador.png: aparador bajo de nogal con patas cónicas y un tocadiscos encima.
- monstera.png: una costilla de Adán en su macetero de tres patas.
- arco.png: lámpara de pie de arco con pantalla de cúpula.
- globo.png: lámpara colgante de globo.
- butaca.png: butaca de concha mostaza.
- cuadro.png: un cuadro abstracto de formas de la época.
- reloj.png: reloj de sol de rayos de latón (sin agujas: las pone la ventana, con la hora real).
- brillo-ventana.png y brillo-lampara.png: halos de luz que la ventana tiñe.
- cortina.png y cortina-der.png: cortinas azul noche con motivo atómico, a cada lado de la ventana.

Solo usa la biblioteca estándar de Python y rsvg-convert (paquete librsvg). Las semillas son
fijas: el resultado es siempre el mismo.
"""

import math
import random
import subprocess
import tempfile
from pathlib import Path

OUT = Path(__file__).resolve().parent / "casa"

WALNUT = ("#5a3820", "#3e2615", "#6e4628")
MUSTARD = "#d39b2a"
TEAL = "#2c6b68"
ORANGE = "#c45a2a"
CREAM = "#efe2c4"
BRASS = ("#e7c77e", "#a9813f", "#6e5126")


def png(name: str, svg: str, w: int, h: int) -> None:
    with tempfile.NamedTemporaryFile("w", suffix=".svg", delete=False) as f:
        f.write(svg)
        src = f.name
    subprocess.run(["rsvg-convert", "-w", str(w), "-h", str(h), "-o", str(OUT / name), src], check=True)
    Path(src).unlink()


def svg(w: int, h: int, body: str, defs: str = "") -> str:
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="0 0 {w} {h}">'
            f"<defs>{defs}</defs>{body}</svg>")


def grain(fid: str, fx: float, fy: float, seed: int, dark: str = "0.10 0.05 0.02", strength: float = 1.6) -> str:
    """Filtro de veta: ruido fractal estirado, convertido en sombras sobre la madera."""
    r, g, b = dark.split()
    return f'''<filter id="{fid}" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">
  <feTurbulence type="fractalNoise" baseFrequency="{fx} {fy}" numOctaves="4" seed="{seed}" stitchTiles="stitch" result="n"/>
  <feColorMatrix in="n" type="matrix" values="0 0 0 0 {r}  0 0 0 0 {g}  0 0 0 0 {b}  {strength} 0 0 0 -0.55" result="veta"/>
  <feComposite in="veta" in2="SourceGraphic" operator="atop" result="v"/>
  <feMerge><feMergeNode in="SourceGraphic"/><feMergeNode in="v"/></feMerge>
</filter>'''


# ---- Paredes y suelo (en mosaico) ------------------------------------------------------------

def nogal() -> None:
    w, h, slat = 240, 480, 30
    body = []
    for i in range(w // slat):
        x = i * slat
        shade = ["#6a4426", "#623e22", "#70492b", "#664024"][i % 4]
        body.append(f'<rect x="{x}" y="0" width="{slat - 5}" height="{h}" fill="{shade}" filter="url(#veta)"/>')
        body.append(f'<rect x="{x}" y="0" width="2" height="{h}" fill="#ffffff" fill-opacity=".07"/>')
        body.append(f'<rect x="{x + slat - 8}" y="0" width="3" height="{h}" fill="#000" fill-opacity=".25"/>')
    defs = grain("veta", 0.18, 0.005, 5, strength=1.25)
    png("nogal.png", svg(w, h, f'<rect width="{w}" height="{h}" fill="#140b06"/>' + "".join(body), defs), w, h)


def yeso() -> None:
    w = h = 256
    defs = f'''<filter id="yeso" x="0" y="0" width="100%" height="100%" color-interpolation-filters="sRGB">
  <feTurbulence type="fractalNoise" baseFrequency="0.9" numOctaves="3" seed="2" stitchTiles="stitch" result="fino"/>
  <feTurbulence type="fractalNoise" baseFrequency="0.035" numOctaves="3" seed="9" stitchTiles="stitch" result="manchas"/>
  <feColorMatrix in="fino" type="matrix" values="0 0 0 0 1  0 0 0 0 1  0 0 0 0 1  0.14 0 0 0 -0.05" result="a"/>
  <feColorMatrix in="manchas" type="matrix" values="0 0 0 0 0  0 0 0 0 0.02  0 0 0 0 0.02  0.5 0 0 0 -0.2" result="b"/>
  <feMerge><feMergeNode in="SourceGraphic"/><feMergeNode in="b"/><feMergeNode in="a"/></feMerge>
</filter>'''
    png("yeso.png", svg(w, h, f'<rect width="{w}" height="{h}" fill="#1d3d3b" filter="url(#yeso)"/>', defs), w, h)


def suelo() -> None:
    w, h, row = 480, 96, 24
    rnd = random.Random(4)
    body = []
    for r in range(h // row):
        x = -rnd.randint(0, 200)
        while x < w:
            length = rnd.randint(150, 260)
            shade = rnd.choice(["#7a4e2c", "#84552f", "#6f4627", "#8a5c35"])
            body.append(f'<rect x="{x}" y="{r * row}" width="{length - 2}" height="{row - 2}" fill="{shade}" filter="url(#veta)"/>')
            x += length
        body.append(f'<rect x="0" y="{r * row + row - 2}" width="{w}" height="2" fill="#000" fill-opacity=".45"/>')
    defs = grain("veta", 0.004, 0.25, 7, strength=1.8)
    png("suelo.png", svg(w, h, f'<rect width="{w}" height="{h}" fill="#2a170b"/>' + "".join(body), defs), w, h)


def alfombra() -> None:
    w, h = 900, 110
    body = [f'<rect x="10" y="6" width="{w - 20}" height="{h - 12}" rx="4" fill="#3a2418"/>',
            f'<rect x="22" y="14" width="{w - 44}" height="{h - 28}" rx="2" fill="none" stroke="{MUSTARD}" stroke-width="3"/>']
    colors = [ORANGE, MUSTARD, TEAL, CREAM]
    for i in range(12):
        cx = 60 + i * 70
        c = colors[i % 4]
        body.append(f'<circle cx="{cx}" cy="{h / 2}" r="22" fill="none" stroke="{c}" stroke-width="6"/>')
        body.append(f'<circle cx="{cx}" cy="{h / 2}" r="7" fill="{colors[(i + 2) % 4]}"/>')
        if i < 11:
            body.append(f'<path d="M{cx + 28} {h / 2 - 16}L{cx + 42} {h / 2}L{cx + 28} {h / 2 + 16}" fill="none" stroke="{CREAM}" stroke-opacity=".6" stroke-width="3"/>')
    for x in range(14, w - 10, 7):
        body.append(f'<path d="M{x} 6V0M{x} {h - 6}V{h}" stroke="{CREAM}" stroke-opacity=".55" stroke-width="2"/>')
    defs = '''<filter id="lana"><feTurbulence type="fractalNoise" baseFrequency="0.8" numOctaves="2" seed="3" result="n"/>
  <feColorMatrix in="n" type="matrix" values="0 0 0 0 0  0 0 0 0 0  0 0 0 0 0  0.35 0 0 0 -0.1" result="s"/>
  <feComposite in="s" in2="SourceGraphic" operator="atop" result="t"/>
  <feMerge><feMergeNode in="SourceGraphic"/><feMergeNode in="t"/></feMerge></filter>'''
    png("alfombra.png", svg(w, h, f'<g filter="url(#lana)">{"".join(body)}</g>', defs), w, h)


# ---- Muebles y objetos -----------------------------------------------------------------------

def aparador() -> None:
    w, h = 640, 300
    defs = grain("veta", 0.006, 0.3, 11) + f'''
  <linearGradient id="laton" x1="0" x2="1"><stop offset="0" stop-color="{BRASS[2]}"/><stop offset=".5" stop-color="{BRASS[0]}"/><stop offset="1" stop-color="{BRASS[1]}"/></linearGradient>
  <linearGradient id="tapa" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#8a5a34"/><stop offset="1" stop-color="#5a3820"/></linearGradient>
  <radialGradient id="disco"><stop offset=".3" stop-color="#1b1b1e"/><stop offset="1" stop-color="#0a0a0b"/></radialGradient>
  <linearGradient id="sombra" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000" stop-opacity=".5"/><stop offset="1" stop-color="#000" stop-opacity="0"/></linearGradient>'''
    doors = []
    for i in range(4):
        x = 52 + i * 136
        doors.append(f'<rect x="{x}" y="132" width="132" height="110" rx="2" fill="{WALNUT[0]}" filter="url(#veta)"/>')
        # Relieve de la época: ranuras en abanico.
        for k in range(7):
            doors.append(f'<path d="M{x + 66} 236L{x + 10 + k * 19} 140" stroke="#000" stroke-opacity=".22" stroke-width="2"/>')
        doors.append(f'<rect x="{x + 60}" y="176" width="12" height="22" rx="3" fill="url(#laton)"/>')
    body = f'''
  <ellipse cx="{w / 2}" cy="{h - 6}" rx="{w / 2 - 20}" ry="8" fill="#000" fill-opacity=".5"/>
  <path d="M90 248L78 {h - 8}L88 {h - 8}L104 248Z" fill="#2b190d"/>
  <path d="M{w - 90} 248L{w - 78} {h - 8}L{w - 88} {h - 8}L{w - 104} 248Z" fill="#2b190d"/>
  <rect x="{w - 92}" y="{h - 14}" width="12" height="6" fill="url(#laton)"/>
  <rect x="80" y="{h - 14}" width="12" height="6" fill="url(#laton)"/>
  <rect x="40" y="120" width="{w - 80}" height="132" rx="6" fill="{WALNUT[1]}"/>
  {"".join(doors)}
  <rect x="30" y="112" width="{w - 60}" height="16" rx="4" fill="url(#tapa)"/>
  <rect x="30" y="112" width="{w - 60}" height="3" rx="1.5" fill="#c89466" fill-opacity=".6"/>
  <rect x="40" y="128" width="{w - 80}" height="8" fill="url(#sombra)"/>
  <!-- Tocadiscos -->
  <rect x="140" y="70" width="230" height="44" rx="5" fill="#2a1a10"/>
  <rect x="140" y="70" width="230" height="8" rx="4" fill="#4a2f1d"/>
  <ellipse cx="240" cy="74" rx="86" ry="14" fill="url(#disco)"/>
  <ellipse cx="240" cy="74" rx="62" ry="10" fill="none" stroke="#fff" stroke-opacity=".08"/>
  <ellipse cx="240" cy="74" rx="20" ry="4" fill="{ORANGE}"/>
  <path d="M352 62L330 66L280 76" stroke="#cfcfcf" stroke-width="3" stroke-linecap="round" fill="none"/>
  <circle cx="352" cy="62" r="6" fill="#9a9a9a"/>
  <rect x="150" y="98" width="26" height="6" rx="3" fill="{MUSTARD}"/>
  <!-- Discos apoyados y un jarrón -->
  <rect x="410" y="30" width="80" height="84" rx="2" fill="{TEAL}"/>
  <circle cx="450" cy="72" r="24" fill="none" stroke="{CREAM}" stroke-width="6"/>
  <rect x="430" y="38" width="80" height="76" rx="2" fill="{MUSTARD}"/>
  <path d="M430 114L470 60L510 114Z" fill="{ORANGE}"/>
  <path d="M540 114C528 96 530 70 548 54C540 40 546 26 556 22C566 26 572 40 564 54C582 70 584 96 572 114Z" fill="#e6d7b5"/>
  <path d="M556 22C560 8 572 0 584 2M556 22C550 6 538 0 528 4" stroke="#4f7a43" stroke-width="2" fill="none"/>
  <ellipse cx="584" cy="2" rx="8" ry="4" fill="#5c8f4e"/><ellipse cx="528" cy="4" rx="8" ry="4" fill="#5c8f4e"/>'''
    png("aparador.png", svg(w, h, body, defs), w, h)


def monstera() -> None:
    w, h = 460, 600
    rnd = random.Random(21)
    leaves = []

    def leaf(x, y, angle, size, color):
        # Hoja de corazón con los cortes de la costilla de Adán.
        cuts = []
        for k in range(5):
            t = 0.25 + k * 0.14
            for side in (-1, 1):
                cuts.append(f'<path d="M{side * 6} {-t * 100}L{side * 52} {-t * 100 - 10 + k * 3}" stroke="#000" stroke-width="5" stroke-linecap="round"/>')
        leaves.append(f'''<g transform="translate({x:.0f} {y:.0f}) rotate({angle:.0f}) scale({size:.2f})">
  <mask id="m{len(leaves)}"><rect x="-80" y="-130" width="160" height="140" fill="#fff"/>{"".join(cuts)}</mask>
  <path d="M0 0C-30 -6 -58 -40 -54 -78C-50 -108 -22 -118 0 -100C22 -118 50 -108 54 -78C58 -40 30 -6 0 0Z" fill="{color}" mask="url(#m{len(leaves)})"/>
  <path d="M0 -2L0 -98" stroke="#1d3d22" stroke-opacity=".6" stroke-width="2"/></g>''')

    greens = ["#2f6a3c", "#3b7d47", "#2a5e36", "#458a4f", "#356f40"]
    stems = []
    for i in range(10):
        a = -62 + i * 14 + rnd.uniform(-6, 6)
        length = rnd.uniform(110, 210) * (1.0 - abs(a) / 160)
        ex = 190 + length * math.sin(math.radians(a))
        ey = 380 - length * math.cos(math.radians(a)) * 0.95
        stems.append(f'<path d="M190 380Q{190 + (ex - 190) * 0.3:.0f} {ey + 60:.0f} {ex:.0f} {ey:.0f}" stroke="#3a6b34" stroke-width="5" fill="none"/>')
        leaf(ex, ey + 6, a + rnd.uniform(-25, 25), rnd.uniform(1.05, 1.4), greens[i % len(greens)])
    defs = f'''<linearGradient id="maceta" x1="0" x2="1"><stop offset="0" stop-color="#b6542a"/><stop offset=".5" stop-color="{ORANGE}"/><stop offset="1" stop-color="#8a3a1a"/></linearGradient>'''
    body = f'''<g transform="translate(40 0)">
  <ellipse cx="190" cy="{h - 8}" rx="110" ry="9" fill="#000" fill-opacity=".45"/>
  {"".join(stems)}
  {"".join(leaves)}
  <path d="M150 470L132 {h - 10}M230 470L248 {h - 10}M190 470L190 {h - 14}" stroke="#2b190d" stroke-width="7" stroke-linecap="round"/>
  <path d="M128 372H252L240 470H140Z" fill="url(#maceta)"/>
  <rect x="122" y="364" width="136" height="14" rx="4" fill="#d06a35"/>
  <path d="M136 410H244" stroke="{CREAM}" stroke-opacity=".5" stroke-width="3"/></g>'''
    png("monstera.png", svg(w, h, body, defs), w, h)


def arco() -> None:
    w, h = 520, 640
    defs = f'''<linearGradient id="acero" x1="0" x2="1"><stop offset="0" stop-color="#8d8d8d"/><stop offset=".5" stop-color="#f0f0f0"/><stop offset="1" stop-color="#7a7a7a"/></linearGradient>
  <radialGradient id="cupula" cx=".4" cy=".3" r=".8"><stop offset="0" stop-color="#ffffff"/><stop offset=".6" stop-color="#c9c9c9"/><stop offset="1" stop-color="#7d7d7d"/></radialGradient>
  <radialGradient id="luz" cx=".5" cy=".2" r=".7"><stop offset="0" stop-color="#ffd28a" stop-opacity=".5"/><stop offset="1" stop-color="#ffd28a" stop-opacity="0"/></radialGradient>
  <linearGradient id="marmol" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#f4f1ea"/><stop offset=".5" stop-color="#d8d3c8"/><stop offset="1" stop-color="#b9b3a6"/></linearGradient>'''
    body = f'''
  <ellipse cx="420" cy="{h - 8}" rx="70" ry="8" fill="#000" fill-opacity=".5"/>
  <ellipse cx="120" cy="300" rx="120" ry="90" fill="url(#luz)"/>
  <path d="M420 {h - 60}C420 200 330 70 200 70C150 70 120 100 120 150" fill="none" stroke="url(#acero)" stroke-width="7" stroke-linecap="round"/>
  <path d="M60 236C60 186 90 150 120 150C150 150 180 186 180 236Z" fill="url(#cupula)"/>
  <ellipse cx="120" cy="236" rx="60" ry="8" fill="#fff4d6"/>
  <ellipse cx="120" cy="236" rx="44" ry="5" fill="#ffe9b8"/>
  <rect x="376" y="{h - 72}" width="88" height="62" rx="4" fill="url(#marmol)"/>
  <path d="M384 {h - 60}C400 {h - 50} 420 {h - 66} 450 {h - 40}" stroke="#9a948a" stroke-opacity=".5" fill="none"/>'''
    png("arco.png", svg(w, h, body, defs), w, h)


def globo() -> None:
    w, h = 220, 240
    defs = '''<radialGradient id="g" cx=".45" cy=".4" r=".6"><stop offset="0" stop-color="#fffaf0"/><stop offset=".55" stop-color="#ffe7bf"/><stop offset="1" stop-color="#d9a868"/></radialGradient>
  <radialGradient id="halo"><stop offset=".45" stop-color="#ffd28a" stop-opacity=".45"/><stop offset="1" stop-color="#ffd28a" stop-opacity="0"/></radialGradient>'''
    body = '''
  <circle cx="110" cy="130" r="108" fill="url(#halo)"/>
  <rect x="96" y="0" width="28" height="22" rx="4" fill="#2a2a2a"/>
  <circle cx="110" cy="122" r="80" fill="url(#g)"/>
  <path d="M40 104C70 112 150 112 180 104M34 132C70 142 150 142 186 132M44 160C74 170 146 170 176 160" stroke="#c99a5c" stroke-opacity=".35" stroke-width="2" fill="none"/>'''
    png("globo.png", svg(w, h, body, defs), w, h)


def butaca() -> None:
    w, h = 400, 340
    defs = grain("veta", 0.01, 0.2, 13) + f'''
  <linearGradient id="tela" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#e3ad3a"/><stop offset="1" stop-color="#a8721c"/></linearGradient>
  <linearGradient id="asiento" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#e8b545"/><stop offset="1" stop-color="#b98222"/></linearGradient>'''
    body = f'''
  <ellipse cx="200" cy="{h - 6}" rx="160" ry="9" fill="#000" fill-opacity=".45"/>
  <path d="M110 250L80 {h - 8}M290 250L320 {h - 8}M150 262L140 {h - 8}M250 262L262 {h - 8}" stroke="#3a2416" stroke-width="10" stroke-linecap="round"/>
  <path d="M40 120C30 40 120 10 200 10C280 10 370 40 360 120C356 190 330 250 200 262C70 250 44 190 40 120Z" fill="url(#tela)"/>
  <path d="M70 110C70 60 130 40 200 40C270 40 330 60 330 110" fill="none" stroke="#f6cf72" stroke-opacity=".55" stroke-width="4"/>
  <path d="M84 170C84 150 130 140 200 140C270 140 316 150 316 170C316 210 270 236 200 236C130 236 84 210 84 170Z" fill="url(#asiento)"/>
  <path d="M100 168C130 156 270 156 300 168" stroke="#fbe0a0" stroke-opacity=".6" stroke-width="3" fill="none"/>
  <rect x="150" y="122" width="100" height="58" rx="18" fill="{TEAL}" transform="rotate(-8 200 150)"/>
  <path d="M160 150H240" stroke="#173f3d" stroke-width="2" transform="rotate(-8 200 150)"/>'''
    png("butaca.png", svg(w, h, body, defs), w, h)


def cuadro() -> None:
    w, h = 300, 380
    defs = grain("veta", 0.01, 0.3, 17) + '''
  <filter id="papel"><feTurbulence type="fractalNoise" baseFrequency="0.7" numOctaves="2" seed="5" result="n"/>
  <feColorMatrix in="n" type="matrix" values="0 0 0 0 0.3  0 0 0 0 0.2  0 0 0 0 0.1  0.18 0 0 0 -0.04" result="s"/>
  <feComposite in="s" in2="SourceGraphic" operator="atop" result="t"/><feMerge><feMergeNode in="SourceGraphic"/><feMergeNode in="t"/></feMerge></filter>'''
    body = f'''
  <rect x="6" y="10" width="{w - 12}" height="{h - 12}" fill="#000" fill-opacity=".45"/>
  <rect x="0" y="0" width="{w - 6}" height="{h - 10}" fill="{WALNUT[1]}" filter="url(#veta)"/>
  <g filter="url(#papel)">
    <rect x="22" y="22" width="{w - 50}" height="{h - 54}" fill="{CREAM}"/>
  </g>
  <circle cx="110" cy="130" r="62" fill="{ORANGE}"/>
  <rect x="140" y="160" width="100" height="130" fill="{TEAL}"/>
  <path d="M40 300C80 220 150 230 200 300Z" fill="{MUSTARD}"/>
  <circle cx="200" cy="96" r="26" fill="none" stroke="#2b2b2b" stroke-width="5"/>
  <path d="M50 70L120 70M60 84L100 84" stroke="#2b2b2b" stroke-width="4"/>
  <circle cx="150" cy="230" r="10" fill="#2b2b2b"/>'''
    png("cuadro.png", svg(w, h, body, defs), w, h)


def reloj() -> None:
    w = h = 320
    c = w / 2
    rays = []
    for i in range(24):
        a = math.radians(i * 15)
        long = 150 if i % 2 == 0 else 120
        x1, y1 = c + 56 * math.cos(a), c + 56 * math.sin(a)
        x2, y2 = c + long * math.cos(a), c + long * math.sin(a)
        rays.append(f'<path d="M{x1:.1f} {y1:.1f}L{x2:.1f} {y2:.1f}" stroke="url(#laton)" stroke-width="{5 if i % 2 == 0 else 3}" stroke-linecap="round"/>')
        if i % 2 == 0:
            rays.append(f'<circle cx="{x2:.1f}" cy="{y2:.1f}" r="5" fill="url(#laton)"/>')
    # Las doce marcas de las horas; las agujas las dibuja la ventana, con la hora de verdad.
    marks = []
    for i in range(12):
        a = math.radians(i * 30)
        inner = 38 if i % 3 == 0 else 42
        x1, y1 = c + inner * math.sin(a), c - inner * math.cos(a)
        x2, y2 = c + 46 * math.sin(a), c - 46 * math.cos(a)
        marks.append(f'<path d="M{x1:.1f} {y1:.1f}L{x2:.1f} {y2:.1f}" stroke="#5a4a32" stroke-width="{3 if i % 3 == 0 else 2}" stroke-linecap="round"/>')
    defs = f'''<linearGradient id="laton" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="{BRASS[0]}"/><stop offset=".6" stop-color="{BRASS[1]}"/><stop offset="1" stop-color="{BRASS[2]}"/></linearGradient>
  <radialGradient id="cara"><stop offset="0" stop-color="#f6ecd4"/><stop offset="1" stop-color="#d9c79f"/></radialGradient>'''
    body = f'''{"".join(rays)}
  <circle cx="{c}" cy="{c}" r="58" fill="url(#laton)"/>
  <circle cx="{c}" cy="{c}" r="50" fill="url(#cara)"/>
  {"".join(marks)}'''
    png("reloj.png", svg(w, h, body, defs), w, h)


def cortina() -> None:
    w, h = 200, 720
    stars = []
    rnd = random.Random(31)
    for _ in range(26):
        x, y = rnd.uniform(10, 190), rnd.uniform(20, 700)
        r = rnd.uniform(5, 9)
        stars.append(f'<g transform="translate({x:.0f} {y:.0f})" stroke="{CREAM}" stroke-opacity=".5" stroke-width="1.6">'
                     f'<path d="M{-r} 0H{r}M0 {-r}V{r}M{-r * .6} {-r * .6}L{r * .6} {r * .6}M{-r * .6} {r * .6}L{r * .6} {-r * .6}"/></g>')
    defs = f'''<linearGradient id="pliegues" gradientUnits="userSpaceOnUse" x1="0" y1="0" x2="28" y2="0" spreadMethod="reflect">
    <stop offset="0" stop-color="#000" stop-opacity=".38"/><stop offset=".6" stop-color="#000" stop-opacity=".05"/><stop offset="1" stop-color="#fff" stop-opacity=".1"/></linearGradient>
  <linearGradient id="caida" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#000" stop-opacity=".3"/><stop offset=".15" stop-color="#000" stop-opacity="0"/></linearGradient>
  <clipPath id="forma"><path d="M0 0H200C190 240 170 480 176 720H0Z"/></clipPath>'''
    body = f'''<g clip-path="url(#forma)">
  <rect width="{w}" height="{h}" fill="#22305a"/>
  {"".join(stars)}
  <rect width="{w}" height="{h}" fill="url(#pliegues)"/>
  <rect width="{w}" height="{h}" fill="url(#caida)"/>
</g>'''
    png("cortina.png", svg(w, h, body, defs), w, h)
    png("cortina-der.png", svg(w, h, f'<g transform="translate({w} 0) scale(-1 1)">{body}</g>', defs), w, h)


def brillos() -> None:
    """Halos de luz blancos (solo transparencia): la ventana los tiñe del color de la luz. Pintar
    un degradado radial cuesta mucho más al renderizador por software que una imagen."""
    for name, stops in (("brillo-ventana.png", ((0, 1), (.35, .36), (.65, 0))),
                        ("brillo-lampara.png", ((0, 1), (.4, .25), (.7, 0)))):
        rows = "".join(f'<stop offset="{o}" stop-color="#fff" stop-opacity="{a}"/>' for o, a in stops)
        defs = f'<radialGradient id="halo" cx=".5" cy=".5" r=".7071">{rows}</radialGradient>'
        png(name, svg(256, 256, '<rect width="256" height="256" fill="url(#halo)"/>', defs), 256, 256)


def main():
    OUT.mkdir(exist_ok=True)
    for make in (nogal, yeso, suelo, alfombra, aparador, monstera, arco, globo, butaca, cuadro, reloj, cortina, brillos):
        make()
    print("casa/:", ", ".join(sorted(p.name for p in OUT.glob("*.png"))))


if __name__ == "__main__":
    main()
