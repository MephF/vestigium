#!/usr/bin/env bash
# Publica un paquete en un repositorio de pacman de Vestigium, alojado en una release de GitHub:
#
#   packaging/arch/publicar-repo.sh vestigium-<versión>-x86_64.pkg.tar.zst
#       → [vestigium] (la estable), en la release `repo`
#   packaging/arch/publicar-repo.sh vestigium-officina-<versión>-x86_64.pkg.tar.zst
#       → [vestigium-officina] (la experimental), en la release `repo-officina`
#
# Firma el paquete y la base de datos con la clave de Vestigium (tiene que estar en el llavero
# de gpg) y los sube con `gh`. La base se crea de cero cada vez: solo lleva la última versión,
# y se borran de la release los paquetes anteriores. Quien añade el repositorio a pacman.conf
# recibe la nueva con `pacman -Syu`.
set -euo pipefail

FIRMA=C154B0D83291C739E385CA6C1EEE1A7FB298EEC3
here=$(cd "$(dirname "$0")" && pwd)

pkg=$(realpath "${1:?uso: $0 vestigium[-officina]-<versión>-x86_64.pkg.tar.zst}")
name=$(basename "$pkg")
# El repositorio se llama como el paquete.
case $name in
  vestigium-officina-*) REPO=vestigium-officina RELEASE=repo-officina notes=repo-officina-notas.md
    release_opts=(--prerelease) ;;
  vestigium-*) REPO=vestigium RELEASE=repo notes=repo-notas.md release_opts=(--latest=false) ;;
  *) echo "$name no es un paquete de Vestigium" >&2; exit 1 ;;
esac
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"

cp "$pkg" .
gpg --batch --yes --local-user "$FIRMA" --detach-sign --no-armor "$name"
repo-add --quiet --sign --key "$FIRMA" "$REPO.db.tar.gz" "$name"
# repo-add deja $REPO.db y $REPO.files como enlaces; en GitHub tienen que ser archivos.
for f in "$REPO.db" "$REPO.db.sig" "$REPO.files" "$REPO.files.sig"; do
  cp --remove-destination "$(readlink -f "$f")" "$f"
done
cp "$here/vestigium.asc" .

if ! gh release view "$RELEASE" > /dev/null 2>&1; then
  gh release create "$RELEASE" --title "Repositorio de pacman: $REPO" "${release_opts[@]}" \
    --notes-file "$here/$notes"
fi
# Primero el paquete y luego la base: así la base nunca apunta a un paquete que aún no está.
gh release upload "$RELEASE" --clobber "$name" "$name.sig" vestigium.asc
gh release upload "$RELEASE" --clobber "$REPO".{db,files}{,.tar.gz}{,.sig}
# Los paquetes anteriores sobran (si no hay ninguno, grep no encuentra nada: no es un error).
gh release view "$RELEASE" --json assets --jq '.assets[].name' |
  { grep -E '\.pkg\.tar\.zst(\.sig)?$' | grep -vxF -e "$name" -e "$name.sig" || true; } |
  while read -r old; do gh release delete-asset "$RELEASE" "$old" --yes; done
echo "Publicado en [$REPO]: $name"
