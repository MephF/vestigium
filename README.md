# Vestigium

*Vestigia manent*: las huellas permanecen.

Tus listas de YouTube Music como una colección de vinilos: un reproductor ultraligero para Linux.

**Por qué se llama así.** *Vestigium* es «huella» en latín: lo que una canción deja en ti cuando
termina. Y eso es, literalmente, un vinilo: el surco es la huella que el sonido talló en el
disco. Cada lista es un disco de tu colección, y cada disco guarda la huella de algo que viviste.

> *Agnosco veteris vestigia flammae*: «reconozco las huellas de la antigua llama».
> Virgilio, *Eneida* IV, 23.

El icono es un vinilo visto desde arriba cuyos surcos son las crestas de una huella dactilar.
Lo dibuja `assets/generar-icono.py`, con la etiqueta roja en Vestigium y ámbar en Officina.
Los títulos usan Cinzel, una letra con aire de inscripción romana, y el resto Inter; los
iconos son Material Symbols. Las tres tienen licencia libre (OFL y Apache 2.0, en
`ui/licencias/`) y van dentro del programa.

Antes se llamaba ytm-lite: al instalar Vestigium, tus listas y preferencias pasan solas a las
carpetas nuevas.

Lo que trajo cada versión y lo que falta por hacer está en el
[historial de cambios](CHANGELOG.md).

- **mpv + yt-dlp** reproducen solo el audio, con una caché limitada a 4 MiB (~60 MB de RAM
  estables, ver «Uso continuo»).
- **vestigium** (Rust, ~5–7 MB de RAM) controla mpv por IPC y lo publica en D-Bus como
  reproductor **MPRIS**. Así KDE Plasma o GNOME muestran título, artista, portada y controles,
  y funcionan las teclas multimedia.
- **vestigium-gui** (Rust + Slint, ~28 MB solo mientras está abierta) guarda tus listas: pegas
  el enlace y toma el nombre, el número de canciones y la portada de YouTube. Al cerrarla, la
  música sigue sonando.

```
vestigium-gui ──lanza──► vestigium ──IPC JSON──► mpv ──► yt-dlp ──► YouTube
     ▲                     │
     └──estado (1 s)───────┤
                           └──D-Bus (MPRIS)──► widget de KDE / teclas multimedia
```

Las listas se guardan en `~/.config/vestigium/playlists.json`; las portadas en
`~/.cache/vestigium/covers/` y las imágenes personalizadas en `~/.local/share/vestigium/icons/`.

## Requisitos

`mpv`, `yt-dlp`, `libnotify` (para `notify-send`), `ffmpeg` (recorta las imágenes) y `kdialog`
(diálogos de la ventana). Con el paquete de pacman llegan solos; para compilar hace falta Rust.

```sh
sudo pacman -S mpv yt-dlp libnotify ffmpeg kdialog rust
```

## Instalar (Arch, CachyOS, Manjaro…)

Vestigium tiene su propio repositorio de pacman, con los paquetes firmados. Se añade una vez y
las actualizaciones llegan con `sudo pacman -Syu`, como cualquier otro programa. Las
instrucciones también están en <https://mephf.github.io/vestigium>, para pasárselas a quien
quiera instalarlo.

1. Importa la clave con la que se firman los paquetes:

   ```sh
   curl -sL https://mephf.github.io/vestigium/vestigium.asc | sudo pacman-key --add -
   sudo pacman-key --lsign-key C154B0D83291C739E385CA6C1EEE1A7FB298EEC3
   ```

2. Añade esto al final de `/etc/pacman.conf`:

   ```ini
   [vestigium]
   Server = https://mephf.github.io/vestigium/estable
   ```

3. Instala y abre **Vestigium** desde el menú:

   ```sh
   sudo pacman -Syu vestigium
   ```

La clave también está en este repositorio (`packaging/arch/vestigium.asc`). Cada release trae
además el paquete suelto (`sudo pacman -U vestigium-*.pkg.tar.zst`).

### Vestigium Officina, la versión experimental

*Officina* es el taller en latín, donde se forja lo nuevo. Es Vestigium con lo último de la rama
`dev`: se actualiza con cada cambio, así que puede fallar. Se instala junto a la estable sin
pisarla, y se reconoce por el icono ámbar:

| | Vestigium | Vestigium Officina |
|---|---|---|
| Sale de | `main`, en cada versión | `dev`, en cada cambio |
| Comandos | `vestigium`, `vestigium-gui` | `vestigium-officina`, `vestigium-officina-gui` |
| Datos | `~/.config/vestigium`… | `~/.config/vestigium-officina`… |
| Repositorio de pacman | `[vestigium]` | `[vestigium-officina]` |

La primera vez que se abre, copia las listas y preferencias de la estable. Desde ahí cada una
guarda las suyas, así que un fallo de la experimental no toca tus listas de siempre. Para
instalarla, con la clave ya importada (paso 1 de arriba), añade a `/etc/pacman.conf`:

```ini
[vestigium-officina]
Server = https://mephf.github.io/vestigium/officina
```

y ejecuta `sudo pacman -Syu vestigium-officina`.

### Compilarlo tú

```sh
cd packaging/arch
makepkg -si
```

Compila lo que tenga commit en el repositorio (no los cambios sin guardar), pasa los tests y
lo instala como paquete `vestigium`: binarios en `/usr/bin`, lanzador e icono del sistema. Para
Officina, lo mismo desde `packaging/officina`, con la rama `dev` activa. Con cargo:
`cargo build --features officina`.

### Desinstalar

En la ventana, menú ⋮ → «Desinstalar…» muestra el comando con un botón para copiarlo (o
`vestigium uninstall` en la terminal). Con el paquete de pacman es:

```sh
vestigium purge --yes && sudo pacman -R vestigium   # borra tus listas y datos, y quita el programa
sudo pacman -R vestigium                           # quita el programa y conserva tus listas
```

pacman no toca las carpetas personales (así lo piden las normas de Arch), por eso el borrado
de datos lo hace `vestigium purge`. Si ya quitaste el paquete, al desinstalar avisa de qué
carpetas quedan.

Si antes lo instalaste a mano, borra esa copia: `~/.local/bin` va antes que `/usr/bin` en el
`PATH` y el lanzador de `~/.local/share/applications` tapa al del paquete.

```sh
rm ~/.local/bin/vestigium ~/.local/bin/vestigium-gui ~/.local/share/applications/vestigium.desktop
```

## Compilar e instalar a mano


```sh
cargo build --release
install -m755 target/release/vestigium target/release/vestigium-gui ~/.local/bin/
install -Dm644 assets/vestigium.svg ~/.local/share/icons/hicolor/scalable/apps/vestigium.svg
sed "s|^Exec=vestigium-gui|Exec=$HOME/.local/bin/vestigium-gui|" assets/vestigium.desktop \
  > ~/.local/share/applications/vestigium.desktop
```

La ventana usa el renderizador por software de Slint (sin OpenGL): no carga el driver de la
GPU, lo que ahorra decenas de MB.

## Uso

```sh
vestigium toggle <url> [--name <texto>] [--icon <ruta>] [--desktop <id>] [--shuffle|--no-shuffle] [-- <args de mpv>]
vestigium play <url> ...   # reproduce, reemplazando lo que suene
vestigium play <url> --start <id>  # empieza la lista por esa canción (id de YouTube)
vestigium stop | pause | next | prev | status
vestigium queue | jump <n>  # muestra la cola (con artista y duración) / salta a la canción n
vestigium prepare <n>       # deja lista la canción n de la cola, para que suene al saltar
vestigium shuffle [on|off]  # aleatorio o en orden (sin valor, cambia); se recuerda
vestigium seek <momento>    # va a ese momento: 1:30, 90, +10 o -10 (status muestra el tiempo)
vestigium volume [<0-100>]  # muestra o cambia el volumen (se recuerda entre sesiones)
vestigium normalize [on|off]  # igualar el volumen entre canciones (activado por defecto)
vestigium sleep [<minutos>|off]  # detiene la música dentro de unos minutos
vestigium log [<n>]         # últimos errores registrados
vestigium doctor            # comprueba programas, versión de yt-dlp y que YouTube sirva el audio
vestigium clear-cache       # borra portadas y canciones de arranque y las prepara de nuevo
vestigium purge [--yes]     # detiene la música y borra todas tus listas y datos
vestigium uninstall         # muestra el comando para desinstalar (copiar y pegar)
vestigium add <url> [--name <texto>] | list | remove <id>
```

`toggle` funciona como interruptor: si ya suena esa lista, la detiene; si suena otra, cambia.

Las listas suenan **en orden**, como en cualquier reproductor. `vestigium shuffle on` (o el
botón de la barra) pone el aleatorio, también con la música sonando: la canción actual sigue y
el resto se baraja; `shuffle off` devuelve la cola al orden de la lista. La elección se
recuerda. Pasar de canción estando en pausa la pone a sonar.

### La ventana

Pensada para PC, al estilo de Spotify: se abre a 1200×760 y no baja de 960×600. **F11** pone y
quita la pantalla completa (también el botón ⛶ de arriba a la derecha) y **Esc** cierra lo que
esté abierto encima y la **barra espaciadora** pausa y reanuda. Cada sección lleva su nombre
en latín y en español debajo: *Tabularium* (tu estantería), *Ordo* (la cola) y *Somnus* (el
temporizador).

- **Arriba**: el campo para pegar el enlace de una lista (clic derecho para pegar).
- **Tabularium, la estantería**: el inicio es el salón de una casa de mediados de siglo, y tus
  listas están en baldas de nogal. Por la ventana se ve el cielo de ahora: el sol o la luna
  (con su fase) donde están de verdad según tu zona horaria, nubes, estrellas y alguna estrella
  fugaz; en las noches de lluvia de meteoros pasan muchas más. Muy de vez en cuando hay un
  eclipse. El reloj de rayos de la pared da la hora de verdad. Cada lista es una funda de pie
  sobre un estante; la que suena tiene el disco asomando. Al pasar el ratón aparece ▶, que
  reproduce o detiene sin entrar; su menú ⋯ cambia el nombre o la imagen, la vuelve a cargar
  (con su portada) o la elimina. El hueco «+» del final lleva
  al campo del enlace. Con el teclado, las **flechas** eligen una funda y **Enter** la abre.
- **La sala de una lista**: un clic en su funda la abre. En el centro, la funda con la
  portada de la canción que suena y su disco girando; al lado, su ficha (título, artistas,
  álbum, fecha de salida, duración y reproducciones), con «Detener la lista» o «Reproducir la
  lista» y «Ver cola». Encima del mueble está la ventana. En el mueble, un disco por canción,
  en cajones de diez: un clic la pone. Al dejar el ratón sobre un disco se va preparando, así
  que al elegirlo suena casi al momento. «Ordenar» los agrupa por lista, artista, década, género
  o duración, con una etiqueta en cada cajón (las flechas pasan de cajones si no caben todos).
  Década y género se preguntan a MusicBrainz de diez en diez y se guardan. Al cambiar de
  canción, el disco vuelve a su funda y sale otra del mueble, con sus sonidos. La flecha de
  arriba o **Esc** vuelven a la estantería.
- **Barra inferior**: a la izquierda, portada, título y artista; en el centro, detener,
  aleatorio, anterior, pausa, siguiente y el temporizador, y debajo la **barra de progreso** (un clic o
  arrastrar avanza); a la derecha, la cola, el volumen (suena al momento mientras lo
  arrastras) y las opciones. Un clic en la portada,
  el título o el botón de la cola abre la **cola**, con artista y duración de cada canción y un
  buscador: un clic en una canción salta a ella (si aún no estaba precargada tarda 2–4 s, lo
  que se tarda en pedírsela a YouTube).
- **Opciones de la barra** (⋮) y la luna: «Igualar volumen», «Animaciones y sonidos» y
  temporizador (15, 30, 60 o 90 min); la barra indica cuánto falta para que se apague. El temporizador lo lleva el
  motor, así que funciona con la ventana cerrada.
- **Menú ⋮ de arriba**: borrar caché, desinstalar, borrar todos tus datos y «Acerca de», con
  la versión y la cita de Virgilio de la que sale el nombre.

### Igualar volumen

Los Tiny Desk varían mucho de volumen de un concierto a otro. mpv aplica el filtro
`dynaudnorm`, que ajusta el volumen poco a poco (mira 7,5 s de audio) sin aplastar la dinámica
de cada canción. Medido con seis conciertos de la lista:

| | Diferencia entre el más alto y el más bajo | CPU |
|---|---|---|
| Sin filtro | 6,1 dB | — |
| `dynaudnorm` (el elegido) | 1,5 dB | 0,1 % de un núcleo |
| `loudnorm` (EBU R128) | 2,6 dB | 4,1 % de un núcleo |

Se desactiva con `vestigium normalize off` o desde la ventana; las preferencias se guardan en
`~/.config/vestigium/settings.json`.

### Lanzador de ejemplo (`~/.local/share/applications/mi-lista.desktop`)

```ini
[Desktop Entry]
Type=Application
Name=Mi lista
Exec=/home/USUARIO/.local/bin/vestigium toggle "https://music.youtube.com/playlist?list=..." --name "Mi lista" --icon /ruta/icono.png --desktop mi-lista
Icon=/ruta/icono.png
Terminal=false
Categories=AudioVideo;Audio;
```

`--desktop` debe coincidir con el nombre del archivo `.desktop` (sin extensión): KDE lo usa
para mostrar el icono del reproductor.

### Si algo no suena

`vestigium doctor` revisa que estén mpv, yt-dlp, deno, curl, ffmpeg, notify-send y kdialog;
que yt-dlp tenga menos de 30 días (YouTube cambia a menudo y un yt-dlp viejo es la causa más
común de fallos); que mpv acepte las opciones de ahorro de memoria; que haya D-Bus; y, con una
canción de tus listas, que YouTube entregue de verdad el audio con el cliente `visionos` (o con
el de por defecto si ese falla). Termina con error si algo impide reproducir. Los errores de
cada sesión quedan en el registro (`vestigium log`).

La ventana también avisa al abrirse si yt-dlp tiene más de 30 días o no está instalado.

**Sin internet.** Si se corta la conexión mientras suena, la música se detiene donde iba (sin
saltarse el resto de la lista), avisa con una notificación y la ventana muestra «Sin conexión a
internet». Cuando vuelve, sigue sola desde la canción que no pudo cargar. Al darle ▶ sin
conexión, espera unos segundos por si está volviendo (p. ej. al despertar el portátil) y, si
no, lo dice.

### Datos que guarda y cómo limpiarlos

| Carpeta | Qué guarda |
|---|---|
| `~/.config/vestigium/` | tus listas guardadas y preferencias (volumen, igualar volumen) |
| `~/.cache/vestigium/` | portadas, miniaturas de canciones (como mucho 30), canciones de arranque, y el género y año de cada canción |
| `~/.local/share/vestigium/` | imágenes personalizadas de las listas |
| `~/.local/state/vestigium/` | registro de errores |

Menú ⋮ de la ventana → «Borrar caché» (`vestigium clear-cache`) vacía la caché y la vuelve a
preparar: sirve si una portada no se actualiza o la primera canción no suena. «Borrar todos mis
datos…» (`vestigium purge`) detiene la música y borra las cuatro carpetas; pide confirmación.

Al ordenar los discos de una sala por década o género, Vestigium pregunta a
[MusicBrainz](https://musicbrainz.org) por el artista y el título de esas canciones (y nada
más: ni quién eres ni qué escuchas aparte de eso), identificándose con el nombre del programa y
la dirección de este repositorio, como pide su servicio. Con «Lista», «Artista» o «Duración» no
se conecta a nada.

## Detalles

- Una sola instancia a la vez; el estado vive en `$XDG_RUNTIME_DIR/vestigium/`.
- Los errores del motor, de mpv y de yt-dlp se guardan en `~/.local/state/vestigium/vestigium.log`
  (con fecha; al pasar de 256 KiB se renombra a `vestigium.log.1`). Cuando la ventana lanza el
  motor no hay terminal donde verlos: `vestigium log` muestra los últimos.
- mpv se lanza con `--load-scripts=no` para que el plugin `mpv-mpris` (si está instalado)
  no publique un segundo reproductor.
- La portada es la miniatura del video (`i.ytimg.com/vi/<id>/mqdefault.jpg`); KDE la descarga.
- Si vestigium muere de golpe, el kernel termina mpv (`PR_SET_PDEATHSIG`).
- Las listas deben ser públicas o no listadas.

## Por qué es rápido (y el asunto de los 403)

Resolver la URL de audio de una canción con yt-dlp tarda segundos; si lo hace mpv al empezar
cada canción, se oye un silencio. vestigium lo evita así:

- **Precarga**: mientras suena una canción, resuelve las dos siguientes y las cambia en la cola
  de mpv por su URL directa (`src/prefetch.rs`). Cambiar de canción tarda < 0,2 s.
- **Canción de arranque**: cada lista guardada tiene una canción ya resuelta en
  `~/.cache/vestigium/warm/` (`src/warm.rs`); ▶ empieza por ella (~0,2 s). Se renueva al abrir
  la ventana y tras cada reproducción, porque las URL caducan a las ~6 h.
- **Cola propia**: las canciones de cada lista se guardan, así que no hace falta pedirle la
  lista a YouTube al arrancar.

**Los 403.** YouTube no entrega el audio hasta que habría terminado el anuncio previo al video:
antes de eso googlevideo responde `403` a cualquier petición (con o sin cabeceras o rangos).
yt-dlp lo sabe (`available_at` en su JSON; «Sleeping N seconds as required by the site») pero
mpv no. El anuncio depende del cliente que simula yt-dlp: al de por defecto (`tv_samsung`) le
ponen uno de ~6 s y a `visionos` ninguno. Por eso vestigium pide el audio como `visionos`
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

### Los nombres del código

Cada parte se llama con una palabra latina que dice lo que hace. El porqué está en la cabecera
de cada archivo:

| Archivo | Significado | Qué hace |
|---|---|---|
| `src/cor.rs` | *Cor*, el corazón | El motor: controla mpv mientras suena la música (`vestigium`) |
| `src/facies.rs` | *Facies*, el rostro | La ventana (`vestigium-gui`) |
| `ui/vestigium.slint` | | Cómo se ve la ventana (componente `Vestigium`) |
| `src/tabularium.rs` | *Tabularium*, el archivo de Roma | Guarda tus listas |
| `src/ordo.rs` | *Ordo*, el orden | La cola de canciones |
| `src/praecursor.rs` | *Praecursor*, el que se adelanta | Prepara las canciones siguientes |
| `src/praeludium.rs` | *Praeludium*, el preludio | La canción lista para arrancar al instante |
| `src/arbitrium.rs` | *Arbitrium*, el albedrío | Tus preferencias |
| `src/caelum.rs` | *Caelum*, el cielo | El cielo de la ventana, según la hora |
| `src/genus.rs` | *Genus*, el linaje | Género y año de cada canción, y el orden de los cajones |
| `src/annales.rs` | *Annales*, la crónica | El registro de errores |
| `src/medicus.rs` | *Medicus*, el médico | `vestigium doctor` |
| `src/lustratio.rs` | *Lustratio*, la purificación | Borrar caché y datos |
| `src/custos.rs` | *Custos*, el guardián | Una sola instancia a la vez |
| `src/nuntius.rs` | *Nuntius*, el mensajero | MPRIS: le cuenta al escritorio qué suena |
| `src/organum.rs` | *Organum*, el instrumento | Habla con mpv |
| `src/nexus.rs` | *Nexus*, el lazo | Comprueba la conexión a internet |
| `ui/ornatus.slint` | *Ornatus*, el atuendo | Colores, letras, espaciados y tamaños de la interfaz |
| `ui/signa.slint` | *Signa*, las señales | Los iconos |
| `ui/litterae/` | *Litterae*, las letras | Las tipografías, Cinzel e Inter |

### CI

La CI (GitHub Actions, en un contenedor de Arch) revisa cada push a `main` y `dev`, y cada PR:
`cargo fmt --check`, `cargo clippy -D warnings` y los tests. Al subir un tag `v*` compila el
PKGBUILD y añade a la release el paquete de pacman, el tarball con los binarios y
`SHA256SUMS`; si la release no existe, la crea con las notas de
`.github/release-notes/<tag>.md` (o, si falta, con el mensaje del tag) (las versiones con guion,
como `-alpha.3`, quedan como previas). Con cada push a `dev` compila Vestigium Officina
(`packaging/officina`).

Después de cualquiera de las dos, actualiza los repositorios de pacman en GitHub Pages
(<https://mephf.github.io/vestigium>, con `packaging/arch/publicar-repo.sh`): la estable en
`estable/` y la Officina en `officina/`, firmados con la clave guardada como secreto
`VESTIGIUM_FIRMA_GPG`. Así las releases quedan solo para las versiones. Desde la pestaña
Actions se puede lanzar a mano para obtener el paquete sin publicar nada.

### Ramas y cómo colaborar

- **`main`** es la versión estable: de ella salen las versiones de Vestigium.
- **`dev`** es la experimental: ahí entra lo nuevo hasta que está probado. Cada cambio en `dev`
  se publica como Vestigium Officina.

Para proponer un cambio, haz un fork, crea una rama desde `dev` y abre un PR hacia `dev`. Ningún
PR entra sin la revisión del dueño del proyecto. Los detalles están en
[CONTRIBUTING.md](CONTRIBUTING.md).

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
