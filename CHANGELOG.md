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

### Fase 2: disposición tipo Spotify
- ⬜ 2.1 Guardar artista y duración de cada canción
- ⬜ 2.2 Avanzar a un momento de la canción (`vestigium seek`)
- ⬜ 2.3 Barra inferior a todo el ancho, con progreso y tiempos
- ⬜ 2.4 Barra lateral con tus listas
- ⬜ 2.5 Vista de lista: cabecera grande y tabla sin carátulas
- ⬜ 2.6 Buscar dentro de la lista

### Fase 3: «Ahora suena»
- ⬜ 3.1 Portada en alta resolución
- ⬜ 3.2 Colores dominantes de la portada
- ⬜ 3.3 Fondo difuminado con esos colores
- ⬜ 3.4 La pantalla «Ahora suena», con una transición corta al cambiar de canción
- ⬜ 3.5 Entrar con un clic en la portada y salir con Esc

### Fase 7: KDE
- ⬜ 7.1 Widget multimedia con barra de progreso y portada nítida
- ⬜ 7.2 Icono en la bandeja del sistema con menú

### Fase 4: letras sincronizadas (karaoke)
- ⬜ 4.1 Letras de LRCLIB, con caché (`vestigium lyrics`)
- ⬜ 4.2 Letra estática en «Ahora suena»
- ⬜ 4.3 Letra sincronizada: la línea actual resaltada y desplazamiento suave
- ⬜ 4.4 Un clic en una línea salta a ese momento
- ⬜ 4.5 Palabra por palabra cuando la letra trae esos tiempos
- ⬜ 4.6 Mensaje claro sin letra, y ajuste manual del desfase

### Fase 5: traducción al español
- ⬜ 5.1 Detectar el idioma de la letra
- ⬜ 5.2 Traducir línea por línea conservando los tiempos
- ⬜ 5.3 Ver la original, la traducción o ambas

### Fase 6: IA, significado y datos curiosos
- ⬜ 6.1 Proveedor y clave de cada usuario, guardada en el llavero de KDE
- ⬜ 6.2 Panel «Sobre esta canción», con sus fuentes
- ⬜ 6.3 El texto aparece a medida que llega, con caché por canción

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
