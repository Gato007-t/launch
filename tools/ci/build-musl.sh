#!/bin/sh
# Called inside rust:alpine3.22 by game-build.yml, without release credentials.
set -eu

apk add --no-cache build-base pkgconf linux-headers alsa-lib-dev eudev-dev python3 git bash
git config --global --add safe.directory /work
# Match the shared release/SDK pin, not the image's bundled Rust or the moving stable channel.
bash tools/ci/rustup_install.sh --profile minimal --component llvm-tools
export RUSTUP_TOOLCHAIN="$(cat tools/ci/rust-version)"

# Static musl cannot dlopen the graphics/window libraries. Keep audio and controllers,
# and link against Alpine's native libraries rather than Ubuntu's glibc libraries.
export RUSTFLAGS='-C target-feature=-crt-static'
target=x86_64-unknown-linux-musl
bin="target/$target/release"
cargo build --release --locked --target "$target" \
  -p majestic-official --bin majestic-official -p majestic-client-lib --bin majestic-ctl \
  -p majestic-prepare --bin majestic-prepare -p majestic-server --bin majestic-server
# The official game (majestic-client's with Majestic's own parts, docs/layers.md) is what players
# get, under the game's name.
cp -f "$bin/majestic-official" "$bin/majestic-client"
cp wasm-std/majestic-wasm-std.wasm "$bin/majestic-wasm-std.wasm"

set -- "$bin/majestic-client" "$bin/majestic-ctl" "$bin/majestic-prepare" "$bin/majestic-server"
python3 tools/check_imports.py --musl "$@"
python3 tools/check_cpu_baseline.py "$@"

# Even --help must never touch real player data.
export MAJESTIC_HOME="$(mktemp -d)"
export MAJESTIC_LAUNCHER_HOME="$(mktemp -d)"
export XDG_DATA_HOME="$(mktemp -d)"
export XDG_CONFIG_HOME="$(mktemp -d)"
export MAJESTIC_LAUNCHER_NO_SELF_UPDATE=1 MAJESTIC_NO_AUDIO=1
"$bin/majestic-client" --help > "$MAJESTIC_HOME/client-help"
grep -q -- '--resources' "$MAJESTIC_HOME/client-help"
"$bin/majestic-ctl" --help > /dev/null
"$bin/majestic-prepare" --help > "$MAJESTIC_HOME/prepare-help"
grep -q -- '--minecraft-dir' "$MAJESTIC_HOME/prepare-help"
for binary in majestic-prepare majestic-server; do
  test "$("$bin/$binary" --version)" = "$binary $MAJESTIC_VERSION"
done

cargo run --locked --target "$target" -p xtask -- package \
  "$bin/majestic-client" dist/majestic-linux-musl-x86_64
tar -C dist -czf dist/majestic-linux-musl-x86_64.tar.gz majestic-linux-musl-x86_64
