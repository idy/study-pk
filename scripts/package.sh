#!/bin/sh
# scripts/package.sh [TARGET...]: builds Study PK and writes one .gzl per
# target to dist/. With no target it builds the Gizlet OS package.
#
# Gizlet OS (aarch64-unknown-linux-gnu) needs zig, the Rust target and
# Gizlet runtime 1's libraylib.so: set GIZLET_RAYLIB_LIB to the folder holding
# it. gizlet/os builds it with `bazel build --config=r36s //runtime:raylib`.
# Desktop targets build on their own host: x86_64-pc-windows-msvc on Windows,
# aarch64-apple-darwin and x86_64-apple-darwin on macOS.
# Needs Python 3.11+; set PYTHON to override `python3`.
set -eu
root=$(cd "$(dirname "$0")/.." && pwd)
cd "$root"
PYTHON=${PYTHON:-python3}
app=study-pk
[ $# -gt 0 ] || set -- aarch64-unknown-linux-gnu
version=$("$PYTHON" -c 'import tomllib; print(tomllib.load(open("gizlet.toml", "rb"))["version"])')
host=$(uname -s)

die() {
    echo "$*" >&2
    exit 1
}

for target in "$@"; do
    exe=$app
    case "$target" in
        aarch64-unknown-linux-gnu)
            : "${GIZLET_RAYLIB_LIB:?set GIZLET_RAYLIB_LIB to the folder holding runtime 1 libraylib.so}"
            [ -f "$GIZLET_RAYLIB_LIB/libraylib.so" ] || die "no libraylib.so in $GIZLET_RAYLIB_LIB"
            zig_lib=$(zig env | sed -n -e 's/.*\.lib_dir = "\(.*\)".*/\1/p' -e 's/.*"lib_dir": *"\([^"]*\)".*/\1/p')
            inc=$zig_lib/libc/include
            [ -d "$inc/generic-glibc" ] || die "zig's glibc headers are missing under $inc"
            CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="$root/scripts/zig-cc" \
            CC_aarch64_unknown_linux_gnu="$root/scripts/zig-cc" \
            BINDGEN_EXTRA_CLANG_ARGS_aarch64_unknown_linux_gnu="-isystem $inc/aarch64-linux-gnu -isystem $inc/generic-glibc -isystem $inc/any-linux-any" \
            GIZLET_APP_VERSION="$version" \
                cargo build --release --locked --target "$target" --features gizlet-os
            ;;
        x86_64-pc-windows-msvc)
            case "$host" in MINGW* | MSYS* | CYGWIN*) ;; *) die "$target builds only on Windows" ;; esac
            exe=$app.exe
            GIZLET_APP_VERSION="$version" cargo build --release --locked --target "$target"
            ;;
        aarch64-apple-darwin | x86_64-apple-darwin)
            [ "$host" = Darwin ] || die "$target builds only on macOS"
            GIZLET_APP_VERSION="$version" cargo build --release --locked --target "$target"
            ;;
        *) die "unknown target $target" ;;
    esac

    out=dist/$app-$target
    rm -rf "$out"
    mkdir -p "$out/bin" "$out/licenses"
    cp "target/$target/release/$exe" "$out/bin/$exe"
    cp -R assets "$out/assets"
    rm -rf "$out/assets/licenses" "$out/assets/icon.png"
    cp LICENSE "$out/licenses/study-pk-MIT.txt"
    cp assets/licenses/* "$out/licenses/"
    "$PYTHON" scripts/pack.py "$out" "$target"
done
