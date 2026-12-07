#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(readlink -f "$0")")"

# Native Linux build for Core Ultra 7 265K / 32GB RAM / RTX 4080 Super
# Usage: ./build.sh [--quick]
PROFILE="release"
if [[ "${1:-}" == "--quick" ]]; then
    PROFILE="release-quick"
fi

CONTAINER="${DISTROBOX_CONTAINER:-fedora}"
DEST="${DEST:-/var/mnt/nvme-game-1/nvfor}"
JOBS="${JOBS:-$(nproc)}"
EXTRA_FLAGS="-C target-cpu=native -C linker=clang -C link-arg=-fuse-ld=mold"
BUILD_RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }${EXTRA_FLAGS}"

# Fail fast if destination mount isn't available
mkdir -p "$DEST"

START_TIME=$SECONDS

# Run both builds inside a single distrobox session to avoid double startup overhead
distrobox enter "$CONTAINER" -- env \
    RUSTFLAGS="$BUILD_RUSTFLAGS" \
    RUSTC_WRAPPER="sccache" \
    bash -euo pipefail -c '
        PROFILE="$1"
        JOBS="$2"

        echo "==> Building root workspace binaries ($PROFILE)..."
        cargo +nightly build --profile "$PROFILE" --locked -j "$JOBS" \
            --bin fnvtool --bin nvforever-launcher

        echo "==> Building engine binaries ($PROFILE)..."
        cargo +nightly build --profile "$PROFILE" --locked -j "$JOBS" \
            --manifest-path engine/Cargo.toml \
            --bin nvforever --bin nvf-viewer

        sccache --show-stats
    ' _ "$PROFILE" "$JOBS"

BINARIES=(
    "target/${PROFILE}/fnvtool"
    "target/${PROFILE}/nvforever-launcher"
    "engine/target/${PROFILE}/nvforever"
    "engine/target/${PROFILE}/nvf-viewer"
)

for bin in "${BINARIES[@]}"; do
    install -m 755 "$bin" "$DEST/$(basename "$bin")"
done

ELAPSED=$((SECONDS - START_TIME))
echo "Installed ${#BINARIES[@]} ($PROFILE) binaries to $DEST in ${ELAPSED}s"
