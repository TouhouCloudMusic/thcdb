#!/usr/bin/env bash
set -euo pipefail

version=1.4.2
sha256=a1862de88b38bb825ce73b4852be4159668b83a1a0821249c749769df79b5018
archive="opencc-${version}-opencc-src.tar.xz"
prefix="${1:-/usr/local}"
workdir="$(mktemp -d)"
trap 'rm -rf "$workdir"' EXIT
cd "$workdir"

curl --fail --location --retry 3 --output "$archive" \
  "https://github.com/BYVoid/OpenCC/releases/download/ver.${version}/${archive}"
printf '%s  %s\n' "$sha256" "$archive" | sha256sum --check
mkdir source
tar --extract --xz --file "$archive" --directory source --strip-components=1

cmake -S source -B build \
  -DCMAKE_BUILD_TYPE=Release \
  -DCMAKE_INSTALL_PREFIX="$prefix" \
  -DCMAKE_INSTALL_LIBDIR=lib
cmake --build build --parallel "$(nproc)"
cmake --install build
