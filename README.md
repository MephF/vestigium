# ytm-lite

Reproductor ultraligero de listas de YouTube Music para Linux.

- **mpv + yt-dlp** reproducen solo el audio, con una caché limitada a 16 MiB.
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

## Compilar e instalar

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
ytm-lite add <url> [--name <texto>] | list | remove <id>
```

`toggle` funciona como interruptor: si ya suena esa lista, la detiene; si suena otra, cambia.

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

## Detalles

- Una sola instancia a la vez; el estado vive en `$XDG_RUNTIME_DIR/ytm-lite/`.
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

**Cambios en la lista.** Al empezar a sonar, el motor vuelve a leer la lista de YouTube y ajusta
la cola en vivo: mete las canciones nuevas en posiciones al azar y quita las que ya no están.
Si llega a un video borrado o privado, la precarga lo saca de la cola antes de que suene.

## Ideas para más adelante

- Reordenar las listas arrastrándolas.
- Portada cuadrada de YouTube Music en lugar de la miniatura del video.
- Mostrar la canción siguiente en una notificación al cambiar.
