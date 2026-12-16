#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/../.." && pwd)"

PACKAGING_DIR="$ROOT_DIR/packaging/archlinux/pkgbuilds/local"

BUILD_SCRIPT="$PACKAGING_DIR/PKGBUILD"
TEMP_BUILD_SCRIPT=""
BUILD_MARKER=""
cleanup() {
  [[ -z "$TEMP_BUILD_SCRIPT" ]] || rm -f "$TEMP_BUILD_SCRIPT"
  [[ -z "$BUILD_MARKER" ]] || rm -f "$BUILD_MARKER"
}
trap cleanup EXIT

# Paths of the checkout that are not package sources: they stay out of the
# source archive and of the input fingerprint.
EXCLUDED_PATHS=(
  './.git'
  './.release'
  './packages-repo'
  './target'
  './build'
  './dist'
  './tmp'
  './tools'
  './packaging/archlinux/pkgbuilds/*/src'
  './packaging/archlinux/pkgbuilds/*/pkg'
  './packaging/archlinux/pkgbuilds/*/*.pkg.tar*'
  './packaging/archlinux/pkgbuilds/*/*.tar.gz'
)

# Prints a fingerprint of everything the package is built from: the content of
# every source file, this script, the makepkg configuration (build flags), the
# Rust toolchain and the Cargo/Rust environment. The same fingerprint means
# makepkg would build the same package again.
input_fingerprint() {
  local -a prune=()
  local path
  for path in "${EXCLUDED_PATHS[@]}"; do
    prune+=(-path "$path" -o)
  done
  unset 'prune[-1]'
  {
    (
      cd -- "$ROOT_DIR"
      find . \( "${prune[@]}" \) -prune -o -type f -print0 | LC_ALL=C sort -z | xargs -0 -r sha256sum
    )
    sha256sum "${BASH_SOURCE[0]}"
    cat /etc/makepkg.conf /etc/makepkg.conf.d/*.conf \
      "${XDG_CONFIG_HOME:-$HOME/.config}/pacman/makepkg.conf" "$HOME/.makepkg.conf" 2>/dev/null || true
    rustc -vV
    cargo -V
    env | LC_ALL=C sort | grep -E '^(CARGO|RUST)[A-Z0-9_]*=' || true
  } | sha256sum | cut -d ' ' -f 1
}

# Succeeds when the packages of the last build exist and were built from the
# same inputs. Their files are touched, so callers that clean up packages a
# build did not renew (the workspace `make build`) keep them.
packages_are_current() {
  local fingerprint="$1" stamp="$2" recorded package
  local -a listed=()
  [[ -f "$stamp" ]] || return 1
  { IFS= read -r recorded && mapfile -t listed; } < "$stamp" || return 1
  [[ "$recorded" == "$fingerprint" ]] && (( ${#listed[@]} > 0 )) || return 1
  for package in "${listed[@]}"; do
    [[ -f "$PKGDEST/$package" ]] || return 1
  done
  for package in "${listed[@]}"; do
    touch -- "$PKGDEST/$package"
  done
  printf '%s\n' "${listed[@]/#/$PKGDEST/}"
}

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

# Build and test from the checkout so Cargo sees the real source mtimes.
# Keep its artifacts outside the source tree that --cleanbuild removes.
export ARGVUS_LOCAL_CARGO_ROOT="$ROOT_DIR"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/build/cargo-target}"
export BUILDDIR="$ROOT_DIR/build/artifacts"
export SRCDEST="$ROOT_DIR/build/artifacts"
export PKGDEST="$ROOT_DIR/build/dist"
mkdir -p "$BUILDDIR" "$PKGDEST"

# A package built from the same inputs is not built again: like `cargo build`,
# a second `make build` without changes ends at once. FORCE=1, MAKEPKG_FLAGS or
# extra makepkg arguments always run makepkg.
stamp="$BUILDDIR/${pkgname}-${pkgver}.inputs"
fingerprint="$(input_fingerprint)"
if [[ "${ARGVUS_FORCE_BUILD:-}" != 1 && -z "${MAKEPKG_FLAGS:-}" && $# -eq 0 ]] \
  && current="$(packages_are_current "$fingerprint" "$stamp")"; then
  printf '%s %s is up to date: nothing changed since the last build.\n%s\n' "$pkgname" "$pkgver" "$current"
  printf 'Run "make build FORCE=1" to build it again.\n'
  exit 0
fi
rm -f "$stamp"

archive="$BUILDDIR/${pkgname}-${pkgver}.tar.gz"

# The PKGBUILD names its local archive with ${pkgbase} (argvus) or ${pkgname}; match
# either spelling literally, so the archive is always rebuilt from the working tree.
# shellcheck disable=SC2016 # the patterns are literal PKGBUILD text, not expansions
if grep -qF -e '${pkgbase}-${pkgver}.tar.gz' -e '${pkgname}-${pkgver}.tar.gz' "$BUILD_SCRIPT"; then
  echo "Creating local source archive: $archive"
  tar -czf "$archive" \
    "${EXCLUDED_PATHS[@]/#/--exclude=}" \
    --transform "s#^\./#${pkgname}-${pkgver}/#" \
    -C "$ROOT_DIR" .
fi

if [[ -n "${MAKEPKG_FLAGS:-}" ]]; then
  # shellcheck disable=SC2206
  flags=(${MAKEPKG_FLAGS})
else
  flags=(--nodeps --noconfirm --needed --cleanbuild --clean --force)
fi

BUILD_MARKER="$(mktemp -p "$BUILDDIR" .build-started.XXXXXX)"
cd "$PACKAGING_DIR"
makepkg -p "$BUILD_SCRIPT" "${flags[@]}" "$@"

# Record the packages this run wrote, with the inputs they were built from.
mapfile -t built < <(find "$PKGDEST" -maxdepth 1 -type f -name "${pkgname}-*.pkg.tar.zst" \
  -newer "$BUILD_MARKER" -printf '%f\n' | LC_ALL=C sort)
if (( ${#built[@]} > 0 )); then
  printf '%s\n' "$fingerprint" "${built[@]}" > "$stamp.tmp"
  mv -f -- "$stamp.tmp" "$stamp"
fi

packages="$(find "$PKGDEST" -maxdepth 1 -type f -name "${pkgname}-*.pkg.tar.zst" -print | sort)"
if [[ -n "$packages" ]]; then
  printf 'Packages created:\n%s\n' "$packages"
fi
