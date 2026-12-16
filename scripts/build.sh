#!/usr/bin/env bash
# Build the AppLoad package.
#   ./scripts/build.sh rm2   -> dist/paperhass/ for reMarkable 1/2 (armv7)
#   ./scripts/build.sh rmpp  -> dist/paperhass/ for Paper Pro / Move (aarch64)
#   ./scripts/build.sh pc    -> dist/paperhass/ for the AppLoad PC emulator
# Needs: cargo (+ cargo-zigbuild for cross builds), rcc (Qt), zip.
set -euo pipefail
cd "$(dirname "$0")/.."

target="${1:-rm2}"
case "$target" in
  rm2)  triple=armv7-unknown-linux-musleabihf ;;
  rmpp) triple=aarch64-unknown-linux-musl ;;
  pc)   triple="" ;;
  *) echo "unknown target: $target (rm2|rmpp|pc)"; exit 2 ;;
esac

RCC="${RCC:-$(command -v rcc || command -v rcc-qt6 || command -v /usr/lib/qt6/libexec/rcc || command -v /usr/lib/qt5/bin/rcc || true)}"
if [ -z "$RCC" ]; then echo "rcc not found; install qt6-base-dev-tools or set RCC=..."; exit 1; fi

out=dist/paperhass
rm -rf dist && mkdir -p "$out/backend"

# resource list: every QML/JS file and the icon font
( cd app && { echo '<RCC>'; echo '    <qresource>'; find ui fonts -type f \( -name '*.qml' -o -name '*.js' -o -name '*.ttf' \) | sort | sed 's#^#        <file>#; s#$#</file>#'; echo '    </qresource>'; echo '</RCC>'; } > application.qrc )
( cd app && "$RCC" --binary -o "../$out/resources.rcc" application.qrc )
cp app/manifest.json app/icon.png "$out/"

pushd backend >/dev/null
if [ -z "$triple" ]; then
  cargo build --release
  cp target/release/paperhass-backend "../$out/backend/entry"
else
  cargo zigbuild --release --target "$triple"
  cp "target/$triple/release/paperhass-backend" "../$out/backend/entry"
fi
popd >/dev/null

version=$(grep -m1 '^version' backend/Cargo.toml | cut -d'"' -f2)
( cd dist && zip -qr "paperhass-$version-$target.zip" paperhass )
echo "built dist/paperhass-$version-$target.zip"
