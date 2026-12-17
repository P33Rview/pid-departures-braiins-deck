#!/usr/bin/env bash
set -euo pipefail
src="$(cd "$(dirname "$0")/.." && pwd)"
repo="$(cd "${1:?Usage: tools/build.sh /path/to/bmc-main}" && pwd)"
pin=283080a5961b43777a732291cec282441ea580f4
test "$(git -C "$repo" rev-parse HEAD)" = "$pin" || { echo "Wrong SDK revision; checkout $pin" >&2; exit 1; }
dest="$repo/widgets-wasm/pid-departures"
test ! -e "$dest" || { echo "Widget directory already exists: $dest" >&2; exit 1; }
test -z "$(git -C "$repo" status --porcelain -- widgets-wasm/Cargo.toml widgets-wasm/Cargo.lock)" || { echo "Workspace files have local edits." >&2; exit 1; }
mkdir "$dest"
cp "$src/Cargo.toml" "$src/manifest.json" "$dest/"
cp -R "$src/src" "$src/tests" "$src/assets" "$dest/"
python3 - "$repo/widgets-wasm/Cargo.toml" <<'PY'
import sys
from pathlib import Path
p=Path(sys.argv[1]);s=p.read_text()
needle='    "picture-of-the-day",\n'
assert needle in s
p.write_text(s.replace(needle,needle+'    "pid-departures",\n',1))
PY
cp "$src/workspace-Cargo.lock" "$repo/widgets-wasm/Cargo.lock"
cd "$repo"
cargo test --locked --manifest-path widgets-wasm/Cargo.toml -p pid-departures --lib --tests
cargo build --locked --manifest-path widgets-wasm/Cargo.toml -p pid-departures --target wasm32-unknown-unknown --release
wasm="$repo/widgets-wasm/target/wasm32-unknown-unknown/release/pid_departures.wasm"
if command -v node >/dev/null; then node "$src/tools/smoke.mjs" "$wasm"; fi
if ! command -v nix-store >/dev/null; then echo "Built WASM: $wasm. nix-store is required to package."; exit 0; fi
out="$src/PID-Departures-0.1.6.nar"
test ! -e "$out" || { echo "Package exists: $out" >&2; exit 1; }
root="$(mktemp -d)"
trap 'rm -rf "$root"' EXIT
pkg="$root/lib/bmc-widgets/home-transit/pid-departures"
mkdir -p "$pkg/bin" "$pkg/lib/wasm" "$pkg/assets"
install -m 644 "$dest/manifest.json" "$pkg/manifest.json"
install -m 644 "$dest/assets/icon.svg" "$pkg/assets/icon.svg"
install -m 644 "$wasm" "$pkg/lib/wasm/pid-departures.wasm"
cat > "$pkg/bin/pid-departures" <<'LAUNCHER'
#!/bin/sh
exec /run/current-profile/bin/bmc-wasm-thin-v0 \
    --wasm "${0%/*}/../lib/wasm/pid-departures.wasm" \
    --asset-root "${0%/*}/../lib/assets" \
    "$@"
LAUNCHER
chmod 755 "$pkg/bin/pid-departures"
nix-store --dump "$root" > "$out"
printf 'Package: %s\n' "$out"
