#!/usr/bin/env bash
# shellcheck disable=SC2015 # `check && ok … || bad …` is safe here: ok only echoes.
# Checks a built .xdc for what a messenger needs and what this fork's packaging fixes promise.
#
# Usage: packaging/webxdc/check-xdc.sh <app.xdc> <app name, e.g. gridcraft>
#
# Runs after packaging/webxdc/package.sh in CI, so a rebase that changes upstream's web build
# (trunk's loader, file names) fails here instead of in someone's chat.
set -euo pipefail
XDC="${1:?usage: check-xdc.sh <app.xdc> <app>}"
APP="${2:?usage: check-xdc.sh <app.xdc> <app>}"
[ -f "$XDC" ] || { echo "error: $XDC not found" >&2; exit 1; }
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
unzip -q "$XDC" -d "$TMP"
fail=0
bad() { echo "FAIL: $*" >&2; fail=1; }
ok() { echo "ok: $*"; }

for f in index.html manifest.toml icon.png; do
  [ -f "$TMP/$f" ] && ok "$f at the root" || bad "$f missing at the root"
done
# The messenger serves its own webxdc.js; a shipped copy would shadow it.
[ ! -e "$TMP/webxdc.js" ] && ok "no bundled webxdc.js" || bad "the package ships webxdc.js"
# No offline-install leftovers from the web build.
[ ! -e "$TMP/sw.js" ] && [ ! -e "$TMP/manifest.webmanifest" ] && ok "no service worker or web manifest" \
  || bad "service worker or web manifest shipped"

if [ -f "$TMP/manifest.toml" ]; then
  grep -qE '^name = ".+"' "$TMP/manifest.toml" && ok "manifest names the app" || bad "manifest.toml has no name"
  grep -qxF "source_code_url = \"https://github.com/experintellia/$APP\"" "$TMP/manifest.toml" \
    && ok "manifest points at the fork" || bad "manifest.toml source_code_url isn't https://github.com/experintellia/$APP"
fi

if [ -f "$TMP/index.html" ]; then
  grep -q '<script src="webxdc.js"></script>' "$TMP/index.html" && ok "page loads the messenger's webxdc.js" \
    || bad "index.html doesn't load webxdc.js"
  grep -q 'touch-action: manipulation' "$TMP/index.html" && ok "no double-tap zoom (touch-action: manipulation)" \
    || bad "index.html lost touch-action: manipulation (a second tap zooms instead of typing)"
  grep -q 'interactive-widget=resizes-content' "$TMP/index.html" && ok "the on-screen keyboard resizes the page" \
    || bad "viewport lost interactive-widget=resizes-content"
  # A webxdc app has no network: nothing may load from the internet.
  if grep -Eq '<(script|link|img|iframe)[^>]* (src|href)="(https?:)?//' "$TMP/index.html"; then
    bad "index.html loads something from the network"
  else
    ok "nothing loaded from the network"
  fi
  grep -q '_bg\.wasm\.gz' "$TMP/index.html" && ok "page loads the gzipped wasm" || bad "index.html doesn't load the gzipped wasm"
fi

# The wasm travels gzipped and stored: Delta Chat inflates zip entries slowly.
gz=$(unzip -Z1 "$XDC" | grep -E '_bg\.wasm\.gz$' || true)
[ -n "$gz" ] && ok "wasm shipped as $gz" || bad "no *_bg.wasm.gz in the package"
# Whole output, not grep -q: with pipefail, an unzip cut off by an early match counts as a failure.
unzip -Z1 "$XDC" | grep -E '_bg\.wasm$' >/dev/null && bad "an uncompressed *_bg.wasm is shipped too" || true
if [ -n "$gz" ]; then
  unzip -v "$XDC" "$gz" | grep ' Stored ' >/dev/null && ok "$gz is stored, not deflated again" || bad "$gz is deflated inside the zip"
  gzip -t "$TMP/$gz" && ok "$gz is valid gzip" || bad "$gz isn't valid gzip"
fi

# Licences go with every copy.
for f in LICENSE-MIT LICENSE-APACHE NOTICE ATTRIBUTION.md; do
  [ -s "$TMP/$f" ] && ok "$f included" || bad "$f missing"
done
# A licence for every font family in the repository's assets, which are compiled into the wasm.
for f in "$(dirname "${BASH_SOURCE[0]}")"/../../assets/fonts/OFL-*.txt; do
  f=$(basename "$f")
  [ -s "$TMP/$f" ] && ok "font licence $f included" || bad "font licence $f missing"
done

# This is a modified version: upstream's brand licence allows no ArtCraft logo in it, and its website and Discord
# are not this fork's. Searched in every file, the wasm decompressed. The logo is found by its drawing (the mark's
# outline, in every SVG of it), by its file names, and by the start of each PNG's image data.
if [ -n "$gz" ]; then gzip -dc "$TMP/$gz" > "$TMP/unpacked.wasm" || bad "$gz doesn't unpack"; fi
absent() { # what, grep arguments…
  local what="$1" hits; shift
  hits=$(cd "$TMP" && LC_ALL=C grep -rla "$@" . || true)
  [ -z "$hits" ] && ok "no $what" || bad "$what in: $(echo "$hits" | tr '\n' ' ')"
}
absent "getartcraft.com" -iF 'getartcraft.com'
absent "Discord link" -iE 'discord\.gg|discord(app)?\.com/invite'
absent "ArtCraft logo (SVG)" -F 'M104.28,49.49L81.55,0h-31.23'
absent "ArtCraft logo (file name)" -iE 'artcraft-(logo|mark)'
absent "ArtCraft logo (PNG)" -P '\x49\x44\x41\x54\x78\x9c\xec\xdd(\x0d\x72\x13\x57\xda\x36|\xed\x75\x5b\xd7\xb5\x36|\x3d\x78\x5b\xd7\x95\x37|\x5d\x76\x54\xd7\xb9\x36)'

echo "size: $(du -h "$XDC" | cut -f1)"
[ "$fail" -eq 0 ] || { echo "error: $XDC failed the package check" >&2; exit 1; }
echo "$XDC passed the package check"
