Repositorio de pacman de **Vestigium**. Aquí siempre está la última versión, firmada. No hace falta descargar nada a mano.

## Añadirlo (una sola vez)

1. Importa la clave con la que se firman los paquetes:

   ```sh
   curl -sL https://github.com/MephF/vestigium/releases/download/repo/vestigium.asc | sudo pacman-key --add -
   sudo pacman-key --lsign-key C154B0D83291C739E385CA6C1EEE1A7FB298EEC3
   ```

2. Añade esto al final de `/etc/pacman.conf`:

   ```ini
   [vestigium]
   Server = https://github.com/MephF/vestigium/releases/download/repo
   ```

3. Instala:

   ```sh
   sudo pacman -Syu vestigium
   ```

Las actualizaciones llegan con `sudo pacman -Syu`, como cualquier otro programa.
