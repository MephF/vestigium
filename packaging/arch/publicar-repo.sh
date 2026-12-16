#!/usr/bin/env bash
# Arma los repositorios de pacman de Vestigium en una carpeta que se publica en GitHub Pages
# (https://mephf.github.io/vestigium):
#
#   estable/    [vestigium]           la última versión publicada (release v*)
#   officina/   [vestigium-officina]  lo último de la rama dev
#   index.html  cómo instalarlos, y vestigium.asc, la clave pública
#
#   packaging/arch/publicar-repo.sh <carpeta> [vestigium-officina-<versión>.pkg.tar.zst]
#
# GitHub Pages se reemplaza entero en cada publicación, así que siempre se arman los dos: la
# estable sale de la última release v* que tenga paquete; la Officina, del paquete que se le
# pase o, si no se pasa ninguno, de la que ya está publicada. Así da igual el orden en que
# lleguen las publicaciones: la última siempre lleva lo más nuevo de cada una.
#
# Firma paquetes y bases de datos con la clave de Vestigium, que tiene que estar en el llavero
# de gpg. Necesita `gh` con acceso al repositorio (GH_REPO=MephF/vestigium).
set -euo pipefail

FIRMA=C154B0D83291C739E385CA6C1EEE1A7FB298EEC3
PAGES=${PAGES:-https://mephf.github.io/vestigium}
here=$(cd "$(dirname "$0")" && pwd)

site=$(realpath -m "${1:?uso: $0 <carpeta> [paquete de la Officina]}")
nueva=${2:+$(realpath "$2")}
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$site" "$work/estable" "$work/officina"

# La estable: el paquete de la release v* publicada más recientemente.
tag=$(gh api "repos/{owner}/{repo}/releases?per_page=100" --jq '
  [.[] | select(.tag_name | startswith("v"))
       | select(any(.assets[]; .name | test("^vestigium-[0-9].*\\.pkg\\.tar\\.zst$")))]
  | sort_by(.published_at) | last | .tag_name')
gh release download "$tag" --pattern 'vestigium-[0-9]*.pkg.tar.zst' --dir "$work/estable"

# La Officina: la nueva o, si no hay, la publicada (comprobando su firma antes de volver a firmarla).
if [[ -n $nueva ]]; then
  cp "$nueva" "$work/officina/"
elif curl -sfL "$PAGES/officina/vestigium-officina.db" -o "$work/officina.db"; then
  name=$(tar -xOf "$work/officina.db" --wildcards '*/desc' | awk '/^%FILENAME%$/ { getline; print; exit }')
  curl -sfL "$PAGES/officina/$name" -o "$work/officina/$name"
  curl -sfL "$PAGES/officina/$name.sig" -o "$work/$name.sig"
  gpg --batch --verify "$work/$name.sig" "$work/officina/$name"
else
  echo "Aún no hay ninguna Officina publicada: solo se arma la estable." >&2
fi

# Firma el paquete de una carpeta y crea la base de datos del repositorio.
armar() {
  local dir=$1 repo=$2
  cd "$work/$dir"
  local pkg
  pkg=$(ls ./*.pkg.tar.zst 2> /dev/null | head -1) || true
  [[ -n $pkg ]] || return 0
  pkg=$(basename "$pkg")
  gpg --batch --yes --local-user "$FIRMA" --detach-sign --no-armor "$pkg"
  repo-add --quiet --sign --key "$FIRMA" "$repo.db.tar.gz" "$pkg"
  # repo-add deja $repo.db y $repo.files como enlaces simbólicos: se copian como archivos.
  mkdir -p "$site/$dir"
  cp -L "$pkg" "$pkg.sig" "$repo".{db,files}{,.tar.gz}{,.sig} "$site/$dir/"
  echo "[$repo]: $pkg"
}
armar estable vestigium
armar officina vestigium-officina

cp "$here/vestigium.asc" "$here/repos.html" "$site/"
mv "$site/repos.html" "$site/index.html"
