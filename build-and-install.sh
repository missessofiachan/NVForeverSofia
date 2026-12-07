#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(readlink -f "$0")")"

# Native Linux build for Core Ultra 7 265K / 32GB RAM / RTX 4080 Super
# Usage: ./build-and-install.sh [--quick] [--instrumented]
PROFILE="release"
INSTRUMENTED=0
for arg in "$@"; do
    case "$arg" in
        --quick) PROFILE="release-quick" ;;
        --instrumented) INSTRUMENTED=1 ;;
        *) echo "Unknown option: $arg" >&2; exit 2 ;;
    esac
done

CONTAINER="${DISTROBOX_CONTAINER:-fedora}"
DEST="${DEST:-/var/mnt/nvme-game-1/nvfor}"
JOBS="${JOBS:-$(nproc)}"
ENGINE_TARGET_DIR="engine/target"
if [[ "$INSTRUMENTED" == "1" ]]; then
    ENGINE_TARGET_DIR="engine/target-profile"
fi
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
        INSTRUMENTED="$3"
        ENGINE_TARGET_DIR="$4"

        echo "==> Building root workspace binaries ($PROFILE)..."
        cargo +nightly build --profile "$PROFILE" --locked -j "$JOBS" \
            --bin fnvtool --bin nvforever-launcher

        echo "==> Building engine binaries ($PROFILE, instrumented=$INSTRUMENTED)..."
        if [[ "$INSTRUMENTED" == "1" ]]; then
            cargo +nightly build --profile "$PROFILE" --locked -j "$JOBS" \
                --manifest-path engine/Cargo.toml --target-dir "$ENGINE_TARGET_DIR" \
                --features nvforever/profile --bin nvforever --bin nvf-viewer
        else
            cargo +nightly build --profile "$PROFILE" --locked -j "$JOBS" \
                --manifest-path engine/Cargo.toml \
                --bin nvforever --bin nvf-viewer
        fi

        sccache --show-stats
    ' _ "$PROFILE" "$JOBS" "$INSTRUMENTED" "$ENGINE_TARGET_DIR"

BINARIES=(
    "target/${PROFILE}/fnvtool"
    "target/${PROFILE}/nvforever-launcher"
    "${ENGINE_TARGET_DIR}/${PROFILE}/nvforever"
    "${ENGINE_TARGET_DIR}/${PROFILE}/nvf-viewer"
)

for bin in "${BINARIES[@]}"; do
    install -m 755 "$bin" "$DEST/$(basename "$bin")"
done

ELAPSED=$((SECONDS - START_TIME))
echo "Installed ${#BINARIES[@]} ($PROFILE) binaries to $DEST in ${ELAPSED}s"
