#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(readlink -f "$0")")"

TARGET="x86_64-pc-windows-msvc"
OUT_DIR="dist/windows"
ZIP_FILE="NVForeverSofia-windows-x86_64.zip"

distrobox enter fedora -- env RUSTC_WRAPPER=sccache cargo +nightly xwin build --release --target "$TARGET" -j 20
distrobox enter fedora -- env RUSTC_WRAPPER=sccache cargo +nightly xwin build --release --target "$TARGET" -j 20 --manifest-path engine/Cargo.toml

rm -rf "$OUT_DIR" "$ZIP_FILE"
mkdir -p "$OUT_DIR"
cp "target/$TARGET/release/fnvtool.exe" "$OUT_DIR/"
cp "target/$TARGET/release/nvforever-launcher.exe" "$OUT_DIR/"
cp "engine/target/$TARGET/release/nvforever.exe" "$OUT_DIR/"
cp "engine/target/$TARGET/release/nvf-viewer.exe" "$OUT_DIR/"

(cd "$OUT_DIR" && zip -9 -r "../../$ZIP_FILE" .)
echo "Created $ZIP_FILE"
