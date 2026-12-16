# ytm-lite

Reproductor ultraligero de listas de YouTube Music para Linux.

- **mpv + yt-dlp** reproducen solo el audio, con una caché limitada a 4 MiB (~60 MB de RAM
  estables, ver «Uso continuo»).
- **ytm-lite** (Rust, ~5–7 MB de RAM) controla mpv por IPC y lo publica en D-Bus como
  reproductor **MPRIS**. Así KDE Plasma o GNOME muestran título, artista, portada y controles,
  y funcionan las teclas multimedia.
- **ytm-lite-gui** (Rust + Slint, ~21 MB solo mientras está abierta) guarda tus listas: pegas
  el enlace y toma el nombre, el número de canciones y la portada de YouTube. Al cerrarla, la
  música sigue sonando.

```
ytm-lite-gui ──lanza──► ytm-lite ──IPC JSON──► mpv ──► yt-dlp ──► YouTube
     ▲                     │
     └──estado (1 s)───────┤
                           └──D-Bus (MPRIS)──► widget de KDE / teclas multimedia
```

Las listas se guardan en `~/.config/ytm-lite/playlists.json`; las portadas en
`~/.cache/ytm-lite/covers/` y las imágenes personalizadas en `~/.local/share/ytm-lite/icons/`.

## Requisitos

`mpv`, `yt-dlp`, `libnotify` (para `notify-send`), `ffmpeg` (recorta las imágenes),
`kdialog` (diálogos de la ventana) y Rust para compilar.

```sh
sudo pacman -S mpv yt-dlp libnotify ffmpeg kdialog rust
```

## Instalar con pacman (Arch, CachyOS…)

```sh
cd packaging/arch
makepkg -si
```

Compila lo que tenga commit en el repositorio (no los cambios sin guardar), pasa los tests y
lo instala como paquete `ytm-lite`: binarios en `/usr/bin`, lanzador e icono del sistema.
Para actualizar, `git pull` y otra vez `makepkg -si`; para quitarlo, `sudo pacman -R ytm-lite`.
Cada release trae también el paquete ya compilado (`sudo pacman -U ytm-lite-*.pkg.tar.zst`).

### Desinstalar

En la ventana, menú ⋮ → «Desinstalar…» muestra el comando con un botón para copiarlo (o
`ytm-lite uninstall` en la terminal). Con el paquete de pacman es:

```sh
ytm-lite purge --yes && sudo pacman -R ytm-lite   # borra tus listas y datos, y quita el programa
sudo pacman -R ytm-lite                           # quita el programa y conserva tus listas
```

pacman no toca las carpetas personales (así lo piden las normas de Arch), por eso el borrado
de datos lo hace `ytm-lite purge`. Si ya quitaste el paquete, al desinstalar avisa de qué
carpetas quedan.

Si antes lo instalaste a mano, borra esa copia: `~/.local/bin` va antes que `/usr/bin` en el
`PATH` y el lanzador de `~/.local/share/applications` tapa al del paquete.

```sh
rm ~/.local/bin/ytm-lite ~/.local/bin/ytm-lite-gui ~/.local/share/applications/ytm-lite-gui.desktop
```

## Compilar e instalar a mano


```sh
cargo build --release
install -m755 target/release/ytm-lite target/release/ytm-lite-gui ~/.local/bin/
install -Dm644 assets/ytm-lite.svg ~/.local/share/icons/hicolor/scalable/apps/ytm-lite.svg
sed "s|^Exec=ytm-lite-gui|Exec=$HOME/.local/bin/ytm-lite-gui|" assets/ytm-lite-gui.desktop \
  > ~/.local/share/applications/ytm-lite-gui.desktop
```

La ventana usa el renderizador por software de Slint (sin OpenGL): no carga el driver de la
GPU, lo que ahorra decenas de MB.

## Uso

```sh
ytm-lite toggle <url> [--name <texto>] [--icon <ruta>] [--desktop <id>] [--no-shuffle] [-- <args de mpv>]
ytm-lite play <url> ...   # reproduce, reemplazando lo que suene
ytm-lite stop | pause | next | prev | status
ytm-lite queue | jump <n>  # muestra la cola / salta a la canción n
ytm-lite volume [<0-100>]  # muestra o cambia el volumen (se recuerda entre sesiones)
ytm-lite normalize [on|off]  # igualar el volumen entre canciones (activado por defecto)
ytm-lite sleep [<minutos>|off]  # detiene la música dentro de unos minutos
ytm-lite log [<n>]         # últimos errores registrados
ytm-lite doctor            # comprueba programas, versión de yt-dlp y que YouTube sirva el audio
ytm-lite clear-cache       # borra portadas y canciones de arranque y las prepara de nuevo
ytm-lite purge [--yes]     # detiene la música y borra todas tus listas y datos
ytm-lite uninstall         # muestra el comando para desinstalar (copiar y pegar)
ytm-lite add <url> [--name <texto>] | list | remove <id>
```

`toggle` funciona como interruptor: si ya suena esa lista, la detiene; si suena otra, cambia.

### La ventana

- **Listas**: ▶ reproduce o detiene; su menú ⋮ cambia el nombre o la imagen, o la elimina.
- **Barra de reproducción**: portada y título de la canción, anterior, pausa, siguiente y
  detener. Un clic en la portada o el título abre la **cola**: un clic en una canción salta a
  ella (si aún no estaba precargada tarda 2–4 s, lo que se tarda en pedírsela a YouTube).
- **Menú ⋮ de la barra**: volumen, «Igualar volumen» y temporizador (15, 30, 60 o 90 min);
  la barra indica cuánto falta para que se apague. El temporizador lo lleva el motor, así que
  funciona con la ventana cerrada.
- **Menú ⋮ del encabezado**: borrar caché, desinstalar y borrar todos tus datos.

### Igualar volumen

Los Tiny Desk varían mucho de volumen de un concierto a otro. mpv aplica el filtro
`dynaudnorm`, que ajusta el volumen poco a poco (mira 7,5 s de audio) sin aplastar la dinámica
de cada canción. Medido con seis conciertos de la lista:

| | Diferencia entre el más alto y el más bajo | CPU |
|---|---|---|
| Sin filtro | 6,1 dB | — |
| `dynaudnorm` (el elegido) | 1,5 dB | 0,1 % de un núcleo |
| `loudnorm` (EBU R128) | 2,6 dB | 4,1 % de un núcleo |

Se desactiva con `ytm-lite normalize off` o desde la ventana; las preferencias se guardan en
`~/.config/ytm-lite/settings.json`.

### Lanzador de ejemplo (`~/.local/share/applications/mi-lista.desktop`)

```ini
[Desktop Entry]
Type=Application
Name=Mi lista
Exec=/home/USUARIO/.local/bin/ytm-lite toggle "https://music.youtube.com/playlist?list=..." --name "Mi lista" --icon /ruta/icono.png --desktop mi-lista
Icon=/ruta/icono.png
Terminal=false
Categories=AudioVideo;Audio;
```

`--desktop` debe coincidir con el nombre del archivo `.desktop` (sin extensión): KDE lo usa
para mostrar el icono del reproductor.

### Si algo no suena

`ytm-lite doctor` revisa que estén mpv, yt-dlp, deno, curl, ffmpeg, notify-send y kdialog;
que yt-dlp tenga menos de 30 días (YouTube cambia a menudo y un yt-dlp viejo es la causa más
común de fallos); que mpv acepte las opciones de ahorro de memoria; que haya D-Bus; y, con una
canción de tus listas, que YouTube entregue de verdad el audio con el cliente `visionos` (o con
el de por defecto si ese falla). Termina con error si algo impide reproducir. Los errores de
cada sesión quedan en el registro (`ytm-lite log`).

La ventana también avisa al abrirse si yt-dlp tiene más de 30 días o no está instalado.

### Datos que guarda y cómo limpiarlos

| Carpeta | Qué guarda |
|---|---|
| `~/.config/ytm-lite/` | tus listas guardadas y preferencias (volumen, igualar volumen) |
| `~/.cache/ytm-lite/` | portadas, miniaturas de canciones (como mucho 30) y canciones de arranque |
| `~/.local/share/ytm-lite/` | imágenes personalizadas de las listas |
| `~/.local/state/ytm-lite/` | registro de errores |

Menú ⋮ de la ventana → «Borrar caché» (`ytm-lite clear-cache`) vacía la caché y la vuelve a
preparar: sirve si una portada no se actualiza o la primera canción no suena. «Borrar todos mis
datos…» (`ytm-lite purge`) detiene la música y borra las cuatro carpetas; pide confirmación.

## Detalles

- Una sola instancia a la vez; el estado vive en `$XDG_RUNTIME_DIR/ytm-lite/`.
- Los errores del motor, de mpv y de yt-dlp se guardan en `~/.local/state/ytm-lite/ytm-lite.log`
  (con fecha; al pasar de 256 KiB se renombra a `ytm-lite.log.1`). Cuando la ventana lanza el
  motor no hay terminal donde verlos: `ytm-lite log` muestra los últimos.
- mpv se lanza con `--load-scripts=no` para que el plugin `mpv-mpris` (si está instalado)
  no publique un segundo reproductor.
- La portada es la miniatura del video (`i.ytimg.com/vi/<id>/mqdefault.jpg`); KDE la descarga.
- Si ytm-lite muere de golpe, el kernel termina mpv (`PR_SET_PDEATHSIG`).
- Las listas deben ser públicas o no listadas.

## Por qué es rápido (y el asunto de los 403)

Resolver la URL de audio de una canción con yt-dlp tarda segundos; si lo hace mpv al empezar
cada canción, se oye un silencio. ytm-lite lo evita así:

- **Precarga**: mientras suena una canción, resuelve las dos siguientes y las cambia en la cola
  de mpv por su URL directa (`src/prefetch.rs`). Cambiar de canción tarda < 0,2 s.
- **Canción de arranque**: cada lista guardada tiene una canción ya resuelta en
  `~/.cache/ytm-lite/warm/` (`src/warm.rs`); ▶ empieza por ella (~0,2 s). Se renueva al abrir
  la ventana y tras cada reproducción, porque las URL caducan a las ~6 h.
- **Cola propia**: las canciones de cada lista se guardan, así que no hace falta pedirle la
  lista a YouTube al arrancar.

**Los 403.** YouTube no entrega el audio hasta que habría terminado el anuncio previo al video:
antes de eso googlevideo responde `403` a cualquier petición (con o sin cabeceras o rangos).
yt-dlp lo sabe (`available_at` en su JSON; «Sleeping N seconds as required by the site») pero
mpv no. El anuncio depende del cliente que simula yt-dlp: al de por defecto (`tv_samsung`) le
ponen uno de ~6 s y a `visionos` ninguno. Por eso ytm-lite pide el audio como `visionos`
(sin espera y en ~2 s en vez de ~4,5 s) y, si deja de funcionar, usa el de por defecto
respetando `available_at`.

**URL que solo sirven el principio.** Más o menos 1 de cada 5 veces, `visionos` da una URL de la
que YouTube solo entrega el primer ~1 MB (~50 s de audio): mpv pide trozos de 10 MB, recibe `403`
y salta la canción. Medido con 40 canciones, al pedir el último KB de cada URL se separan las
buenas de las malas sin error (31 y 9). Así que, antes de dar por buena una URL, la precarga
pide su último KB (~0,2 s); si da `403` pide otra a `visionos` y, si vuelve a pasar, usa el
cliente por defecto. Y si aun así mpv no puede abrir una canción precargada, el motor pide otra
URL y vuelve a ella en vez de saltarla.

**Cambios en la lista.** Al empezar a sonar, el motor vuelve a leer la lista de YouTube y ajusta
la cola en vivo: mete las canciones nuevas en posiciones al azar y quita las que ya no están.
Los videos eliminados (por derechos de autor, por su autor) no entran en la cola: YouTube ya no
da su título. Si llega a uno borrado o privado después, la precarga lo saca de la cola antes de
que suene.

## Uso continuo

Está pensado para dejarlo sonando sin límite de tiempo, sin que la memoria crezca:

- **mpv**: caché de 4 MiB hacia adelante y 1 MiB hacia atrás, sin los scripts Lua integrados
  (interfaz en pantalla, consola…) y con `MALLOC_ARENA_MAX=2` para que glibc no acumule
  memoria entre canciones. Las opciones que el mpv instalado no reconozca no se pasan, para que
  un cambio de versión no impida arrancar.
- **Motor**: los datos de las URL caducadas o quitadas de la cola se descartan; la anterior se
  renueva tras una pausa larga para que «Anterior» siga funcionando.

Prueba de resistencia (40 min, cambio de canción cada 30 s, 80 canciones):

| | v0.1.0-alpha.1 | v0.1.0-alpha.2 |
|---|---|---|
| mpv al arrancar | 56 MB | 38 MB |
| mpv a los 40 min | 235 MB | 61 MB (estable desde el minuto 25) |
| Motor | 4,9 MB | 4,8 MB |
| Errores | 0 | 0 |

Igualar volumen (alpha.5, `dynaudnorm`), comparado con la alpha.4 a la vez y en las mismas
condiciones (40 min, cambio de canción cada 30 s):

| | v0.1.0-alpha.4 | v0.1.0-alpha.5 |
|---|---|---|
| mpv al arrancar | 75 MB | 88 MB |
| mpv a los 40 min | 97 MB (estable desde el minuto 25) | 103 MB (estable desde el minuto 25) |
| CPU de mpv (media) | 1,26 % de un núcleo | 1,27 % de un núcleo |
| Motor | 7,6 MB · 0,15 s de CPU | 7,4 MB · 0,15 s de CPU |
| Ventana | 21,8 MB | 22,5 MB |

El filtro guarda unos segundos de audio para ajustar el volumen: cuesta ~6 MB fijos que no
crecen con el tiempo, y la CPU no cambia.

## Desarrollo

La CI (GitHub Actions, en un contenedor de Arch) revisa cada push a `main` y cada PR:
`cargo fmt --check`, `cargo clippy -D warnings` y los tests. Al subir un tag `v*` compila el
PKGBUILD y añade a la release el paquete de pacman, el tarball con los binarios y
`SHA256SUMS`; si la release no existe, la crea con las notas de
`.github/release-notes/<tag>.md` (o, si falta, con el mensaje del tag) (las versiones con guion,
como `-alpha.3`, quedan como previas). Desde la pestaña Actions se puede lanzar a mano para
obtener el paquete sin publicar nada.

## Ideas para más adelante

- Reordenar las listas arrastrándolas.
- Portada cuadrada de YouTube Music en lugar de la miniatura del video.
- Mostrar la canción siguiente en una notificación al cambiar.

## Licencia

GPL-3.0 o posterior (`GPL-3.0-or-later`): puedes usarlo, estudiarlo, modificarlo y compartirlo;
las versiones modificadas que se distribuyan tienen que seguir siendo libres con la misma
licencia. Texto completo en [`LICENSE`](LICENSE).

Este proyecto no está afiliado a Google ni a YouTube, ni cuenta con su respaldo. No aloja ni
redistribuye música: reproduce con mpv y yt-dlp lo que YouTube sirve a cada usuario.
