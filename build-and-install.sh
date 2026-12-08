#!/usr/bin/env bash
set -euo pipefail

# ==============================================================================
# NVForeverSofia — All-in-One Mindless Build, Optimize & Launch Script
# Tuned for: Bazzite Linux | Core Ultra 7 265KF (8P+12E) | RTX 4080 Super
#
# Run with NO arguments for an interactive menu, or pass flags directly:
#   ./build-and-install.sh             -> Interactive menu (press Enter = Quick)
#   ./build-and-install.sh -q          -> Quick engine build & install
#   ./build-and-install.sh --full      -> Full release build (all 4 binaries)
#   ./build-and-install.sh --pgo       -> Guided Auto-PGO (+5-15% FPS wizard)
#   ./build-and-install.sh --run       -> Launch game right after building
#   ./build-and-install.sh --setup     -> One-click install of all toolchain extras
# ==============================================================================

SCRIPT_DIR="$(dirname "$(readlink -f "${BASH_SOURCE[0]}")")"
cd "$SCRIPT_DIR"

# --- Config (overridable via environment) ---
CONTAINER="${DISTROBOX_CONTAINER:-fedora}"
DEST="${DEST:-/var/mnt/nvme-game-1/nvfor}"
LAUNCHER="${NVF_LAUNCHER:-$DEST/nvforever-amethyst.sh}"
JOBS="${JOBS:-$(nproc)}"
RUSTC_THREADS="${RUSTC_THREADS:-8}"
SCCACHE_DIR="${SCCACHE_DIR:-/var/mnt/nvme-game-1/.cache/sccache}"
SCCACHE_SIZE="${SCCACHE_CACHE_SIZE:-25G}"
PGO_DIR="${PGO_DIR:-/var/mnt/nvme-game-1/.cache/nvf-pgo}"

# --- Styling (auto-disabled when piped or NO_COLOR is set) ---
if [[ -t 1 && -z "${NO_COLOR:-}" ]]; then
    C_RESET=$'\033[0m'
    C_BOLD=$'\033[1m'
    C_DIM=$'\033[2m'
    C_CYAN=$'\033[1;36m'
    C_GREEN=$'\033[1;32m'
    C_YELLOW=$'\033[1;33m'
    C_RED=$'\033[1;31m'
    C_MAGENTA=$'\033[1;35m'
else
    C_RESET="" C_BOLD="" C_DIM="" C_CYAN="" C_GREEN="" C_YELLOW="" C_RED="" C_MAGENTA=""
fi

fmt_duration() {
    local secs=$1
    if (( secs >= 60 )); then
        printf '%dm %02ds' $((secs / 60)) $((secs % 60))
    else
        printf '%ds' "$secs"
    fi
}

step() { printf '\n%s==>%s %s%s%s\n' "$C_CYAN" "$C_RESET" "$C_BOLD" "$1" "$C_RESET"; }
ok()   { printf '%s✔%s %s\n' "$C_GREEN" "$C_RESET" "$1"; }
warn() { printf '%s!%s %s\n' "$C_YELLOW" "$C_RESET" "$1" >&2; }
die()  { printf '%s✖%s %s\n' "$C_RED" "$C_RESET" "$1" >&2; exit 2; }

notify() {
    local title="$1" body="$2" urgency="${3:-normal}"
    if command -v notify-send >/dev/null 2>&1; then
        notify-send -u "$urgency" "$title" "$body" 2>/dev/null || true
    fi
}

usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Run with no arguments for the interactive menu.

Modes & Shortcuts:
  -q, --quick              Fast incremental engine-only build (release-quick)
      --full               Full release build (all 4 binaries)
      --pgo                Guided Auto-PGO wizard (build -> play -> merge -> rebuild)
      --setup              One-click install of llvm-bolt, nextest, samply, mimalloc
      --test               Run parallel unit tests (fnv-phys, fnv-ai)

Fine-Grained Flags:
  -e, --engine-only        Build only engine binaries (nvforever, nvf-viewer)
  -r, --root-only          Build only root binaries (fnvtool, nvforever-launcher)
  -i, --instrumented       Enable nvforever/profile spans + frame pointers
  -t, --tracy              Enable nvforever/tracy profiler + frame pointers
      --pgo-gen            Manual PGO step 1 (build instrumented)
      --pgo-merge          Manual PGO step 2 (merge .profraw)
      --pgo-use            Manual PGO step 3 (build optimized)
      --bolt-relocs        Emit linker relocations for llvm-bolt
      --timings            Generate & open Cargo HTML build flamegraph
      --run                Launch game after installing
      --no-install         Compile without copying binaries to DEST
      --no-sccache         Disable sccache for this run
      --no-parallel-rustc  Disable -Z threads (fallback if nightly ICEs)
  -j, --jobs N             Parallel cargo jobs (default: $JOBS)
  -d, --dest DIR           Install destination (default: $DEST)
  -h, --help               Show this help
EOF
}

# --- Defaults ---
PROFILE="release"
ENGINE_MODE="standard"
PGO_MODE="none"
BOLT_RELOCS=0
TIMINGS=0
BUILD_ROOT=1
BUILD_ENGINE=1
DO_INSTALL=1
DO_RUN=0
USE_SCCACHE=1
ACTION="build"

# --- One-Click Toolchain Setup ---
run_setup() {
    step "One-Click Toolchain Setup"

    if [[ -d "$HOME/.cache/sccache" ]]; then
        local old_size
        old_size="$(du -sh "$HOME/.cache/sccache" 2>/dev/null | cut -f1 || echo "?")"
        warn "Removing old ~/.cache/sccache ($old_size) from root drive (now on $SCCACHE_DIR)"
        distrobox enter "$CONTAINER" -- sccache --stop-server >/dev/null 2>&1 || true
        rm -rf "$HOME/.cache/sccache"
    fi
    mkdir -p "$SCCACHE_DIR" "$PGO_DIR"

    step "Installing LLVM PGO/BOLT, perf, cargo-nextest, and samply in Distrobox ($CONTAINER)"
    distrobox enter "$CONTAINER" -- bash -euo pipefail -c '
        sudo dnf install -y llvm llvm-bolt perf clang mold sccache
        rustup component add llvm-tools --toolchain nightly
        command -v cargo-nextest >/dev/null 2>&1 || cargo install --locked cargo-nextest
        command -v samply >/dev/null 2>&1        || cargo install --locked samply
    '

    if command -v brew >/dev/null 2>&1; then
        step "Installing mimalloc via Homebrew (host)"
        brew list mimalloc >/dev/null 2>&1 || brew install mimalloc
    else
        warn "Homebrew not found; skipping mimalloc install."
    fi

    ok "Toolchain setup complete! Everything is ready."
}

# --- Fast Parallel Unit Tests ---
run_tests() {
    step "Running parallel unit tests (fnv-phys, fnv-ai)"
    distrobox enter "$CONTAINER" -- env \
        SCCACHE_DIR="$SCCACHE_DIR" \
        SCCACHE_CACHE_SIZE="$SCCACHE_SIZE" \
        bash -euo pipefail -c '
            if command -v cargo-nextest >/dev/null 2>&1; then
                cargo +nightly nextest run -p fnv-phys -p fnv-ai
            else
                cargo +nightly test -p fnv-phys -p fnv-ai
            fi
        '
    ok "All tests passed!"
}

# --- Merge PGO Profiles ---
merge_pgo() {
    step "Merging PGO profile data in $PGO_DIR"
    shopt -s nullglob
    local profraw_files=("$PGO_DIR"/*.profraw)
    shopt -u nullglob
    (( ${#profraw_files[@]} > 0 )) || die "No .profraw files found in $PGO_DIR. Play & exit the game cleanly first!"

    distrobox enter "$CONTAINER" -- bash -euo pipefail -c '
        PGO_DIR="$1"
        PROFDATA=""
        if command -v llvm-profdata >/dev/null 2>&1; then
            PROFDATA="llvm-profdata"
        else
            SYSROOT="$(rustc +nightly --print sysroot)"
            PROFDATA="$(find "$SYSROOT/lib/rustlib" -name llvm-profdata -type f 2>/dev/null | head -n 1 || true)"
        fi
        [[ -n "$PROFDATA" ]] || {
            echo "llvm-profdata not found! Run: ./build-and-install.sh --setup" >&2
            exit 1
        }
        "$PROFDATA" merge -o "$PGO_DIR/merged.profdata" "$PGO_DIR"/*.profraw
    ' _ "$PGO_DIR"

    local size
    size="$(du -h "$PGO_DIR/merged.profdata" | cut -f1)"
    ok "Merged ${#profraw_files[@]} profile file(s) -> $PGO_DIR/merged.profdata ($size)"
}

# --- Launch Game Helper ---
launch_game() {
    step "Launching NVForeverSofia"
    if [[ -x "$LAUNCHER" ]]; then
        "$LAUNCHER"
    elif [[ -x "$DEST/nvforever" ]]; then
        "$DEST/nvforever" --amethyst
    else
        die "No executable found at $LAUNCHER or $DEST/nvforever"
    fi
}

# --- Core Build + Install Function ---
run_build() {
    [[ "$JOBS" =~ ^[1-9][0-9]*$ ]] || die "Invalid job count: $JOBS"
    [[ "$RUSTC_THREADS" =~ ^[1-9][0-9]*$ ]] || die "Invalid --rustc-threads value: $RUSTC_THREADS"
    (( BUILD_ROOT == 1 || BUILD_ENGINE == 1 )) || die "Cannot combine --engine-only and --root-only"

    if [[ "$PGO_MODE" != "none" ]]; then
        if [[ "$PROFILE" == "release-quick" ]]; then
            warn "PGO requires full release profile; switching to release"
            PROFILE="release"
        fi
        USE_SCCACHE=0
    fi

    local engine_target_dir engine_feature
    case "$ENGINE_MODE" in
        standard) engine_target_dir="engine/target";         engine_feature="" ;;
        profile)  engine_target_dir="engine/target-profile"; engine_feature="nvforever/profile" ;;
        tracy)    engine_target_dir="engine/target-tracy";   engine_feature="nvforever/tracy" ;;
    esac

    if [[ "$PGO_MODE" == "gen" ]]; then
        engine_target_dir="engine/target-pgo-gen"
        mkdir -p "$PGO_DIR"
        rm -f "$PGO_DIR"/*.profraw
    elif [[ "$PGO_MODE" == "use" ]]; then
        [[ -f "$PGO_DIR/merged.profdata" ]] || die "Missing $PGO_DIR/merged.profdata — run --pgo first."
        engine_target_dir="engine/target-pgo-use"
    fi

    # Assemble RUSTFLAGS
    local extra_flags="-C target-cpu=native -C linker=clang -C link-arg=-fuse-ld=mold"
    (( RUSTC_THREADS > 1 )) && extra_flags+=" -Z threads=${RUSTC_THREADS}"
    if [[ "$ENGINE_MODE" == "profile" || "$ENGINE_MODE" == "tracy" ]]; then
        extra_flags+=" -C force-frame-pointers=yes -C symbol-mangling-version=v0"
    fi
    if [[ "$PGO_MODE" == "gen" ]]; then
        extra_flags+=" -C profile-generate=${PGO_DIR} -C llvm-args=-vp-counters-per-site=8"
    elif [[ "$PGO_MODE" == "use" ]]; then
        extra_flags+=" -C profile-use=${PGO_DIR}/merged.profdata -C llvm-args=-pgo-warn-missing-function"
    fi
    (( BOLT_RELOCS == 1 )) && extra_flags+=" -C link-arg=-Wl,--emit-relocs"

    local build_rustflags="${RUSTFLAGS:+$RUSTFLAGS }${extra_flags}"

    # Preflight
    (( USE_SCCACHE == 1 )) && mkdir -p "$SCCACHE_DIR"
    if (( DO_INSTALL == 1 )); then
        mkdir -p "$DEST" || die "Failed to create destination: $DEST"
        [[ -w "$DEST" ]] || die "Destination is not writable: $DEST"
    fi

    # Summary banner
    local target_summary="" mode_label="$ENGINE_MODE"
    (( BUILD_ROOT == 1 )) && target_summary+="root(fnvtool, launcher)"
    (( BUILD_ROOT == 1 && BUILD_ENGINE == 1 )) && target_summary+=" + "
    (( BUILD_ENGINE == 1 )) && target_summary+="engine(nvforever, viewer)"
    [[ "$PGO_MODE" != "none" ]] && mode_label+=" + pgo-${PGO_MODE}"
    (( BOLT_RELOCS == 1 )) && mode_label+=" + bolt-relocs"

    printf '\n%sNVForeverSofia Build%s\n' "$C_BOLD" "$C_RESET"
    printf '  %sProfile:%s    %s (%s)\n' "$C_DIM" "$C_RESET" "$PROFILE" "$mode_label"
    printf '  %sTargets:%s    %s\n' "$C_DIM" "$C_RESET" "$target_summary"
    printf '  %sThreads:%s    -j %s | rustc -Z threads=%s | sccache=%s\n' \
        "$C_DIM" "$C_RESET" "$JOBS" "$RUSTC_THREADS" "$( (( USE_SCCACHE )) && echo "$SCCACHE_SIZE" || echo "off" )"
    printf '  %sInstall:%s    %s\n' "$C_DIM" "$C_RESET" "$( (( DO_INSTALL )) && echo "$DEST" || echo "skipped" )"

    BUILD_STARTED=1
    START_TIME=$SECONDS

    distrobox enter "$CONTAINER" -- env \
        RUSTFLAGS="$build_rustflags" \
        SCCACHE_DIR="$SCCACHE_DIR" \
        SCCACHE_CACHE_SIZE="$SCCACHE_SIZE" \
        C_RESET="$C_RESET" C_BOLD="$C_BOLD" C_DIM="$C_DIM" C_CYAN="$C_CYAN" C_YELLOW="$C_YELLOW" \
        bash -euo pipefail -c '
            PROFILE="$1"; JOBS="$2"; BUILD_ROOT="$3"; BUILD_ENGINE="$4"
            MODE_LABEL="$5"; ENGINE_TARGET_DIR="$6"; ENGINE_FEATURE="$7"
            USE_SCCACHE="$8"; TIMINGS="$9"

            fmt_dur() {
                local s=$1
                if (( s >= 60 )); then printf "%dm %02ds" $((s / 60)) $((s % 60)); else printf "%ds" "$s"; fi
            }

            if (( USE_SCCACHE == 1 )); then
                if command -v sccache >/dev/null 2>&1; then
                    export RUSTC_WRAPPER="sccache"
                else
                    printf "%s!%s sccache not found; building without it\n" "$C_YELLOW" "$C_RESET" >&2
                fi
            fi

            if (( BUILD_ROOT == 1 )); then
                T0=$SECONDS
                printf "\n%s==>%s %sBuilding root binaries (%s)...%s\n" "$C_CYAN" "$C_RESET" "$C_BOLD" "$PROFILE" "$C_RESET"
                ROOT_ARGS=(+nightly build --profile "$PROFILE" --locked -j "$JOBS" --bin fnvtool --bin nvforever-launcher)
                (( TIMINGS == 1 )) && ROOT_ARGS+=(--timings)
                cargo "${ROOT_ARGS[@]}"
                printf "%s    Root build done in %s%s\n" "$C_DIM" "$(fmt_dur $((SECONDS - T0)))" "$C_RESET"
            fi

            if (( BUILD_ENGINE == 1 )); then
                T0=$SECONDS
                printf "\n%s==>%s %sBuilding engine binaries (%s, %s)...%s\n" "$C_CYAN" "$C_RESET" "$C_BOLD" "$PROFILE" "$MODE_LABEL" "$C_RESET"
                ENGINE_ARGS=(
                    +nightly build --profile "$PROFILE" --locked -j "$JOBS"
                    --manifest-path engine/Cargo.toml --target-dir "$ENGINE_TARGET_DIR"
                    --bin nvforever --bin nvf-viewer
                )
                [[ -n "$ENGINE_FEATURE" ]] && ENGINE_ARGS+=(--features "$ENGINE_FEATURE")
                (( TIMINGS == 1 )) && ENGINE_ARGS+=(--timings)
                cargo "${ENGINE_ARGS[@]}"
                printf "%s    Engine build done in %s%s\n" "$C_DIM" "$(fmt_dur $((SECONDS - T0)))" "$C_RESET"
            fi

            if [[ -n "${RUSTC_WRAPPER:-}" ]]; then
                printf "\n%s==>%s %ssccache summary%s\n" "$C_CYAN" "$C_RESET" "$C_BOLD" "$C_RESET"
                sccache --show-stats | grep -E "^(Compile requests|Cache hits|Cache misses|Cache size|Max cache size)" || true
            fi
        ' _ "$PROFILE" "$JOBS" "$BUILD_ROOT" "$BUILD_ENGINE" "$mode_label" "$engine_target_dir" "$engine_feature" "$USE_SCCACHE" "$TIMINGS"

    # Install binaries
    local binaries=()
    if (( BUILD_ROOT == 1 )); then
        binaries+=("target/${PROFILE}/fnvtool" "target/${PROFILE}/nvforever-launcher")
    fi
    if (( BUILD_ENGINE == 1 )); then
        binaries+=("${engine_target_dir}/${PROFILE}/nvforever" "${engine_target_dir}/${PROFILE}/nvf-viewer")
    fi

    if (( DO_INSTALL == 1 )); then
        step "Installing ${#binaries[@]} binaries to $DEST"
        for bin in "${binaries[@]}"; do
            [[ -f "$bin" ]] || die "Expected binary not found: $bin"
            local name size
            name="$(basename "$bin")"
            size="$(du -h "$bin" | cut -f1)"
            install -m 755 "$bin" "$DEST/$name"
            printf '  %s✔%s %-22s %s(%s)%s\n' "$C_GREEN" "$C_RESET" "$name" "$C_DIM" "$size" "$C_RESET"
        done
    fi

    BUILD_STARTED=0
    local elapsed=$((SECONDS - START_TIME))
    local elapsed_fmt
    elapsed_fmt="$(fmt_duration "$elapsed")"
    printf '\n'
    ok "Done! ${#binaries[@]} ($PROFILE/$mode_label) binaries ready in $elapsed_fmt"

    if (( TIMINGS == 1 )); then
        local report="${engine_target_dir}/cargo-timings/cargo-timing.html"
        if [[ -f "$report" ]]; then
            ok "Opening build flamegraph: $report"
            xdg-open "$report" >/dev/null 2>&1 &
        fi
    fi

    if (( elapsed >= 30 )); then
        notify "NVForever Build Complete" "${#binaries[@]} ($PROFILE/$mode_label) ready in $elapsed_fmt"
    fi
}

# --- Guided Auto-PGO Wizard (Zero-Thought Max FPS) ---
run_pgo_wizard() {
    printf '\n%s=== Guided Auto-PGO Wizard (+5-15%% FPS) ===%s\n' "$C_MAGENTA" "$C_RESET"
    printf '  1. Compiles PGO-instrumented engine\n'
    printf '  2. Launches NVForever so you can play 2-3 mins of heavy combat\n'
    printf '  3. Automatically merges profile data when you quit\n'
    printf '  4. Rebuilds & installs the final PGO-optimized binary\n\n'

    # Step 1: Build PGO-gen
    PROFILE="release"
    BUILD_ROOT=0
    BUILD_ENGINE=1
    ENGINE_MODE="standard"
    PGO_MODE="gen"
    BOLT_RELOCS=0
    run_build

    # Step 2: Launch game to record profile
    step "Step 2/4: Play 2-3 minutes of heavy combat / cell streaming, then EXIT cleanly"
    printf '  %s(Profile data will be saved to %s)%s\n' "$C_DIM" "$PGO_DIR" "$C_RESET"
    read -r -p "Press Enter to launch the game (or Ctrl+C to abort)... "

    LLVM_PROFILE_FILE="${PGO_DIR}/nvf-%p-%m.profraw" launch_game || true

    # Step 3: Merge
    merge_pgo

    # Step 4: Build final PGO-optimized binary
    step "Step 4/4: Building final PGO-optimized release binary"
    PGO_MODE="use"
    BOLT_RELOCS=1
    run_build

    ok "PGO-optimized NVForever is installed and ready to play!"
}

# --- Interactive Mindless Menu ---
show_menu() {
    printf '\n%sNVForeverSofia Builder%s %s(265KF | clang+mold | -Z threads=%s)%s\n' \
        "$C_BOLD" "$C_RESET" "$C_DIM" "$RUSTC_THREADS" "$C_RESET"
    printf '  %s[1]%s Quick Engine Build %s(release-quick, engine-only — fastest)%s  %s[Enter]%s\n' \
        "$C_GREEN" "$C_RESET" "$C_DIM" "$C_RESET" "$C_CYAN" "$C_RESET"
    printf '  %s[2]%s Quick Engine Build + Launch Game\n' "$C_GREEN" "$C_RESET"
    printf '  %s[3]%s Full Release Build %s(all 4 binaries, full LTO)%s\n' "$C_CYAN" "$C_RESET" "$C_DIM" "$C_RESET"
    printf '  %s[4]%s Full Release Build + Launch Game\n' "$C_CYAN" "$C_RESET"
    printf '  %s[5]%s %sMax FPS Wizard (Auto-PGO)%s %s(build -> play 2m -> auto-optimize)%s\n' \
        "$C_MAGENTA" "$C_RESET" "$C_BOLD" "$C_RESET" "$C_DIM" "$C_RESET"
    printf '  %s[6]%s Tracy Profiler Build %s(engine-only + frame pointers)%s\n' "$C_YELLOW" "$C_RESET" "$C_DIM" "$C_RESET"
    printf '  %s[7]%s Engine Build + Open Timing Flamegraph\n' "$C_YELLOW" "$C_RESET"
    printf '  %s[8]%s Run Fast Unit Tests %s(fnv-phys, fnv-ai)%s\n' "$C_DIM" "$C_RESET" "$C_DIM" "$C_RESET"
    printf '  %s[9]%s One-Click Toolchain Setup %s(install llvm-bolt, nextest, samply, mimalloc)%s\n' "$C_DIM" "$C_RESET" "$C_DIM" "$C_RESET"
    printf '  %s[q]%s Quit\n\n' "$C_DIM" "$C_RESET"

    local choice
    read -r -p "Choose [1]: " choice
    choice="${choice:-1}"

    case "$choice" in
        1) PROFILE="release-quick"; BUILD_ROOT=0; BUILD_ENGINE=1 ;;
        2) PROFILE="release-quick"; BUILD_ROOT=0; BUILD_ENGINE=1; DO_RUN=1 ;;
        3) PROFILE="release";       BUILD_ROOT=1; BUILD_ENGINE=1 ;;
        4) PROFILE="release";       BUILD_ROOT=1; BUILD_ENGINE=1; DO_RUN=1 ;;
        5) ACTION="pgo-wizard" ;;
        6) PROFILE="release";       BUILD_ROOT=0; BUILD_ENGINE=1; ENGINE_MODE="tracy" ;;
        7) PROFILE="release";       BUILD_ROOT=0; BUILD_ENGINE=1; TIMINGS=1 ;;
        8) ACTION="test" ;;
        9) ACTION="setup" ;;
        q|Q) exit 0 ;;
        *) die "Invalid choice: $choice" ;;
    esac
}

# --- Failure Trap ---
BUILD_STARTED=0
START_TIME=$SECONDS
on_exit() {
    local rc=$?
    if (( rc != 0 && BUILD_STARTED == 1 )); then
        local elapsed=$((SECONDS - START_TIME))
        printf '\n%s✖ Build failed%s after %s (exit %d)\n' \
            "$C_RED" "$C_RESET" "$(fmt_duration "$elapsed")" "$rc" >&2
        if (( elapsed >= 30 )); then
            notify "NVForever Build Failed" "Profile: $PROFILE ($(fmt_duration "$elapsed"))" "critical"
        fi
    fi
}
trap on_exit EXIT

command -v distrobox >/dev/null 2>&1 || die "distrobox not found in PATH"

# --- Entry Point: Interactive Menu if No Args, Otherwise Parse Flags ---
if (( $# == 0 )); then
    if [[ -t 0 ]]; then
        show_menu
    else
        # Non-interactive default (e.g., called from another script)
        PROFILE="release"
    fi
else
    while (( $# > 0 )); do
        case "$1" in
            -q|--quick)           PROFILE="release-quick"; BUILD_ROOT=0; shift ;;
            --full)               PROFILE="release"; BUILD_ROOT=1; BUILD_ENGINE=1; shift ;;
            --pgo)                ACTION="pgo-wizard"; shift ;;
            --setup)              ACTION="setup"; shift ;;
            --test)               ACTION="test"; shift ;;
            -e|--engine-only)     BUILD_ROOT=0; shift ;;
            -r|--root-only)       BUILD_ENGINE=0; shift ;;
            -i|--instrumented)    [[ "$ENGINE_MODE" == "tracy" ]] || ENGINE_MODE="profile"; shift ;;
            -t|--tracy)           ENGINE_MODE="tracy"; shift ;;
            --pgo-gen)            PGO_MODE="gen"; shift ;;
            --pgo-merge)          ACTION="pgo-merge"; shift ;;
            --pgo-use)            PGO_MODE="use"; shift ;;
            --bolt-relocs)        BOLT_RELOCS=1; shift ;;
            --timings)            TIMINGS=1; shift ;;
            --run)                DO_RUN=1; shift ;;
            --no-install)         DO_INSTALL=0; shift ;;
            --no-sccache)         USE_SCCACHE=0; shift ;;
            --no-parallel-rustc)  RUSTC_THREADS=1; shift ;;
            -j|--jobs)            (( $# >= 2 )) || die "Missing value for $1"; JOBS="$2"; shift 2 ;;
            -d|--dest)            (( $# >= 2 )) || die "Missing value for $1"; DEST="$2"; shift 2 ;;
            -h|--help)            usage; exit 0 ;;
            *)                    die "Unknown option: $1 (run with --help)" ;;
        esac
    done
fi

case "$ACTION" in
    setup)      run_setup ;;
    test)       run_tests ;;
    pgo-merge)  merge_pgo ;;
    pgo-wizard) run_pgo_wizard ;;
    build)
        run_build
        (( DO_RUN == 1 )) && launch_game
        ;;
esac
