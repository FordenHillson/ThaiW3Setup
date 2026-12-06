#!/usr/bin/env bash
set -euo pipefail

OFFLINE="${1:-}"

if [[ "$OFFLINE" != "offline" ]]; then
  npm --prefix ui ci --no-audit --no-fund
fi
npm --prefix ui run build

VERSION="$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -n1)"
VERSION="${VERSION:-1.0.0-alpha.1}"
ARCH="$(uname -m)"

cargo test --workspace

if [[ "$ARCH" == "arm64" ]] && rustup target list --installed | grep -q aarch64-apple-darwin; then
  TAURI_TARGET="aarch64-apple-darwin"
  npx --yes @tauri-apps/cli@2 build --bundles app --target "$TAURI_TARGET"
  APP_SRC="target/${TAURI_TARGET}/release/bundle/macos/ThaiW3Setup.app"
else
  npx --yes @tauri-apps/cli@2 build --bundles app
  APP_SRC="target/release/bundle/macos/ThaiW3Setup.app"
fi

rm -rf dist/ThaiW3Setup.app dist/staging_macos
mkdir -p dist/staging_macos
cp -R "$APP_SRC" dist/ThaiW3Setup.app
cp -R "$APP_SRC" dist/staging_macos/ThaiW3Setup.app
if [[ -f packaging/first-run-macos.txt ]]; then
  cp packaging/first-run-macos.txt dist/staging_macos/
fi
if [[ -f LICENSE ]]; then
  cp LICENSE dist/staging_macos/LICENSE.txt
fi

ZIP_NAME="ThaiW3Setup-macos-${ARCH}-${VERSION}.zip"
rm -f "dist/${ZIP_NAME}" "dist/${ZIP_NAME}.sha256"
(cd dist/staging_macos && ditto -c -k --sequesterRsrc --keepParent . "../${ZIP_NAME}")
(cd dist && shasum -a 256 "${ZIP_NAME}" > "${ZIP_NAME}.sha256")
rm -rf dist/staging_macos

echo "Built dist/${ZIP_NAME}"
