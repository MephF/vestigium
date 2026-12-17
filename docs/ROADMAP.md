# Hoja de ruta

Cada paso es pequeño y se verifica antes de pasar al siguiente: se puede publicar y probar por
separado. Las fases van en orden, de la 0 a la 9. Lo nuevo se prueba primero en Vestigium
Officina.

## Concepto: tu colección de vinilos

La app es la habitación donde guardas tus discos, y debe sentirse acogedora y un poco
experimental, no una lista más.

- **El inicio es el salón de la casa.** La estantería es un mueble donde cada playlist es una
  funda cuadrada que se puede elegir; la que suena tiene el disco asomando.
- **Cada playlist es una sala de vinilos:** al abrirla entras en un cuarto cálido (madera, luz
  de lámpara, una planta) con un mueble lleno de discos, uno por canción. En el centro, la
  funda de la canción que suena con su disco girando, y al lado su ficha.
- **Cambiar de canción es un pequeño ritual.** El disco vuelve a su funda, de un sitio al azar
  del mueble sale otra, viaja al centro y baja la aguja, con sus sonidos.
- **La lista de canciones no tapa la sala:** es un panel desplegable con buscador que aparece
  encima, por un lado. Se cierra al elegir y una chincheta lo deja abierto.
- **«Ahora suena»:** en el centro, medio vinilo asomando por debajo de su funda cuadrada, como
  recién sacado. A la derecha, el mismo panel desplegable con lo que sigue y un buscador.

## Principios

- **El rendimiento también es UX.** La app tiene que poder sonar sin límite de tiempo. Cada fase
  pasa la prueba de resistencia (RAM y CPU estables) antes de publicarse. La ventana se dibuja por
  software: en reposo no se mueve nada. Las animaciones (elegir un disco, las transiciones) son
  cortas y solo cuando haces algo. El giro del disco en «Ahora suena» va a pocos fotogramas por
  segundo y se puede quitar. El fondo difuminado se calcula una vez por canción.
- **Moderna por fuera, cálida por dentro.**
  - La interfaz: oscura, con botones en píldora y la barra inferior de un reproductor moderno.
  - Las salas: madera, luz ámbar y discos, ilustradas en SVG para que se vean nítidas a
    cualquier tamaño.
  - Ningún logo de YouTube ni de Spotify.
- **Nada se queda escondido.** Todo lo que se hace con el ratón tiene su atajo (espacio, Esc,
  F11) y cada animación se puede saltar con un clic o desactivar.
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
| 0.2 | ~~`LICENSE`, aviso «no afiliado a Google/YouTube», `CONTRIBUTING.md`, plantilla de PR y `CODEOWNERS`~~ | hecho (2026-12-16) |
| 0.3 | ~~Ramas: `main` (estable, la del AUR) y `dev` (experimental, por defecto para PR). Reglas: PR obligatorio, CI en verde, revisión del dueño y sin `force-push`. Las Actions de forks necesitan aprobación~~ | hecho (2026-12-16) |
| 0.4 | ~~Primera versión estable `0.1.0` desde `main`~~ | hecho: v0.1.0 (2026-12-16) |
| 0.4b | ~~**Repositorio propio de pacman** en las releases de GitHub, con los paquetes firmados. Mientras AUR no admita cuentas nuevas, es la vía principal; luego queda como alternativa~~ | hecho (2026-12-16) |
| 0.5 | PKGBUILD de AUR (cuando reabra el registro de cuentas): `vestigium-bin` (usa el binario de la release, se instala en segundos) y, si se quiere, `vestigium` (compila el código) | `makepkg` y `namcap` en un contenedor Arch limpio |
| 0.6 | Cuenta de AUR con clave SSH (la crea el dueño) y primer `git push` al AUR | `yay -S vestigium-bin` en un sistema limpio: instala, abre y suena |
| 0.7 | La CI actualiza el AUR al publicar una versión estable | publicar `0.1.1`: `yay -Syu` la ofrece sola |

## Fase 1 — Identidad y sistema de diseño (hecha en `dev`)

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 1.1 | ~~Icono nuevo: un vinilo visto desde arriba cuyos surcos forman una **huella dactilar**, con la etiqueta central roja. Juega con el doble sentido de «huella»: vinilo y algo personal~~ | hecho en `dev` (2026-12-16): menú de KDE y cabecera de la ventana; 16, 32 y 256 px revisados sobre fondo claro y oscuro |
| 1.1b | ~~Tipografía: serif clásica, con aire de inscripción romana, solo para el logo y los títulos; el resto de la interfaz, moderna y limpia~~ | hecho en `dev` (2026-12-16): Cinzel e Inter, incluidas en el programa (+1 MB de RAM) |
| 1.1c | ~~Cada sección lleva un título en latín con su nombre en español debajo: **Tabularium** (colección), **Spira** (ahora suena), **Carmina** (letra), **Interpres** (traducción), **Investigatio** (significado y datos curiosos), **Fortuna** (aleatorio) y **Somnus** (temporizador). En «Acerca de», la cita de la *Eneida*: *«Agnosco veteris vestigia flammae»*~~ | hecho en `dev` (2026-12-16): *Tabularium*, *Ordo* y *Somnus*, y «Acerca de»; el resto de nombres llega con su sección |
| 1.2 | ~~Valores de diseño en un solo sitio: colores, tipografía, espaciados, radios y sombras~~ | hecho en `dev` (2026-12-16): `ui/ornatus.slint` |
| 1.3 | ~~Escala grande: letra base de 15–16 px, controles de 40–48 px, ventana mínima de 960×600 y pantalla completa con F11~~ | hecho en `dev` (2026-12-16): capturas a 960×600, 1200×760, 1920×1080 y pantalla completa a 2560×1440; tests de F11 y Esc |
| 1.4 | ~~Un solo juego de iconos con licencia libre (p. ej. Material Symbols, Apache 2.0)~~ | hecho en `dev` (2026-12-16): Material Symbols Rounded en `ui/signa.slint` |

## Fase 2 — Lo que le falta a la barra (hecha en `dev`)

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 2.1 | ~~**Barra espaciadora: pausa y reanuda** en toda la ventana, salvo mientras escribes en un campo de texto. Hoy no hace nada~~ | hecho en `dev` (2026-12-17): test de teclas; en el campo escribe y fuera pausa |
| 2.2 | ~~Guardar artista y duración de cada canción (yt-dlp ya los da)~~ | hecho en `dev` (2026-12-17): `vestigium queue` muestra «Maluma: Tiny Desk Concert · NPR Music (21:38)» |
| 2.3 | ~~Posición y avance en el motor (`vestigium seek`)~~ | hecho en `dev` (2026-12-17): `seek 1:30`, `+60` y `-30` probados con el motor sin sonido |
| 2.4 | ~~**Barra de progreso** en la barra inferior, con el tiempo que lleva y el total; un clic o arrastrar avanza. La posición se lee una vez por segundo y solo con la ventana abierta~~ | hecho en `dev` (2026-12-17): captura con el motor real; tests de clics; mientras suena, 27 MB y 0,1 % de CPU |
| 2.5 | ~~Buscar canciones dentro de una lista, por título o artista, sin distinguir tildes ni mayúsculas~~ | hecho en `dev` (2026-12-17), en la cola: 3301 canciones en menos de 20 ms; tests de clics |

## Fase 3 — La estantería (el inicio) (hecha en `dev`)

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 3.1 | ~~**Tus listas como fundas cuadradas** en estantes de madera, en una cuadrícula que se adapta al ancho, con el nombre y el número de canciones debajo. Se eligen con el ratón o con el teclado~~ | hecho en `dev` (2026-12-17): capturas a 960×600, 1920×1000 y 2560×1440; 20 listas con desplazamiento; test de flechas |
| 3.2 | ~~La que suena tiene el disco asomando por un lado de su funda~~ | hecho en `dev` (2026-12-17): captura; el disco lleva un filo iluminado para verse sobre la pared |
| 3.3 | ~~Cada funda tiene su ▶ (reproduce sin entrar) y su menú ⋯ (nombre, imagen, eliminar). Al final de la estantería, un hueco con «+» para añadir una lista~~ | hecho en `dev` (2026-12-17): tests de clics de ▶, ⋯ y «+» |
| 3.4 | ~~Un clic en una funda abre su sala de vinilos, con una transición corta; Esc o la flecha de volver regresan a la estantería~~ | hecho en `dev` (2026-12-17): tests de clics (abrir, reproducir, Esc, flecha, Enter); la sala sigue a su lista |

| 3.5 | ~~**El inicio es el salón de la casa**, de mediados de siglo: pared de yeso turquesa con listones de nogal, tarima y alfombra, la estantería en baldas flotantes, el aparador con tocadiscos, una monstera y, si sobra ancho, un reloj de sol, la lámpara de arco y una butaca. Dibujado en SVG con filtros de ruido (veta, yeso, lana) por `assets/generar-casa.py`. Las fundas se ajustan al alto para que quepa un estante entero~~ | hecho en `dev` (2026-12-17): capturas a 960×600, 1200×760 y 1700×950, de día, al atardecer y de noche |
| 3.6 | ~~**La ventana con el cielo de verdad** (módulo *caelum*): el sol y la luna en su altura real para la zona horaria del sistema, la luna con su fase, el color del cielo del alba a la noche, nubes del día que se mueven, estrellas y Vía Láctea, estrellas fugaces (muchas en las lluvias de meteoros del año) y una ciudad que enciende sus ventanas. La luz de la ventana tiñe el cuarto. Un día de cada 300 hay eclipse; cinco clics en el sol o la luna adelantan uno~~ | hecho en `dev` (2026-12-17): tests de salida y puesta del sol en Bogotá, fases, lluvias y zonas horarias; el cielo se redibuja cada minuto y las nubes cada diez, en otro hilo: en reposo 0,7 % de CPU, 44 MB |

## Fase 4 — La sala de vinilos

El diseño cambió al hacerla: en vez de un tocadiscos, el centro es la funda de la canción que
suena con el disco asomando y girando, y cada disco del mueble es una canción.

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 4.1 | ~~**Una sala acogedora:** la casa del inicio, con la ventana sobre el mueble de los discos (al principio era papel pintado, una lámpara y una planta). En el centro, la funda con la portada de la canción que suena (en alta resolución, recortada de la miniatura) y el disco girando a 33⅓ rpm. Ilustrada en SVG propio, generado por `assets/generar-sala.py`~~ | hecho en `dev` (2026-12-17): capturas a 960×600, 1200×760 y 1700×950; el disco girando gasta 2–3 % de un núcleo (era el 68 % con el disco en SVG); RAM 39 MB |
| 4.2 | ~~**Los discos de la sala:** uno por canción, hasta 160, con un color estable para cada una: en la lista que suena, lo que viene y luego lo que ya sonó; en otra, sus canciones en orden. Un clic pone esa canción, y si la lista no sonaba empieza por ella (`play --start`)~~ | hecho en `dev` (2026-12-17): prueba contra un motor real (39 discos, en orden); test de clics de un lomo |
| 4.3 | **Panel desplegable con las canciones** de la lista (#, título, artista y duración) y su buscador. Aparece encima de la sala, por un lado; se cierra al elegir una canción, y una chincheta lo deja abierto | tests de clics: elegir lo cierra, con la chincheta no; filtrar 3301 canciones |
| 4.4 | ~~**El ritual al cambiar de canción** (~1,5 s): el disco vuelve a su funda, de un sitio al azar del mueble sale otra, viaja al centro y baja la aguja. Se puede desactivar~~ | hecho en `dev` (2026-12-17): capturas de cada paso; test con los tres sonidos en orden |
| 4.5 | ~~**Efectos de sonido:** la funda al deslizarse, el disco que se guarda y la aguja con su crujido. Sintetizados por `generar-sala.py` (sin grabaciones de terceros), suenan con `pw-play` al volumen de la música, fuera de mpv, y se quitan con «Animaciones y sonidos»~~ | hecho en `dev` (2026-12-17): `pw-play` en Arch con PipeWire; test de la opción |
| 4.6 | Prueba de resistencia de la sala: una hora entrando, saliendo y eligiendo canciones | RAM y CPU estables |
| 4.8 | ~~**Cajones que se ordenan:** el mueble es bajo, de nogal con patas cónicas, con cajones de diez discos y su etiqueta de papel; se pasa de página si no caben. «Ordenar» los agrupa por lista, artista (iniciales), década, género o duración, y se recuerda. Década y género salen de MusicBrainz (módulo *genus*), en segundo plano, una consulta por segundo, solo para la sala abierta y guardados en la caché~~ | hecho en `dev` (2026-12-17): tests de los cajones, de los títulos de YouTube y de las respuestas; prueba contra MusicBrainz (Soda Stereo: 1990, Rock); test de clics del menú |
| 4.7 | ~~**La ficha de la canción**, al lado del disco: título, artistas, álbum, fecha de salida (o de subida), duración, reproducciones y su lugar en la lista. Sale de lo que yt-dlp ya descarga, guardado por canción (módulo *titulus*)~~ | hecho en `dev` (2026-12-17): prueba contra un motor real; tests de fechas y cifras |

## Fase 5 — «Ahora suena» (*Spira*)

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 5.1 | Portada en alta resolución: la cuadrada de YouTube Music si existe; si no, la miniatura recortada. Caché con límite | 10 canciones; tamaño de la caché |
| 5.2 | Colores dominantes de la portada, calculados en Rust sobre la imagen ya cargada | colores de 10 portadas comparados a ojo |
| 5.3 | Fondo difuminado: la portada reducida, desenfocada y ampliada, más un degradado con sus colores. Se oscurece si hace falta para que el texto se lea bien (contraste WCAG AA) | capturas con portadas claras, oscuras y muy saturadas |
| 5.4 | **En el centro, el disco a medio sacar:** la funda cuadrada con la portada tapa una mitad del vinilo y la otra asoma. Debajo, título, artista, la barra de progreso y los controles. El disco gira solo mientras suena, a pocos fotogramas por segundo, y el giro se puede quitar | capturas; CPU con giro y sin él; RAM |
| 5.5 | **Panel a la derecha con lo que sigue** (la cola) y su buscador, igual que el de la sala: se cierra al elegir y la chincheta lo deja abierto | tests de clics |
| 5.6 | Se entra con un clic en la portada de la barra y se sale con Esc; también en pantalla completa. Transición de ~400 ms al cambiar de canción | tests de clics |

## Fase 6 — KDE (reutiliza la portada en alta resolución de la 5.1)

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 6.1 | MPRIS completo: portada cuadrada en alta resolución, artista, duración y posición. El widget multimedia de KDE muestra la barra de progreso y permite avanzar | captura del widget de Plasma |
| 6.2 | Icono en la bandeja con menú (pausa, siguiente, abrir ventana). Cerrar la ventana no para la música | capturas; la música sigue al cerrar |

El aspecto del widget multimedia lo pone KDE. Lo que la app puede hacer es darle buenos datos:
portada nítida, artista y progreso.

## Fase 7 — Letras sincronizadas (karaoke)

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 7.1 | Letras de [LRCLIB](https://lrclib.net) (gratis, sin clave y con tiempos), buscadas por título, artista y duración. Caché en disco | `vestigium lyrics` muestra la de la canción que suena |
| 7.2 | Letra estática en «Ahora suena» | captura |
| 7.3 | Sincronizada: la posición de mpv se lee ~10 veces por segundo, solo con la letra abierta. La línea actual se resalta, las anteriores se atenúan y el texto se desplaza suave | desfase medido en 10 canciones; CPU con la letra abierta |
| 7.4 | Un clic en una línea salta a ese momento | tests de clics |
| 7.5 | Palabra por palabra cuando la letra trae esos tiempos; si no, línea por línea | captura en una canción con tiempos por palabra |
| 7.6 | Sin letra o en un concierto completo (como los Tiny Desk): un mensaje claro. Ajuste manual del desfase (±0,5 s) | captura |

Cuánto cubre: porcentaje de 20 canciones de «Little Piece Of Me» que tienen letra sincronizada.

## Fase 8 — Traducción al español

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 8.1 | Detectar el idioma de la letra sin conexión | 5 canciones en idiomas distintos |
| 8.2 | Traducir línea por línea conservando los tiempos. Caché por canción: cada letra se traduce una sola vez | inglés, japonés y portugués |
| 8.3 | Ver la original, la traducción o ambas (la traducción debajo, más pequeña) | captura |

Proveedor a decidir: DeepL API Free (clave propia, 500 000 caracteres al mes) o el mismo modelo
de IA de la fase 9.

## Fase 9 — IA: significado y datos curiosos

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 9.1 | En ajustes, el proveedor y la clave de cada usuario. Se guarda en el llavero de KDE, nunca en el repositorio ni en el paquete | la clave no aparece en `~/.config` ni en los registros |
| 9.2 | Panel «Sobre esta canción»: significado y datos curiosos con sus fuentes. Si no hay datos fiables lo dice, en vez de inventar | 10 canciones conocidas, revisadas contra las fuentes |
| 9.3 | El texto aparece a medida que llega. Caché por canción y botón para generar de nuevo | captura; una segunda apertura no gasta otra consulta |

## Fase 10 — Temas: vinilos, casetes, radio

Los vinilos son un tema, no el único: el mismo reproductor puede vestirse de otra época. Cada
tema cambia el soporte (el disco, la cinta, el dial), el mueble donde se guardan las canciones
y los sonidos, pero no lo que hace cada botón. La casa y la ventana con el cielo se comparten.

| Paso | Qué | Cómo se verifica |
|---|---|---|
| 10.1 | Separar el tema del resto: lo que dibuja el soporte, el mueble y los sonidos va en un componente por tema, con la misma interfaz (canción que suena, cola, cambio de canción) | la sala de vinilos se ve igual que antes; las pruebas de la ventana pasan sin cambios |
| 10.2 | Elegir el tema en ajustes, y que se recuerde | cambiar de tema y reabrir la ventana |
| 10.3 | **Casetes**: la cinta en un radiocasete, con los carretes girando y la ventanilla que muestra cuánto queda; las canciones, cintas con su etiqueta escrita a mano en un estante; al cambiar, la cinta sale y entra otra con su clac | captura; el gasto con la cinta girando no pasa del de los vinilos |
| 10.4 | **Radio**: un aparato de válvulas con el dial iluminado; cada canción es una emisora del dial y cambiar de canción es girar la aguja, con un poco de estática | captura y sonido; el dial lleva a la canción elegida |
| 10.5 | El color de la app y la luz de la casa acompañan a cada tema | captura del salón con cada tema, de día y de noche |
