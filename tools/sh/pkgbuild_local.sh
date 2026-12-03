#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"

PACKAGING_DIR="$ROOT_DIR/packaging/archlinux/pkgbuilds/local"

BUILD_SCRIPT="$PACKAGING_DIR/PKGBUILD"
TEMP_BUILD_SCRIPT=""
cleanup() {
  [[ -z "$TEMP_BUILD_SCRIPT" ]] || rm -f "$TEMP_BUILD_SCRIPT"
}
trap cleanup EXIT

metadata="$({ cd "$PACKAGING_DIR" && bash -c 'source "$1"; printf "%s\n%s\n" "$pkgbase" "$pkgver"' bash "$BUILD_SCRIPT"; })"
pkgname="$(printf '%s\n' "$metadata" | sed -n '1p')"
pkgver="$(printf '%s\n' "$metadata" | sed -n '2p')"

build_dependencies="$(bash -c 'source "$1"; printf "%s\n" "${makedepends[@]}"' bash "$BUILD_SCRIPT")"
if [[ -n "$build_dependencies" ]]; then
  mapfile -t build_dependencies <<< "$build_dependencies"
  command -v pacman >/dev/null 2>&1 || {
    printf 'error: pacman is required to check build dependencies\n' >&2
    exit 1
  }
  if missing_dependencies="$(pacman -T "${build_dependencies[@]}")"; then
    :
  else
    pacman_status=$?
    if (( pacman_status == 127 )); then
      printf 'error: missing build dependencies for %s:\n%s\n' "$pkgname" "$missing_dependencies" >&2
    else
      printf 'error: pacman could not check build dependencies for %s (exit %s)\n' "$pkgname" "$pacman_status" >&2
    fi
    exit 1
  fi
fi

archive="$ROOT_DIR/build/artifacts/${pkgname}-${pkgver}.tar.gz"
mkdir -p "$ROOT_DIR/build/artifacts"

# The PKGBUILD names its local archive with ${pkgbase} (argvus) or ${pkgname}; match
# either spelling literally, so the archive is always rebuilt from the working tree.
# shellcheck disable=SC2016 # the patterns are literal PKGBUILD text, not expansions
if grep -qF -e '${pkgbase}-${pkgver}.tar.gz' -e '${pkgname}-${pkgver}.tar.gz' "$BUILD_SCRIPT"; then
  echo "Creating local source archive: $archive"
  tar -czf "$archive" \
    --exclude='./.git' \
    --exclude='./.release' \
    --exclude='./packages-repo' \
    --exclude='./target' \
    --exclude='./build' \
    --exclude='./dist' \
    --exclude='./tmp' \
    --exclude='./tools' \
    --exclude='./packaging/archlinux/pkgbuilds/*/src' \
    --exclude='./packaging/archlinux/pkgbuilds/*/pkg' \
    --exclude='./packaging/archlinux/pkgbuilds/*/*.pkg.tar*' \
    --exclude='./packaging/archlinux/pkgbuilds/*/*.tar.gz' \
    --transform "s#^\./#${pkgname}-${pkgver}/#" \
    -C "$ROOT_DIR" .
fi

if [[ -n "${MAKEPKG_FLAGS:-}" ]]; then
  # shellcheck disable=SC2206
  flags=(${MAKEPKG_FLAGS})
else
  flags=(--nodeps --noconfirm --needed --cleanbuild --clean --force)
fi

# Build and test from the checkout so Cargo sees the real source mtimes.
# Keep its artifacts outside the source tree that --cleanbuild removes.
export ARGVUS_LOCAL_CARGO_ROOT="$ROOT_DIR"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/build/cargo-target}"

cd "$PACKAGING_DIR"
export BUILDDIR="$ROOT_DIR/build/artifacts"
export SRCDEST="$ROOT_DIR/build/artifacts"
export PKGDEST="$ROOT_DIR/build/dist"
mkdir -p "$PKGDEST"
makepkg -p "$BUILD_SCRIPT" "${flags[@]}" "$@"

packages="$(find "$ROOT_DIR/build/dist" -maxdepth 1 -type f -name "${pkgname}-*.pkg.tar.zst" -print | sort)"
if [[ -n "$packages" ]]; then
  printf 'Packages created:\n%s\n' "$packages"
fi
