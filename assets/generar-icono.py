#!/usr/bin/env python3
"""Genera el icono de Vestigium: un vinilo visto desde arriba cuyos surcos son las crestas de
una huella dactilar. «Vestigium» es huella: la del sonido en el surco, y la tuya.

    python3 assets/generar-icono.py

Escribe assets/vestigium.svg (etiqueta roja) y assets/vestigium-officina.svg (ámbar), más las
versiones simplificadas para 16 y 32 px, donde los surcos finos se volverían una mancha.
"""

import math
import random
from pathlib import Path

ASSETS = Path(__file__).resolve().parent
C = 128.0  # centro del lienzo de 256×256
CRESTAS = 16

ETIQUETAS = {
    # nombre: (claro, oscuro) del degradado de la etiqueta
    "vestigium": ("#ff5a5a", "#d42a2a"),
    "vestigium-officina": ("#ffc04d", "#e0730f"),
}


def cresta(k: int, rng: random.Random) -> list[tuple[float, float]]:
    """Puntos de la cresta `k` de una huella en espiral (whorl).

    Cada cresta es un lazo cerrado algo elíptico. Su centro se desplaza un poco hacia fuera, y
    su forma se tuerce más cuanto más lejos está: así los surcos no son círculos perfectos y se
    lee la huella. Muy cerca de la etiqueta se parecen más a los surcos de un disco.
    """
    radio = 46 + k * 4.25
    t = k / CRESTAS
    cx, cy = C + 2.6 * t, C - 1.8 * t  # el centro de la huella se va corriendo un poco
    elip = 0.04 + 0.08 * t  # cada vez más alargada, como la yema de un dedo
    giro = math.pi / 2 - 0.35  # más alta que ancha, inclinada
    ondas = [(rng.uniform(0.4, 1.0) * 1.3 * t, rng.uniform(0, 2 * math.pi)) for _ in range(2)]
    puntos = []
    for i in range(360):
        a = 2 * math.pi * i / 360
        r = radio * (1 + elip * math.cos(2 * (a - giro)))
        r += ondas[0][0] * math.sin(3 * a + ondas[0][1]) + ondas[1][0] * math.sin(5 * a + ondas[1][1])
        puntos.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return puntos


def trazo(puntos: list[tuple[float, float]], desde: int, hasta: int) -> str:
    """Tramo de una cresta, del punto `desde` al `hasta` (en grados, puede dar la vuelta)."""
    seg = [puntos[i % 360] for i in range(desde, hasta + 1)]
    d = f"M{seg[0][0]:.2f},{seg[0][1]:.2f}"
    d += "".join(f"L{x:.2f},{y:.2f}" for x, y in seg[1:])
    return d


def surcos() -> str:
    """Las crestas, con los cortes y bifurcaciones que tiene una huella de verdad."""
    rng = random.Random(7)  # siempre el mismo icono
    caminos = []
    todas = [cresta(k, rng) for k in range(CRESTAS)]
    # Bifurcaciones: una cresta se abre en Y hacia la siguiente.
    for k, angulo in [(4, 205), (8, 40), (11, 300)]:
        a, b = todas[k][angulo], todas[k + 1][(angulo + 14) % 360]
        m = todas[k][(angulo + 7) % 360]
        caminos.append(f"M{a[0]:.2f},{a[1]:.2f}Q{m[0]:.2f},{m[1]:.2f} {b[0]:.2f},{b[1]:.2f}")
    for k, puntos in enumerate(todas):
        # Cada cresta se corta en uno o dos sitios (fin de cresta), salvo las más interiores.
        cortes = [] if k < 2 else sorted(rng.sample(range(360), 1 if k % 3 else 2))
        if len(cortes) == 2 and not 60 <= cortes[1] - cortes[0] <= 300:
            cortes = [cortes[0], (cortes[0] + 150) % 360]
            cortes.sort()
        if not cortes:
            caminos.append(trazo(puntos, 0, 360))
            continue
        for j, corte in enumerate(cortes):
            hueco = rng.randint(9, 16)
            siguiente = cortes[(j + 1) % len(cortes)] + (360 if j + 1 == len(cortes) else 0)
            if siguiente > corte + hueco:
                caminos.append(trazo(puntos, corte + hueco, siguiente))
    return "\n    ".join(f'<path d="{d}"/>' for d in caminos)


def icono(claro: str, oscuro: str) -> str:
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 256 256">
  <!-- Vestigium: un vinilo cuyos surcos son una huella dactilar. Generado por generar-icono.py -->
  <defs>
    <radialGradient id="disco" cx="0.42" cy="0.38" r="0.7">
      <stop offset="0" stop-color="#2a2a2e"/><stop offset="1" stop-color="#0c0c0e"/>
    </radialGradient>
    <linearGradient id="brillo" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0.25" stop-color="#fff" stop-opacity="0"/>
      <stop offset="0.42" stop-color="#fff" stop-opacity=".16"/>
      <stop offset="0.5" stop-color="#fff" stop-opacity="0"/>
      <stop offset="0.58" stop-color="#fff" stop-opacity=".10"/>
      <stop offset="0.75" stop-color="#fff" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="etiqueta" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="{claro}"/><stop offset="1" stop-color="{oscuro}"/>
    </linearGradient>
    <!-- Los surcos acaban antes del borde: el margen liso de un vinilo de verdad. -->
    <clipPath id="vinilo"><circle cx="128" cy="128" r="111"/></clipPath>
  </defs>
  <circle cx="128" cy="128" r="120" fill="url(#disco)"/>
  <g clip-path="url(#vinilo)" fill="none" stroke="#5a5a62" stroke-width="2.1" stroke-linecap="round">
    {surcos()}
  </g>
  <circle cx="128" cy="128" r="120" fill="url(#brillo)"/>
  <circle cx="128" cy="128" r="119" fill="none" stroke="#000" stroke-opacity=".6" stroke-width="2"/>
  <!-- El canto del disco: separa el vinilo de un fondo oscuro (p. ej. el panel de Breeze oscuro). -->
  <circle cx="128" cy="128" r="117.2" fill="none" stroke="#fff" stroke-opacity=".22" stroke-width="2"/>
  <circle cx="128" cy="128" r="40" fill="url(#etiqueta)"/>
  <circle cx="128" cy="128" r="33" fill="none" stroke="#fff" stroke-opacity=".28" stroke-width="1.5"/>
  <circle cx="128" cy="128" r="5" fill="#0c0c0e"/>
</svg>
"""


def icono_pequeno(claro: str, oscuro: str) -> str:
    """Para 16 y 32 px: pocos surcos y gruesos, y la etiqueta más grande. Se sigue viendo un
    vinilo con su etiqueta, y no una mancha gris."""
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="32" height="32" viewBox="0 0 32 32">
  <!-- Vestigium, versión para tamaños pequeños. Generado por generar-icono.py -->
  <defs>
    <linearGradient id="etiqueta" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="{claro}"/><stop offset="1" stop-color="{oscuro}"/>
    </linearGradient>
  </defs>
  <circle cx="16" cy="16" r="15.5" fill="#131316"/>
  <circle cx="16" cy="16" r="14.9" fill="none" stroke="#fff" stroke-opacity=".25" stroke-width="1"/>
  <g fill="none" stroke="#6a6a72" stroke-width="1.1" stroke-linecap="round">
    <path d="M16.2,8.6 A7.6,7.2 0 1 1 9.5,13.2"/>
    <path d="M23.9,10.6 A10.6,10 0 1 1 13.5,5.6"/>
    <path d="M17.6,3.2 A13,12.6 0 1 1 6.2,7.4"/>
  </g>
  <circle cx="16" cy="16" r="5.6" fill="url(#etiqueta)"/>
  <circle cx="16" cy="16" r="1" fill="#131316"/>
</svg>
"""


if __name__ == "__main__":
    for nombre, (claro, oscuro) in ETIQUETAS.items():
        (ASSETS / f"{nombre}.svg").write_text(icono(claro, oscuro))
        (ASSETS / f"{nombre}-pequeno.svg").write_text(icono_pequeno(claro, oscuro))
        print(f"{nombre}.svg y {nombre}-pequeno.svg")
