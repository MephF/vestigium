# Historial de cambios

Lo que falta por hacer y lo que trajo cada versión de Vestigium. El detalle de cada paso
pendiente (qué es y cómo se verifica) está en la [hoja de ruta](docs/ROADMAP.md).

| Marca | Significa |
|---|---|
| ✅ | Hecho y publicado en una versión estable |
| 🔧 | Hecho en `dev`: se puede probar en Vestigium Officina, todavía no en la estable |
| ⬜ | Pendiente |
| ⏸ | Bloqueado por algo externo |

## Pendiente

### Fase 0: publicar
- ✅ 0.1 Licencia GPL-3.0, nombre (Vestigium · *Vestigia manent*) y correo anónimo en los commits
- ✅ 0.2 `LICENSE`, aviso de no afiliación, `CONTRIBUTING.md`, plantilla de PR y `CODEOWNERS`
- ✅ 0.3 Ramas `main` (estable) y `dev` (experimental), con reglas para los PR
- ✅ 0.4 Primera versión estable: 0.1.0
- ✅ 0.4b Repositorio propio de pacman, con paquetes firmados, en https://mephf.github.io/vestigium
- ⏸ 0.5 PKGBUILD para AUR (`vestigium-bin`). AUR no admite cuentas nuevas por ahora
- ⏸ 0.6 Cuenta de AUR y primera subida
- ⏸ 0.7 La CI actualiza AUR con cada versión estable

### Fase 1: identidad y sistema de diseño
- 🔧 1.1 Icono nuevo: un vinilo cuyos surcos forman una huella dactilar
- 🔧 1.1b Tipografía serif tipo inscripción romana para el logo y los títulos
- 🔧 1.1c Títulos de sección en latín con el español debajo, y la cita de la *Eneida* en «Acerca de»
- 🔧 1.2 Colores, letra, espaciados y radios definidos en un solo sitio
- 🔧 1.3 Escala grande para PC: ventana mínima de 960×600 y pantalla completa con F11
- 🔧 1.4 Un solo juego de iconos con licencia libre

### Fase 2: lo que le falta a la barra
- 🔧 2.1 La barra espaciadora pausa y reanuda
- 🔧 2.2 Guardar artista y duración de cada canción
- 🔧 2.3 Avanzar a un momento de la canción (`vestigium seek`)
- 🔧 2.4 Barra de progreso con tiempos en la barra inferior; un clic o arrastrar avanza
- 🔧 2.5 Buscar canciones dentro de una lista (por ahora en la cola; la sala y «Ahora suena» lo reutilizan)

### Fase 3: la estantería (el inicio)
- 🔧 3.1 Tus listas como fundas cuadradas en estantes de madera, en vez de una lista vertical
- 🔧 3.2 La que suena tiene el disco asomando de su funda
- 🔧 3.3 ▶ y menú ⋯ en cada funda, y un hueco con «+» para añadir una lista
- 🔧 3.4 Un clic en una funda abre su sala de vinilos; Esc vuelve a la estantería
- 🔧 3.5 El inicio es el salón de la casa, de mediados de siglo: pared de yeso con listones de nogal, aparador con tocadiscos, monstera y, si sobra ancho, lámpara de arco y butaca
- 🔧 3.6 La ventana muestra el cielo de ahora: el sol y la luna (con su fase) en su sitio según la hora y la zona horaria, nubes, estrellas, estrellas fugaces y las lluvias de meteoros del año; su luz tiñe el cuarto. Un eclipse muy de vez en cuando (y un secreto para adelantarlo)

### Fase 4: la sala de vinilos
- 🔧 4.1 Una sala acogedora, la misma casa que el inicio con su ventana, y en el centro la funda de la canción que suena con su disco girando
- 🔧 4.2 Cada disco del mueble de la sala es una canción de la lista (hasta 160): lo que viene y lo que ya sonó
- ⬜ 4.3 Panel desplegable con las canciones y un buscador, encima de la sala: se cierra al elegir y una chincheta lo deja abierto
- 🔧 4.4 Al cambiar de canción, el disco vuelve a su funda, sale otra de un sitio al azar del mueble, viaja al centro y baja la aguja
- 🔧 4.5 Sonidos propios de la funda, el disco que se guarda y la aguja, al volumen de la música, y la opción de quitarlos con las animaciones
- ⬜ 4.6 Prueba de resistencia de una hora en la sala
- 🔧 4.7 La ficha de la canción junto al disco: título, artistas, álbum, fecha de salida, duración y reproducciones
- 🔧 4.8 Los discos en un mueble bajo de nogal, en cajones de diez con etiqueta, que se ordenan por lista, artista, década, género o duración (género y año de MusicBrainz), con páginas si no caben

### Fase 5: «Ahora suena»
- ⬜ 5.1 Portada en alta resolución
- ⬜ 5.2 Colores dominantes de la portada
- ⬜ 5.3 Fondo difuminado con esos colores
- ⬜ 5.4 En el centro, medio vinilo asomando bajo su funda cuadrada, con la barra de progreso y los controles; el disco gira mientras suena (se puede quitar)
- ⬜ 5.5 Panel a la derecha con lo que sigue y un buscador, con chincheta
- ⬜ 5.6 Entrar con un clic en la portada y salir con Esc, con una transición corta al cambiar de canción

### Fase 6: KDE
- ⬜ 6.1 Widget multimedia con barra de progreso y portada nítida
- ⬜ 6.2 Icono en la bandeja del sistema con menú

### Fase 7: letras sincronizadas (karaoke)
- ⬜ 7.1 Letras de LRCLIB, con caché (`vestigium lyrics`)
- ⬜ 7.2 Letra estática en «Ahora suena»
- ⬜ 7.3 Letra sincronizada: la línea actual resaltada y desplazamiento suave
- ⬜ 7.4 Un clic en una línea salta a ese momento
- ⬜ 7.5 Palabra por palabra cuando la letra trae esos tiempos
- ⬜ 7.6 Mensaje claro sin letra, y ajuste manual del desfase

### Fase 8: traducción al español
- ⬜ 8.1 Detectar el idioma de la letra
- ⬜ 8.2 Traducir línea por línea conservando los tiempos
- ⬜ 8.3 Ver la original, la traducción o ambas

### Fase 9: IA, significado y datos curiosos
- ⬜ 9.1 Proveedor y clave de cada usuario, guardada en el llavero de KDE
- ⬜ 9.2 Panel «Sobre esta canción», con sus fuentes
- ⬜ 9.3 El texto aparece a medida que llega, con caché por canción

### Fase 10: temas (vinilos, casetes, radio)
- ⬜ 10.1 Separar el tema del resto: el soporte, el mueble y los sonidos de cada tema, con lo mismo por debajo
- ⬜ 10.2 Elegir el tema en ajustes, y que se recuerde
- ⬜ 10.3 Casetes: un radiocasete con los carretes girando y cintas con etiqueta escrita a mano
- ⬜ 10.4 Radio: un aparato de válvulas con el dial iluminado, y cada canción una emisora
- ⬜ 10.5 El color de la app y la luz de la casa acompañan a cada tema

### Ideas sueltas
- ⬜ Reordenar las listas arrastrándolas
- ⬜ Notificación con la canción siguiente

## En `dev`, todavía sin versión estable

- 🔧 **Icono nuevo.** Un vinilo visto desde arriba cuyos surcos son las crestas de una huella dactilar: la huella del sonido en el disco, y la tuya. Etiqueta roja en Vestigium y ámbar en Officina. Tiene una versión simplificada para 16–32 px, un filo de luz para que se vea sobre paneles oscuros, y también aparece en la cabecera de la ventana.
- 🔧 **Aspecto de reproductor moderno, al estilo de Spotify.** Fondo negro con el panel de las listas redondeado y un velo del color de la app (rojo, o ámbar en la Officina), botones en píldora y en círculo, y el ▶ de la barra en blanco.
- 🔧 **Pensada para PC.** Se abre a 1200×760 y no baja de 960×600, con letra de 15 px y botones de 40–48 px. La barra inferior va a todo el ancho: lo que suena a la izquierda, los controles en el centro y la cola y el volumen a la derecha.
- 🔧 **Pantalla completa** con F11 o con su botón. Esc cierra la cola, los paneles o la pantalla completa.
- 🔧 **Letras propias.** Cinzel, con aire de inscripción romana, para el nombre y los títulos; Inter para el resto. Van dentro del programa, así que se ven igual en cualquier equipo.
- 🔧 **Títulos en latín** con el español debajo: *Tabularium* (tu colección), *Ordo* (la cola) y *Somnus* (el temporizador).
- 🔧 **«Acerca de»**, en el menú ⋮, con la versión y la cita de la *Eneida* de la que sale el nombre: «Agnosco veteris vestigia flammae».
- 🔧 **Iconos** de un solo juego, Material Symbols Rounded, con licencia libre.
- 🔧 Los colores, letras y tamaños de la interfaz, definidos en un solo sitio.
- 🔧 **La barra espaciadora pausa y reanuda** en la ventana. Mientras escribes un enlace, escribe un espacio; Enter, Esc o un clic fuera sacan el cursor del campo.
- 🔧 **Artista y duración de cada canción**, guardados con la lista. `vestigium queue` los muestra.
- 🔧 **`vestigium seek`** va a un momento de la canción (`1:30`, `90`, `+10`, `-10`), y `vestigium status` muestra por dónde va.
- 🔧 **El inicio es una estantería de vinilos**: cada lista es una funda sobre un estante de madera, la que suena con el disco asomando; ▶ al pasar el ratón, ⋯ con sus opciones y un hueco «+» para añadir. Se navega con las flechas y Enter.
- 🔧 **El inicio es el salón de la casa.** La estantería es un mueble de madera con cornisa, fondo de tablas y zócalo, y «Tabularium» queda en la pared. Si sobra ancho, a un lado hay una ventana de noche con un poto en el alféizar y al otro una lámpara de pie encendida junto a un sillón. Las fundas se ajustan al alto de la ventana para que siempre quepa un estante entero.
- 🔧 **Cada lista abre su sala de vinilos.** En el centro, la funda con la portada de la canción que suena (no la de la lista) y el disco asomando y girando a 33⅓ rpm; al lado, su ficha: título, artistas, álbum, fecha de salida, duración y reproducciones. En el mueble de la izquierda, un disco por canción: un clic la pone, y si la lista no sonaba empieza por ella.
- 🔧 **El cambio de canción es un pequeño ritual**: el disco vuelve a su funda, sale otra del mueble, viaja al centro y baja la aguja, con sus sonidos. «Animaciones y sonidos», en las opciones de la barra, lo quita.
- 🔧 **`vestigium play --start <id>`** empieza la lista por esa canción.
- 🔧 **Se escucha en orden, como en cualquier reproductor**, y el aleatorio se pone y se quita cuando quieras con su botón (o con `vestigium shuffle`); se recuerda para la próxima vez. Al quitarlo, la cola vuelve al orden de la lista sin cortar la canción que suena.
- 🔧 **Pasar de canción estando en pausa la pone a sonar.**
- 🔧 **Elegir un disco del mueble es casi inmediato**: al dejar el ratón encima, el reproductor ya lo va preparando, y si lo eliges suena en medio segundo (antes, unos 3 s). Si no da tiempo, pide la canción dos veces a la vez y se queda con la primera que YouTube sirve entera.
- 🔧 **Géneros y años mucho más rápidos**: se piden a MusicBrainz de diez en diez en vez de uno a uno (unas 60 canciones en medio minuto, antes una cada ~9 s), y el orden por década ya no deja casi todo en «Sin año».
- 🔧 **«Volver a cargar»**, en el menú de cada lista, la actualiza y vuelve a bajar su portada. Las portadas de los álbumes ya se descargan (YouTube no siempre tiene la más grande: se prueban todas).
- 🔧 **El reloj del salón da la hora de verdad**, con sus agujas, y las cortinas son azul noche.
- 🔧 **Animaciones más suaves**: el disco gira con 60 dibujos en vez de 24 y las nubes se mueven un píxel cada vez. En la sala gasta un ~6 % de un núcleo; «Animaciones y sonidos» lo quita.
- 🔧 En el salón, en reposo, casi no gasta nada.
- 🔧 **Los discos del mueble ya no pierden el clic**: el disco sube al pasar el ratón, pero la zona que recibe el clic se queda quieta, y los discos no se rehacen mientras llegan géneros y años.
- 🔧 **Las canciones que YouTube no da** (solo con Music Premium, con verificación de edad, borradas) se ven apagadas en el mueble y dicen por qué. Ya no se intentan una y otra vez ni ponen otra canción en su lugar.
- 🔧 **La barra de progreso no salta** al soltarla: se queda donde la dejaste hasta que la canción llega ahí.
- 🔧 **Las portadas de álbum que YouTube da en PNG se ven**: se guardan como JPEG.
- 🔧 **El volumen suena al momento** mientras arrastras el deslizador, no al soltarlo.
- 🔧 **Barra de progreso** bajo los controles, con el tiempo que lleva y el total; un clic o arrastrar avanza. Debajo del título va el artista.
- 🔧 **La cola muestra el artista y la duración** de cada canción, y tiene un **buscador** por título o artista que no distingue tildes ni mayúsculas.
- 🔧 Al arrancar borra el lanzador y el icono que dejó ytm-lite si se instaló a mano.
- 🔧 Este historial de cambios.

## Versiones publicadas

### 0.1.0 · 16 de diciembre de 2026 · primera versión estable
- ✅ **Sin internet, la música espera.** Si se corta la conexión, la música se detiene donde iba sin recorrer el resto de la lista, avisa, y sigue sola cuando vuelve. Al darle ▶ sin conexión, espera unos segundos y, si no vuelve, lo dice. Módulo nuevo, *nexus*.
- ✅ **Vestigium Officina**, la versión experimental (icono ámbar). Trae lo último de `dev` y convive con la estable, con sus propios comandos y listas.
- ✅ **Repositorio de pacman propio** en https://mephf.github.io/vestigium, firmado, con página de instalación.
- ✅ **Código abierto.** Repositorio público, ramas `main` y `dev`, y todo cambio entra por un PR revisado.
- ✅ La CI descarga la imagen de Arch de `public.ecr.aws`, porque Docker Hub rechazaba las descargas desde GitHub.

### 0.1.0-alpha.7 · 16 de diciembre de 2026
- ✅ **ytm-lite pasa a llamarse Vestigium**, «huella» en latín. Comandos `vestigium` y `vestigium-gui`. El lema va bajo el nombre en la ventana.
- ✅ Las listas y preferencias de ytm-lite pasan solas a las carpetas nuevas.
- ✅ Cada archivo del código lleva un nombre latino que dice lo que hace.
- ✅ Licencia GPL-3.0 o posterior y aviso de no afiliación a Google ni a YouTube.

### 0.1.0-alpha.6 · 16 de diciembre de 2026
- ✅ **Canciones que se saltaban (403).** YouTube a veces da una URL que solo sirve el principio de la canción. Ahora se comprueba antes de usarla y, si aun así falla, se pide otra.
- ✅ Los videos eliminados por YouTube ya no entran en la cola.
- ✅ Mensaje correcto con un enlace de lista inválido.
- ✅ Listas grandes (3310 canciones) sin gastar CPU con la cola abierta.
- ✅ Botones, volumen y casillas con el rojo de la app.

### 0.1.0-alpha.5 · 15 de diciembre de 2026
- ✅ Portada de la canción en la barra inferior.
- ✅ Cola: ver las canciones de la lista y saltar a una (`queue`, `jump`).
- ✅ Volumen recordado entre sesiones.
- ✅ Igualar volumen entre canciones, activado por defecto.
- ✅ Temporizador para detener la música (15, 30, 60 o 90 minutos).
- ✅ Tests automáticos de cada botón de la ventana.

### 0.1.0-alpha.4 · 15 de diciembre de 2026
- ✅ Menú ⋮ con «Borrar caché», «Desinstalar…» y «Borrar todos mis datos…».
- ✅ Paquete de pacman (`makepkg -si`), que avisa qué datos quedan al desinstalar.
- ✅ CI: comprueba cada cambio y publica el paquete con cada versión.

### 0.1.0-alpha.3 · 15 de diciembre de 2026
- ✅ Registro de errores (`log`).
- ✅ `doctor`: comprueba que mpv, yt-dlp y YouTube funcionan.
- ✅ Aviso al abrir la ventana si yt-dlp está desactualizado.

### 0.1.0-alpha.2 · 15 de diciembre de 2026
- ✅ Memoria de mpv más baja y estable en sesiones largas.
- ✅ La canción anterior se renueva si su URL va a caducar, para que «Anterior» siga siendo instantáneo.

### 0.1.0-alpha.1 · 15 de diciembre de 2026
- ✅ Primera versión, como ytm-lite: el motor con mpv, el puente MPRIS para KDE y GNOME, la ventana para guardar y reproducir listas, la precarga de canciones y la canción de arranque instantánea.
