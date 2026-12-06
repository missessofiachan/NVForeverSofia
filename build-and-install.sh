#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(readlink -f "$0")")"

# Native Linux build for Core Ultra 7 265K (20 cores) / 32GB RAM / RTX 4080 Super
export RUSTFLAGS="${RUSTFLAGS:-} -C target-cpu=native -C linker=clang -C link-arg=-fuse-ld=mold"
DEST="/var/mnt/nvme-game-1/nvfor"

distrobox enter fedora -- env RUSTFLAGS="$RUSTFLAGS" RUSTC_WRAPPER=sccache cargo +nightly build --release -j 20
distrobox enter fedora -- env RUSTFLAGS="$RUSTFLAGS" RUSTC_WRAPPER=sccache cargo +nightly build --release -j 20 --manifest-path engine/Cargo.toml

cp --remove-destination target/release/fnvtool "$DEST/fnvtool"
cp --remove-destination target/release/nvforever-launcher "$DEST/nvforever-launcher"
cp --remove-destination engine/target/release/nvforever "$DEST/nvforever"
cp --remove-destination engine/target/release/nvf-viewer "$DEST/nvf-viewer"

echo "Installed release binaries to $DEST"
