#!/usr/bin/env bash
set -euo pipefail
export PATH="/usr/local/cargo/bin:${HOME}/.cargo/bin:${PATH}"

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
HORIZON="${HORIZON_SRC:-}"
COMMIT="f1bb66f353cf67f2aa4665293fc75c8d91186fc7"
STAGE="$HORIZON/mods/journeymap-lite"

if [[ -z "$HORIZON" || ! -f "$HORIZON/crates/horizon-mod-api/Cargo.toml" ]]; then
  echo "defina HORIZON_SRC com o checkout do fork no commit $COMMIT." >&2
  exit 1
fi
head="$(git -C "$HORIZON" rev-parse HEAD)"
if [[ "$head" != "$COMMIT" ]]; then
  echo "o checkout está em $head, e o mod foi feito para $COMMIT." >&2
  exit 1
fi

TOOL="${CARGO_HORIZON_MOD:-$(command -v cargo-horizon-mod || true)}"
if [[ -z "$TOOL" || ! -x "$TOOL" ]]; then
  (cd "$HORIZON" && rustup run 1.99.1 cargo install --path crates/cargo-horizon-mod --locked --force)
  TOOL="$(command -v cargo-horizon-mod)"
fi

rm -rf "$STAGE"
mkdir -p "$STAGE"
cp -a "$ROOT/mod/." "$STAGE/"
python3 -c 'import pathlib,sys; p=pathlib.Path(sys.argv[1]); t=p.read_text(); t=t.replace("journeymap-lite-core = { path = \"../crates/journeymap-lite-core\" }", "journeymap-lite-core = { path = \""+sys.argv[2]+"\" }"); t=t.replace("horizon-mod-api = { path = \".horizon/sdk/api/crates/horizon-mod-api\" }", "horizon-mod-api = { path = \"../../crates/horizon-mod-api\" }"); p.write_text(t)' "$STAGE/Cargo.toml" "$ROOT/crates/journeymap-lite-core"

cd "$STAGE"
"$TOOL" build --wasm

mkdir -p "$ROOT/dist"
cp -f "$STAGE/target/horizon-mod/journeymap_lite.hmod" "$ROOT/dist/journeymap_lite.hmod"
cp -f "$STAGE/horizon-mod.toml" "$ROOT/mod/horizon-mod.toml"
echo "hmod: $ROOT/dist/journeymap_lite.hmod"
