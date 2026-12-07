# Performance work progress and continuation handoff

Updated 2026-12-07. Keep this file current after every major implementation, verification,
or measurement change so work can resume without relying on chat history.

## Overall goal and measurement rule

The user wants a staged performance effort for NVForeverSofia, followed by a clear report of
what changed and what improved. Do not claim an FPS gain from an optimization alone. No
representative in-game before/after FPS benchmark has been recorded for the current work.
[observed: current session]

The user's machine is reported to have a 20-core CPU, RTX 4080 Super, and observed game CPU
use around 2.2 cores at most. This is a useful profiling hypothesis, not a verified
measurement; first determine whether the run is CPU-bound, GPU-bound, capped, or waiting on
storage/memory. [observed: user report, 2026-12-07]

The research and measurement plan—including GPU/Vulkan, SSD/I/O, memory, worker scaling,
SIMD/AVX2, shader cache comparisons, and limitations—is in
[performance-research.md](./performance-research.md).

## Completed work

### SQLite navmesh cache and controls

- The SQLite navmesh cache, offline prebuild command, and launcher/pause-menu cache controls
  were implemented and verified earlier; the feature was committed as
  `44262b69234e57abeda2e468447b14d53804de16`. [observed: prior session handoff]
- The full-master graph build was measured at about 0.33 seconds, but no game-install
  cold-versus-warm benchmark was available. This is not a general gameplay FPS result.
  [documented: `docs/design/navmesh.md` §1]
- Detailed implementation, tests, cache key limitations, and verification are preserved in
  the earlier continuation note described by the session history; consult
  [navmesh design](../design/navmesh.md) and [performance research](./performance-research.md)
  before changing that feature.

### Phase 1: release profile and Rapier parallelism

- Both workspaces use thin LTO and one codegen unit for `release`; `release-quick` disables
  LTO and uses 16 codegen units while retaining incremental compilation. [observed:
  `Cargo.toml`, `engine/Cargo.toml`]
- `crates/fnv-phys` enables Rapier `parallel` alongside `enhanced-determinism`. Default
  panic unwinding was retained because the code uses `catch_unwind`. [observed:
  `crates/fnv-phys/Cargo.toml`; call sites cited in `docs/handoff/performance-research.md`]
- README documentation, `.gitignore`, and both Cargo lockfiles were updated. The root
  ignore now covers `/vendor/rapier3d/target/`; do not inspect or manually remove build
  target contents. [observed: prior session handoff]
- Scoped checks passed: root/engine binary checks, release and release-quick engine checks,
  `fnv-phys` debug/release tests (248 passed, 1 ignored each), `fnv-phys` release clippy,
  Rapier determinism across 1/2/8 workers, and root/engine cargo-deny. [observed: prior
  session verification]
- A post-change `build-and-install.sh` run completed successfully. The script was not
  edited. [observed: prior session]
- No in-game FPS gain was measured. LTO and Rapier parallelism remain plausible
  CPU-bound-work optimizations, not measured outcomes. [hypothesis]

### Existing shader/pipeline warming (not new work in this sequence)

- The engine already persists composed shaders, a driver pipeline cache, and a pipeline
  manifest, and prewarms loaded meshes under start/travel loading screens. The prewarm
  restores frustum culling before the screen drops. [observed:
  `engine/nvforever/src/pipeline_disk_cache.rs:1–95`,
  `engine/nvforever/src/pipeline_prewarm.rs:1–30`]
- A recorded Novac scenario reports aggregate pipeline-ready times of 6.3 s in the
  unmodified comparison, 6.4 s on the first implementation run, and 1.2 s on the second
  run with a warm NVIDIA cache; with a cold NVIDIA cache the respective figures were
  21.7 s, 17.7 s, and 1.1 s. The same record reports loading-screen waits separately.
  These are one scenario's pipeline timings, not sustained FPS results or a prediction for
  the user's GPU/driver. [observed: `engine/nvforever/src/pipeline_disk_cache.rs:4–27`]
- In that prewarm observation, about 4,800 meshes were drawn under the screen; 43 pipelines
  were requested after it versus 45 without prewarm. The intent is first-use hitch reduction,
  not assumed steady-state FPS. [observed:
  `engine/nvforever/src/pipeline_prewarm.rs:18–25`]
- Use `NVF_PIPELINE_CACHE=0` and `NVF_PIPELINE_PREWARM=0` for controlled comparisons. Do not
  add a second warm-up mechanism unless measurements show a remaining gap. [observed:
  `engine/nvforever/src/pipeline_disk_cache.rs:71–73`,
  `engine/nvforever/src/pipeline_prewarm.rs:49`]

## Phase 2 validation record

### Phase 2: slow-frame diagnostics

Implementation is complete. The current engine check and both settings-layout test runs
passed. The focused profile unit tests and strict engine clippy are limited by unrelated
existing failures documented below; do not fix those unrelated sites as part of this phase.

- `engine/nvforever/src/main.rs`: added `--slow-frame-log-ms` and
  `NVF_SLOW_FRAME_LOG_MS`; CLI/environment override is set before logging setup. The most
  recent edit removed the `requires = "play"` constraint so the environment override also
  works on default play startup.
- `engine/nvforever/src/profile.rs`: threshold state, span timing buckets, 60-frame
  summaries, optional GPU sample, and unit tests. CPU span buckets use system-name
  classification and may overlap across threads; do not treat them as exclusive wall-clock
  time.
- `engine/nvforever/src/settings.rs`: Debug settings row; the most recent edit adds a
  nonstandard CLI/env threshold to the disabled choice list so the active override is
  visible.
- `crates/nvf-settings-layout/src/lib.rs`,
  `engine/nvf-play/src/settings_layout.rs`: shared row placement and corresponding layout
  fixtures.
- `docs/settings-reference.md` and `README.md`: usage and override documentation.
- Root `nvf-settings-layout` tests (5) and clippy passed. The focused `nvf-play` layout
  placement tests completed with 2 passed, 0 failed (2 tests ran; 3,299 filtered out).
  The exact command line was not retained in the session output. [observed: test output,
  2026-12-07]
- The current engine production check passed after the latest code edits:
  `distrobox enter fedora -- cargo +nightly check --release --locked --manifest-path engine/Cargo.toml --bin nvforever`.
  It emitted existing workspace-unused-dependency and vendored Bevy/WGPU future-incompatibility
  warnings, but exited successfully. [observed: current session, 2026-12-07]
- Scoped engine clippy was attempted with
  `distrobox enter fedora -- cargo +nightly clippy --release --locked --manifest-path engine/Cargo.toml -p nvforever --bin nvforever -- -D warnings`.
  It failed in unchanged `nvf-play` code: the recursion-depth overflow at `nvf-play/src/save.rs:918`
  and `clippy::unnecessary_lazy_evaluations` at `nvf-play/src/pipboy/device_screen.rs:170`
  and `nvf-play/src/pipboy/items.rs:973`. Do not modify those unrelated sites for this task.
  [observed: current session, 2026-12-07]
- New `profile.rs` unit tests have not run: the `nvforever` library test harness is blocked
  by a pre-existing unrelated argument-count error in
  `engine/nvforever/src/discord_rpc.rs:305` (`format_presence` call has seven arguments,
  function takes eight). Do not fix this unrelated error as part of Phase 2. [observed:
  current validation]
- The host Rust 1.95.0-nightly is too old for Bevy 0.20.1. Use the `fedora` distrobox with
  `cargo +nightly` (last reported version 1.102.0-nightly) for engine checks. [observed:
  current session]

## Phase checklist and todos

These checkboxes mirror the session todo list below. Update both after each major change;
keep the dependency order and never mark work done before its checks pass.

- [x] **Navmesh cache and controls** — SQLite cache, offline prebuild, launcher and
  pause-menu controls. Session todo: `cache-validation`, `launcher-cache-controls`,
  `pause-cache-controls`, `final-cache-verification`.
- [x] **Phase 1: release profile and Rapier parallelism** — implementation, scoped checks,
  and release install completed; no in-game FPS gain measured. Session todo:
  `phase1-release-install`.
- [x] **Existing shader/pipeline warming** — disk caches and loading-screen prewarm already
  exist. This is not new work; testing its effect on the user's GPU remains part of
  profiling.
- [x] **Phase 2: slow-frame diagnostics** — code, docs, engine check, and settings-layout
  tests complete; profile unit tests/clippy have unrelated baseline blockers recorded here.
  Session todo: `phase2-slow-frame-watchdog`.
- [ ] **Phase 3: simulation/animation LOD** — inspect current sleep/settle and animation/
  Foot IK paths; implement safe distance/idle LOD with focused tests. Session todo:
  `phase3-simulation-lod`.
- [ ] **Phase 4: deterministic AI/LOS parallelism** — inspect existing `ComputeTaskPool`
  usage and AI/detection/physics constraints; gather, parallel read-only compute, serial
  deterministic apply; add parity and budget tests. Session todo:
  `phase4-ai-los-parallelization`.
- [ ] **Phase 5: cooked physics cache and cell retention** — verify Rapier serialization
  support; add bounded strong `LEAF_CACHE` retention and a safe persistent cooked-TriMesh/
  BVH cache for eligible terrain/large static meshes, with async writes, invalidation, and
  tests. Session todo: `phase5-physics-bvh-cache`.
- [ ] **Phase 6: short-TTL LOS cache** — add bounded observer/target result reuse with
  movement, cell, door/combat/reset invalidation and deterministic apply. Session todo:
  `physics-los-cache`.
- [ ] **Phase 7: Prepared-NIF cache** — add worker-thread persistent caching using VFS
  source metadata, bounded storage, corruption fallback, and small-asset bypass. Session
  todo: `prepared-nif-disk-cache`.
- [ ] **Phase 8: parsed ESM index cache** — use `Plugin::cache_identity()` without eager
  full-file `fingerprint()` hashing; add safe fallback, limits, timing, and tests. Session
  todo: `esm-index-cache`.
- [ ] **HRTF/headphone audio investigation** — after the queued cache work, inspect the
  current audio path, output backend, platform support, and settings implications before
  proposing a setting. Session todo: `hrtf-audio-investigation`.
- [ ] **Profile and benchmark the finished work** — run reproducible CPU/GPU/I/O/memory
  measurements, worker-count and batch-size comparisons, and only test AVX2 where profiling
  finds a suitable hotspot. Session todo: `performance-profiling-evaluation`.
- [ ] **Final README and results report** — report exact changes and checks; state measured
  FPS/frame-time results only and document unmeasured limits. Session todo:
  `performance-readme-results`.

## Performance measurement plan

- Capture the same repeatable gameplay scene in release builds. Record build/profile,
  hardware, resolution, settings, actor count, frame cap/VSync state, and whether caches are
  cold or warm. Measure median and p95/p99 frame times, FPS, main-thread time, total CPU
  utilization, GPU timings, storage activity, and memory/paging as available.
- The user reports about 2.2 cores used on a 20-core CPU. Profile first; low usage can also
  mean a frame cap, GPU wait, synchronization, or serial bottleneck. If CPU-bound, compare
  the existing task pool with multiple worker counts and batch sizes; do not spawn threads
  for each request. Require deterministic output parity and repeatable frame-time gains.
- On the RTX 4080 Super/Vulkan path, use engine GPU timings plus a GPU frame capture (for
  example Nsight Graphics or RenderDoc where supported). For streaming stutters, measure
  I/O latency/throughput and process memory, paging, and allocation pressure. Compare cold
  and warm asset/pipeline runs separately.
- Consider AVX2 only after profiling finds a dense, regular numeric hotspot; keep a portable
  CPU path unless the project's supported hardware policy is explicitly changed. Rapier
  SIMD feature compatibility with `parallel` + `enhanced-determinism` is not yet verified.
- No game Data directory is available in this environment, so in-game performance/cache
  benchmarks may remain blocked until the user can run the build on their install.

## Worktree and safety notes

- The last full status, before this progress handoff was created, showed Phase 1/2
  modifications in `.gitignore`, both Cargo manifests/lockfiles, `crates/fnv-phys/Cargo.toml`,
  README, settings layout, engine settings/profile/main, and `docs/settings-reference.md`;
  the research note was untracked. Confirm `git status --short` before staging or committing
  because status may have changed since that snapshot. [observed: current session]
- `NVForeverSofia-windows-x86_64.zip` is untracked and must remain untouched. Do not edit
  `build-and-install.sh`; it has completed successfully.
- Do not inspect game binaries, leaked source, holdouts, or `nv-rs`; do not include game
  data/dumps; do not write to the game installation or `Documents\My Games\FalloutNV`.
- Follow `CLAUDE.md` scoped checks, do not manually edit Cargo lockfiles, and avoid broad
  formatting that would create unrelated diffs. No commits or pushes were requested.
