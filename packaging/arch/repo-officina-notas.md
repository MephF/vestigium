Repositorio de pacman de **Vestigium Officina**, la versión experimental: lo último de la rama `dev`, recién salido del taller. Se actualiza con cada cambio, así que puede fallar. Para el día a día está [Vestigium](https://github.com/MephF/vestigium/releases/tag/repo), la estable.

Las dos se instalan a la vez sin pisarse: cada una tiene su nombre, sus comandos y sus listas. La primera vez, la Officina copia las listas de la estable.

## Añadirlo (una sola vez)

1. Importa la clave con la que se firman los paquetes (si ya la importaste para la estable, sáltate este paso):

   ```sh
   curl -sL https://github.com/MephF/vestigium/releases/download/repo/vestigium.asc | sudo pacman-key --add -
   sudo pacman-key --lsign-key C154B0D83291C739E385CA6C1EEE1A7FB298EEC3
   ```

2. Añade esto al final de `/etc/pacman.conf`:

   ```ini
   [vestigium-officina]
   Server = https://github.com/MephF/vestigium/releases/download/repo-officina
   ```

3. Instala y abre **Vestigium Officina** desde el menú:

   ```sh
   sudo pacman -Syu vestigium-officina
   ```
