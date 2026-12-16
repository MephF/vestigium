# Colaborar con Vestigium

*Vestigia manent.* Gracias por querer dejar tu huella aquí.

## Ramas

- **`main`**: la versión estable. De aquí salen las versiones que instala pacman.
- **`dev`**: la experimental. Aquí entra todo lo nuevo, y pasa a `main` cuando está probado.
  Cada cambio que entra en `dev` se publica como **Vestigium Officina**, la versión
  experimental que se instala junto a la estable. Así se prueba antes de llegar a todos.

Ninguna de las dos acepta cambios directos: todo entra por un PR que revisa y aprueba el dueño
del proyecto, y solo si la CI pasa.

## Cómo proponer un cambio

1. Haz un **fork** del repositorio en GitHub y clónalo.
2. Crea una rama desde `dev`:

   ```sh
   git switch dev
   git switch -c mi-cambio
   ```

3. Haz tus cambios y comprueba que todo pasa:

   ```sh
   cargo fmt
   cargo clippy --all-targets -- -D warnings
   cargo test
   # La Officina compila el mismo código con otro nombre: comprueba que también pasa.
   cargo clippy --all-targets --features officina -- -D warnings
   cargo test --lib --features officina
   ```

4. Sube la rama a tu fork y abre un **PR hacia `dev`**. Rellena la plantilla: qué cambia, por
   qué y cómo lo probaste.

La primera vez, la CI de tu PR espera a que el dueño la autorice. Es normal: así nadie puede
ejecutar código en el repositorio sin que alguien lo mire antes.

## Estilo

- **Commits** con [Conventional Commits](https://www.conventionalcommits.org/es/): el tipo en
  inglés y la descripción en español (`fix(praecursor): …`, `feat(facies): …`). Cada commit
  compila y pasa los tests por sí solo.
- **Nombres en latín.** Cada archivo del código se llama con una palabra latina que dice lo que
  hace, y lo explica en su primera línea (la tabla está en el README). Si creas un archivo
  nuevo, búscale su palabra.
- **Ligero ante todo.** Vestigium tiene que poder sonar días enteros con muy poca RAM y CPU. Si
  tu cambio puede afectar a eso, cuenta en el PR cuánto consume antes y después.
- La interfaz y los textos, en español.
- **Diseño en un solo sitio.** Los colores, letras, espaciados y tamaños están en
  `ui/ornatus.slint` y los iconos en `ui/signa.slint` (Material Symbols Rounded): úsalos en vez
  de poner valores sueltos. Para ver la ventana con datos de prueba y sin sonido:
  `cargo run --example muestra` (con `cola`, `acerca`, `desinstalar`, `vacia` u `officina`, y
  un tamaño como `960x600`).
- **Historial de cambios.** Si tu cambio se nota al usar la app, añádelo en
  [CHANGELOG.md](CHANGELOG.md), en «En `dev`, todavía sin versión estable». Si completa un paso
  pendiente, márcalo con 🔧.

## Licencia

Al enviar un PR aceptas que tu aporte se publique bajo la misma licencia del proyecto,
[GPL-3.0 o posterior](LICENSE).
