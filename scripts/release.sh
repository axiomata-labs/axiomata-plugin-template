#!/bin/sh
# Builds the plugin into dist/: plugin.wasm and plugin.json (plugin.base.json with the version and the SHA-256 of
# plugin.wasm) — the two assets of a release. `scripts/release.sh 0.1.0`; the workflow runs it for a tag `v0.1.0`.
#
# The plugin is the one at the top (Hauch's), or in glut/ where the top has none — or the folder named second
# (`scripts/release.sh 0.1.0 glut`). Rust if its rust/ is there (needs the target wasm32-wasip2: `rustup target add
# wasm32-wasip2`), JavaScript from its js/plugin.js otherwise (needs componentize-qjs: `cargo install
# componentize-qjs-cli --locked`). Both need jq.
set -eu
cd "$(dirname "$0")/.."
VERSION="${1:?the version, such as 0.1.0}"
if [ -n "${2:-}" ]; then
  FOLDER="$2"
elif [ -f plugin.base.json ]; then
  FOLDER=.
else
  FOLDER=glut
fi
[ -f "$FOLDER/plugin.base.json" ] || { echo "no plugin.base.json in $FOLDER" >&2; exit 1; }
DIST="$PWD/dist"
mkdir -p "$DIST"
cd "$FOLDER"
if [ -f rust/Cargo.toml ]; then
  # rustup's own cargo and rustc where rustup is there: a Rust from Homebrew first on the PATH has no wasm targets.
  CARGO=cargo
  if command -v rustup >/dev/null 2>&1 || [ -x /opt/homebrew/opt/rustup/bin/rustup ]; then
    RUSTUP="$(command -v rustup || echo /opt/homebrew/opt/rustup/bin/rustup)"
    SYSROOT="$("$RUSTUP" run stable rustc --print sysroot)"
    export RUSTC="$SYSROOT/bin/rustc"
    CARGO="$SYSROOT/bin/cargo"
  fi
  (cd rust && "$CARGO" build --release --target wasm32-wasip2)
  cp rust/target/wasm32-wasip2/release/plugin.wasm "$DIST/plugin.wasm"
else
  # The world is the app's: `plugin` in Hauch's wit/, `glut` in Glut's.
  WORLD="$(jq -r 'if .app == "hauch" then "plugin" else .app end' plugin.base.json)"
  componentize-qjs --wit wit --world "$WORLD" --js js/plugin.js --sync --minify -o "$DIST/plugin.wasm"
fi
SHA="$( (sha256sum "$DIST/plugin.wasm" 2>/dev/null || shasum -a 256 "$DIST/plugin.wasm") | cut -d' ' -f1)"
jq --arg version "$VERSION" --arg sha "$SHA" '. + {version: $version, sha256: $sha}' plugin.base.json \
  > "$DIST/plugin.json"
ls -l "$DIST"
