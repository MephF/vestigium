# Hoja de ruta

Cada paso es pequeño y se verifica antes de pasar al siguiente: se puede publicar y probar por
separado. El orden recomendado es 0 → 1 → 2 → 3 → 7 → 4 → 5 → 6.

## Concepto: tu colección de vinilos

La app es la estantería donde guardas tus discos.
- **Cada playlist es un vinilo** con su funda (la portada de la lista), en una estantería o en
  un mueble de discos.
- **Explorar** tus listas es como pasar los discos con los dedos.
- **Elegir uno** lo saca de la funda y lo pone en el tocadiscos. Esa es la vista «Ahora suena».

Ideas para llevarlo a la interfaz:
- **Biblioteca:**
  - fundas en cuadrícula, o de canto en un estante;
  - la que suena aparece fuera de su funda, con el disco asomando.
- **Al reproducir:** el disco sale de la funda y se coloca en el tocadiscos, con una transición
  corta.
- **«Ahora suena»:**
  - el disco con la portada en la etiqueta del centro, sobre el fondo difuminado con sus
    colores;
  - el giro solo mientras suena y a pocos fotogramas por segundo, o desactivable. La ventana se
    dibuja por software y una animación continua gasta CPU: hay que medirla.
- **Detalles de disco de verdad:** cara A y cara B para dividir listas largas, una «etiqueta»
  con los datos de la lista y el surco como barra de progreso.

## Principios

- **El rendimiento también es UX.** La app tiene que poder sonar sin límite de tiempo. Cada fase
  pasa la prueba de resistencia (RAM y CPU estables) antes de publicarse. La ventana se dibuja por
  software: nada de animaciones continuas. Las transiciones son cortas y solo al cambiar algo, y el
  fondo difuminado se calcula una vez por canción.
- **Colores de YouTube Music, disposición tipo Spotify, sin sus marcas.**
  - Colores: fondo casi negro (`#030303` / `#0f0f0f`), superficies `#212121`, acento rojo y
    texto `#ffffff` / `#aaaaaa`.
  - Ningún logo de YouTube ni de Spotify.
- **Pensada para PC y pantalla completa.** Letra y controles grandes, un factor de escala único,
  probado a 1080p y 1440p.
- **Cada paso deja pruebas.**
  - Capturas antes y después.
  - Tests de clics actualizados.
  - Si toca el motor, una prueba en terminal (`vestigium …`).

## Fase 0 — Publicar en AUR (antes del rediseño)

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 0.1 | ~~Decidir licencia, nombre visible y el correo de los commits~~: GPL-3.0 o posterior, **Vestigium** · *Vestigia manent*, y el correo anónimo de GitHub | hecho |
| 0.2 | `LICENSE`, aviso «no afiliado a Google/YouTube», `CONTRIBUTING.md`, plantilla de PR y `CODEOWNERS` | revisión de los archivos |
| 0.3 | Ramas: `main` (estable, la del AUR) y `dev` (experimental, por defecto para PR). Reglas: PR obligatorio, CI en verde, revisión del dueño y sin `force-push`. Las Actions de forks necesitan aprobación | abrir un PR de prueba desde un fork: no se puede fusionar sin revisión |
| 0.4 | Primera versión estable `0.1.0` desde `main` | release en GitHub con paquete y `SHA256SUMS` |
| 0.4b | **Repositorio propio de pacman** en las releases de GitHub, con los paquetes firmados. Mientras AUR no admita cuentas nuevas, es la vía principal; luego queda como alternativa | un sistema limpio añade el repositorio a `pacman.conf` y `pacman -S vestigium` instala; al publicar otra versión, `pacman -Syu` la ofrece |
| 0.5 | PKGBUILD de AUR (cuando reabra el registro de cuentas): `vestigium-bin` (usa el binario de la release, se instala en segundos) y, si se quiere, `vestigium` (compila el código) | `makepkg` y `namcap` en un contenedor Arch limpio |
| 0.6 | Cuenta de AUR con clave SSH (la crea el dueño) y primer `git push` al AUR | `yay -S vestigium-bin` en un sistema limpio: instala, abre y suena |
| 0.7 | La CI actualiza el AUR al publicar una versión estable | publicar `0.1.1`: `yay -Syu` la ofrece sola |

## Fase 1 — Identidad y sistema de diseño

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 1.1 | Icono nuevo: un vinilo visto desde arriba cuyos surcos forman una **huella dactilar**, con la etiqueta central roja. Juega con el doble sentido de «huella»: vinilo y algo personal | icono en el menú de KDE, la bandeja y el widget multimedia, a 16, 32 y 256 px |
| 1.1b | Tipografía: serif clásica, con aire de inscripción romana, solo para el logo y los títulos; el resto de la interfaz, moderna y limpia | capturas |
| 1.1c | Cada sección lleva un título en latín con su nombre en español debajo: **Tabularium** (colección), **Spira** (ahora suena), **Carmina** (letra), **Interpres** (traducción), **Investigatio** (significado y datos curiosos), **Fortuna** (aleatorio) y **Somnus** (temporizador). En «Acerca de», la cita de la *Eneida*: *«Agnosco veteris vestigia flammae»* | capturas; nadie se pierde sin saber latín |
| 1.2 | Valores de diseño en un solo sitio: colores, tipografía, espaciados, radios y sombras | captura: la ventana actual con los colores nuevos |
| 1.3 | Escala grande: letra base de 15–16 px, controles de 40–48 px, ventana mínima de 960×600 y pantalla completa con F11 | capturas a 1080p y 1440p |
| 1.4 | Un solo juego de iconos con licencia libre (p. ej. Material Symbols, Apache 2.0) | capturas; tests de clics |

## Fase 2 — Disposición tipo Spotify

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 2.1 | Guardar artista y duración de cada canción (yt-dlp ya los da) | `vestigium queue` los muestra |
| 2.2 | Posición y avance en el motor (`vestigium seek`) | `vestigium seek 1:30` salta a 1:30 |
| 2.3 | **Barra inferior a todo el ancho.**<br>- Izquierda: portada, título y artista.<br>- Centro: controles y barra de progreso con tiempos; un clic avanza.<br>- Derecha: volumen, cola, letra y pantalla completa. | captura; tests de clics; CPU en reposo ~0 |
| 2.4 | Barra lateral con tus listas y el botón para añadir | captura |
| 2.5 | **Vista de lista.**<br>- Cabecera grande: portada de la lista, nombre, número de canciones, duración total y un ▶ grande.<br>- Tabla **sin carátulas** (#, título, artista y duración); la que suena va en rojo.<br>- Doble clic reproduce desde esa canción. | scroll fluido con las 3301 canciones de «Little Piece Of Me» |
| 2.6 | Buscar dentro de la lista | filtrar 3301 canciones al escribir sin trabas |

## Fase 3 — Vista «Ahora suena»

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 3.1 | Portada en alta resolución: la cuadrada de YouTube Music si existe; si no, la miniatura recortada. Caché con límite | 10 canciones; tamaño de la caché |
| 3.2 | Colores dominantes de la portada, calculados en Rust sobre la imagen ya cargada | colores de 10 portadas comparados a ojo |
| 3.3 | Fondo difuminado: la portada reducida, desenfocada y ampliada, más un degradado con sus colores. Se oscurece si hace falta para que el texto se lea bien (contraste WCAG AA) | capturas con portadas claras, oscuras y muy saturadas |
| 3.4 | Pantalla: portada grande, título, artista, progreso y controles. Transición de ~400 ms al cambiar de canción | CPU en reposo igual que sin la vista; RAM medida |
| 3.5 | Se entra con un clic en la portada de la barra y se sale con Esc; también en pantalla completa | tests de clics |

## Fase 7 — KDE (después de la 3: reutiliza la portada en alta resolución)

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 7.1 | MPRIS completo: portada cuadrada en alta resolución, artista, duración y posición. El widget multimedia de KDE muestra la barra de progreso y permite avanzar | captura del widget de Plasma |
| 7.2 | Icono en la bandeja con menú (pausa, siguiente, abrir ventana). Cerrar la ventana no para la música | capturas; la música sigue al cerrar |

El aspecto del widget multimedia lo pone KDE. Lo que la app puede hacer es darle buenos datos:
portada nítida, artista y progreso.

## Fase 4 — Letras sincronizadas (karaoke)

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 4.1 | Letras de [LRCLIB](https://lrclib.net) (gratis, sin clave y con tiempos), buscadas por título, artista y duración. Caché en disco | `vestigium lyrics` muestra la de la canción que suena |
| 4.2 | Letra estática en «Ahora suena» | captura |
| 4.3 | Sincronizada: la posición de mpv se lee ~10 veces por segundo, solo con la letra abierta. La línea actual se resalta, las anteriores se atenúan y el texto se desplaza suave | desfase medido en 10 canciones; CPU con la letra abierta |
| 4.4 | Un clic en una línea salta a ese momento | tests de clics |
| 4.5 | Palabra por palabra cuando la letra trae esos tiempos; si no, línea por línea | captura en una canción con tiempos por palabra |
| 4.6 | Sin letra o en un concierto completo (como los Tiny Desk): un mensaje claro. Ajuste manual del desfase (±0,5 s) | captura |

Cuánto cubre: porcentaje de 20 canciones de «Little Piece Of Me» que tienen letra sincronizada.

## Fase 5 — Traducción al español

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 5.1 | Detectar el idioma de la letra sin conexión | 5 canciones en idiomas distintos |
| 5.2 | Traducir línea por línea conservando los tiempos. Caché por canción: cada letra se traduce una sola vez | inglés, japonés y portugués |
| 5.3 | Ver la original, la traducción o ambas (la traducción debajo, más pequeña) | captura |

Proveedor a decidir: DeepL API Free (clave propia, 500 000 caracteres al mes) o el mismo modelo
de IA de la fase 6.

## Fase 6 — IA: significado y datos curiosos

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 6.1 | En ajustes, el proveedor y la clave de cada usuario. Se guarda en el llavero de KDE, nunca en el repositorio ni en el paquete | la clave no aparece en `~/.config` ni en los registros |
| 6.2 | Panel «Sobre esta canción»: significado y datos curiosos con sus fuentes. Si no hay datos fiables lo dice, en vez de inventar | 10 canciones conocidas, revisadas contra las fuentes |
| 6.3 | El texto aparece a medida que llega. Caché por canción y botón para generar de nuevo | captura; una segunda apertura no gasta otra consulta |
