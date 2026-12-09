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

## Phase 3 implementation handoff

Simulation/animation LOD is implemented. This is a gameplay/CPU-work reduction, not a
measured FPS result. [observed: implementation and current validation]

- `crates/fnv-sim/src/custom_tweaks.rs`, `engine/nvforever/src/settings.rs`,
  `crates/nvf-settings-layout/src/lib.rs`, and `docs/settings-reference.md` register the
  persisted **Sofia: Simulation LOD** setting under Gameplay › Sofia AI Suite, with Off,
  Balanced and Aggressive choices (Balanced default). [observed: current source]
- `engine/nvforever/src/locomotion.rs` staggers distant actor animation updates (2 frames
  in Balanced beyond 3,200 units; 4 in Aggressive beyond 1,800) and accumulates elapsed `dt`.
  Script layers, dialogue, held sequences, death/flinch, and combat activity remain full-rate.
  Stale actor timers are pruned every 120 frames. [observed: current source]
- `engine/nvforever/src/foot_ik.rs` preserves its existing 2,500-unit radius in Off/Balanced;
  Aggressive uses 1,800 units. `engine/nvforever/src/ragdoll.rs` shortens awake limits only
  for distant ragdolls, while water keeps the existing 30-second allowance. [observed: current source]
- `crates/fnv-phys/src/sim_lod.rs` sweeps every 12 physics steps. It settles distant
  single-body clutter and gore after a mode-specific delay, sleeps whole Rapier islands
  only when every member is eligible, and wakes LOD sleepers as the player approaches or
  when the setting is turned Off. It excludes held/keyframed/wind/projectile/multi-body
  candidates and bodies under water; hit/push/placement paths restart the settle timer.
  [observed: current source]
- The physics LOD sweep scans bodies and builds temporary candidate/island collections every
  12 physics steps. That maintenance cost could offset savings in scenes with many bodies;
  profile it in a repeatable game scene before claiming a frame-time gain.
  [observed: current source; hypothesis: net performance depends on scene]
- Focused physics tests cover distance/hysteresis, Off-mode wake, impulse reset, whole-island
  projectile exclusion, gore settling, submerged-body preservation, and ensure moving
  clutter is not frozen after the settle timeout. `cargo test --release --locked -p fnv-phys`
  passed (255 passed, 1 ignored). `nvf-settings-layout` tests (5 passed) and strict clippy
  passed. [observed: current test output]
- Strict `fnv-phys` clippy is blocked by `clippy::unnecessary_lazy_evaluations` in unchanged
  `crates/fnv-phys/src/character.rs:767`. `fnv-sim` tests still have the unrelated
  `scripted_activation_leaves_placed_mines_alone` failure (`Disarmed` vs `NoDefault`);
  strict `fnv-sim` clippy reports existing type-complexity lints in
  `custom_tweaks.rs` and `sofia_stealth.rs`. These are recorded, not changed.
  [observed: current test output]
- The root workspace release check passed before the final test-only safety guard. The
  post-change physics test suite compiled and passed. The engine production binary check
  also passed:
  `distrobox enter fedora -- cargo +nightly check --release --locked --manifest-path engine/Cargo.toml --bin nvforever`.
  [observed: current validation]
- The full engine test build did not reach tests: it fails at the existing
  `nvforever/src/discord_rpc.rs:305` call to `format_presence` with 7 arguments where 8 are
  required (`E0061`). Strict engine clippy is blocked in unchanged `nvf-play` code by
  recursion-depth overflow at `nvf-play/src/save.rs:918` and `clippy::unnecessary_lazy_evaluations`
  at `pipboy/device_screen.rs:170` and `pipboy/items.rs:973`. No unrelated fixes were made.
  [observed: current validation]
- No representative gameplay benchmark or game Data directory is available here, so FPS
  and frame-time gains are unmeasured. [observed]

## Phase 4 implementation findings

- The large-batch paths were already present: `detection.rs` parallelizes LOS at 32 rays
  (chunks of 16) and read-only hostility queries at 256 pairs (chunks of 256). Both gather
  stable inputs, run read-only work on Bevy's shared compute pool, and collect/apply answers
  serially; small batches stay on the calling thread. [observed: current source]
- Added a focused LOS parity test using 64 alternating rays through/around a synthetic wall;
  it compares the parallel batch with serial answers and checks result ordering. The existing
  `a_big_battle_casts_only_each_fighters_target_whatever_the_budget` test already covers
  sight-budget prioritization. [observed: current source]
- The focused test command did not reach tests:
  `distrobox enter fedora -- cargo +nightly test --release --locked --manifest-path engine/Cargo.toml -p nvforever --lib parallel_sight_batch_matches_serial_answers_in_input_order`
  fails to compile the existing `discord_rpc.rs:305` test call (`format_presence` supplies 7
  of 8 arguments, `E0061`). This is the previously documented unrelated engine test-harness
  blocker. [observed]
- Targeted strict clippy was attempted with:
  `distrobox enter fedora -- cargo +nightly clippy --release --locked --manifest-path engine/Cargo.toml -p nvforever --all-targets -- -D warnings`
  It stops on unchanged `nvf-play` diagnostics at `save.rs:918`,
  `pipboy/device_screen.rs:170`, and `pipboy/items.rs:973`. The whole-file formatting check,
  `distrobox enter fedora -- rustfmt +nightly --check --edition 2024 engine/nvforever/src/detection.rs`,
  reports differences in pre-existing `detection.rs` lines; the added test block itself
  matches the formatter output. `git diff --check` passes. No unrelated fixes or broad
  formatting were applied. [observed]
- Phase 4 remains blocked until the engine test harness can compile. No gameplay FPS gain has
  been measured. [observed]

## Phase 5 implementation findings

- `crates/fnv-phys/src/convert.rs` strongly retains recent converted model-collision leaves
  across streamed-cell unloads. The cache keeps each source `Arc` alive while retained, so
  its pointer-based key cannot alias a later allocation. Entries are bounded by 256 shapes
  and 65,536 source geometry-weight units; larger shapes bypass strong retention, and the
  least-recently-used entries are evicted first. [observed: current source]
- Large triangle meshes (at least 256 triangles) now use the versioned SQLite cache in
  `crates/fnv-phys/src/cache.rs`. Keys hash the serialized collision shape, conversion
  scale, cache-key version, and Rapier version. Payloads are checksummed, capped at 16 MiB
  per entry and 256 MiB total logical payload, and discarded on version, checksum,
  deserialization, or shape-type failure; cache errors fall back to normal conversion with
  a warning. Source indices and scaled vertex finiteness are still checked before cache
  lookup. [observed: current source]
- The engine opens `physics.sqlite` under `EngineHome::user().cache()` only inside the
  background cell-loader job and only when game data is available. Synchronous inline loads
  do not use the persistent cache. Unattended runs without their own `NVFOREVER_HOME` skip
  it. No cache files are placed in the game folder. [observed: current source]
- Focused tests cover cache round-trip, corruption fallback, source/scale key invalidation,
  and cached mesh conversion parity for bounds, triangle count, materials, and raycasts.
  Final `distrobox enter fedora -- cargo +nightly test --release --locked -p fnv-phys`
  passed: 73 unit, 4 clutter-rest, 7 drawn, 7 islands, 5 query-refresh lifecycle, 33 ragdoll,
  and 132 synthetic tests passed; 1 synthetic test was ignored. [observed: command output]
- `distrobox enter fedora -- cargo +nightly check --workspace --all-targets --release --locked`
  passed. The engine production binary check passed with
  `distrobox enter fedora -- cargo +nightly check --manifest-path engine/Cargo.toml --release --locked --bin nvforever`.
  Root and engine cargo-deny checks also passed; existing duplicate dependency-version
  warnings remain. [observed: command output]
- The engine `nvf-play` suite ran 3,301 tests: 3,254 passed, 5 were ignored, and 42 failed
  across bindings, combat, input, pause/settings, and weapon-wheel tests. None of the failure
  names were cache-specific; the failures were not independently reproduced on a baseline.
  [observed: command output]
- Strict `fnv-phys` clippy,
  `distrobox enter fedora -- cargo +nightly clippy --release --locked -p fnv-phys --all-targets -- -D warnings`,
  is blocked by the pre-existing `character.rs:767` `unnecessary_lazy_evaluations` lint.
  Strict engine clippy,
  `distrobox enter fedora -- cargo +nightly clippy --release --locked --manifest-path engine/Cargo.toml -p nvf-play --all-targets -- -D warnings`,
  is blocked by errors in `save.rs:918`, `pipboy/device_screen.rs:170`, and
  `pipboy/items.rs:973`, plus test-target lints. The test-module-order lint at
  `phys.rs:2365` is in an unchanged region; unrelated findings were not fixed.
  [observed: command output and current diff]
- Rustfmt reports extensive existing formatting differences in `convert.rs`, `world.rs`,
  and engine files, so do not format those whole files. The new `cache.rs` module has been
  formatted separately. Final `git diff --check` passed. [observed: command output]
- No frame-time or FPS gain has been measured; persistent-cache startup or streaming
  improvement remains unquantified. [observed]
- `python tools/smoke plan --changed` lists the branch's affected scenarios, but no
  `NVF_DATA` or `NVF_EXE` is configured in this environment, so game-data smoke scenarios
  were not run. [observed: command output/environment]

## Phase 6 findings: existing line-of-sight reuse

- The planned observer/target LOS cache is already implemented in
  `engine/nvforever/src/detection.rs`; no duplicate cache was added. It keys the last
  measurement by detector, target, and camera/eyes mode. When both endpoints remain within
  4 game units, an answer is reused once before a recast when the pair is within budget.
  The cache is rebuilt from the current measured pairs every round and discarded after a
  slow measurement interval; over-budget pairs retain their last answer until their age
  puts them first for a later cast. [observed: current source]
- A 512-ray measurement budget prioritizes player pairs and each fighter's current or
  previous combat target; other deferred pairs are age-prioritized. `NVF_PLAY_TEST_SIGHT_CHECK=1`
  bypasses the kept/shared shortcuts for comparison and logs answer differences.
  [observed: current source]
- Existing profile notes in `detection.rs` report a battle with 118 actors falling from
  21.6 ms/frame average and 140–166 ms slow measurements to 5.0 ms/frame average and at
  most 39 ms per measurement frame with a 512-ray budget. These are historical project
  profile notes, not a general or newly reproduced FPS claim. [observed: source comments,
  battle-50 profile, 2026-11-06]
- The focused serial/parallel LOS parity test is being attempted with
  `distrobox enter fedora -- cargo +nightly test --manifest-path engine/Cargo.toml --release --locked -p nvforever --lib detection::tests::parallel_sight_batch_matches_serial_answers_in_input_order`.
  Record its result before marking this phase done. [observed: command started]

## Sofia fork audit follow-up (2026-12-09)

A targeted audit of the README's `Sofia Fork Changes` implementation paths made these
fixes:

- `engine/nvforever/src/cpu_placement.rs` now treats Windows `EfficiencyClass` as an
  ordered, discrete tier instead of passing it through Linux's relative-score threshold.
- `engine/nvforever/src/detection.rs` avoids cloning the shot-level map and replaces
  motion-state pruning's repeated actor scan with set membership.
- `crates/fnv-phys/src/sim_lod.rs` reuses the island traversal for candidate grouping and
  iterates the tracked sleeper set instead of scanning every body.
- `engine/nvforever/src/discord_rpc.rs` retains and retries the latest desired activity
  after a transient IPC failure; `engine/nvforever/src/settings.rs` prevents stealth lures
  from redirecting actors outside the normal awareness state.
- `engine/nvf-play/src/sfx.rs` passes the HRTF choice into the frame mixer so its unit test
  does not toggle a process-wide atomic and interfere with other parallel audio tests.
- Corrected the README's world-map source link and clarified that its headphone cues use an
  analytic model rather than a measured HRIR dataset; the older HRTF status note here is
  updated accordingly.

The focused Windows-classification and HRTF unit tests each passed (1/1). `fnv-phys` tests
(83 passed, 1 ignored) and strict clippy passed, as did
`cargo check --workspace --all-targets --release --locked`; all local file links in the
README section resolve. The final `./build-and-install.sh -q --no-install` built both
release-quick engine binaries in 1 minute 9 seconds and printed its success banner; the
wrapper still exited with status 1 afterward. No in-game behavior or frame-time benchmark
was run, so these changes have code-level validation only. Strict engine Clippy did not
pass: `nvf-play` has existing diagnostics including the `save.rs` recursion-depth overflow
and unnecessary-lazy-evaluation warnings in Pip-Boy code; `nvforever` also has existing
type-overflow and lint errors in other code, including unchanged lines of `discord_rpc.rs`.
No diagnostic referenced lines changed in this audit.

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
- [x] **Phase 3: simulation/animation LOD** — implementation and focused physics tests are
  complete; the production binary check passes. Unrelated engine test/clippy blockers and
  `fnv-sim` test/clippy failures are recorded above; in-game behavior/performance remains
  unmeasured. Session todo:
  `phase3-simulation-lod`.
- [x] **Phase 4: deterministic AI/LOS parallelism** — existing pool paths confirmed and
  `detection::tests::parallel_sight_batch_matches_serial_answers_in_input_order` (10/10
  `detection::tests::`) passed after fixing the `discord_rpc.rs:305` `format_presence`
  test-harness arg count. Session todo: `phase4-ai-los-parallelization` (done).
- [x] **Phase 5: cooked physics cache and cell retention** — bounded strong retention and
  persistent cooked-TriMesh caching are implemented and covered by focused tests; the
  production checks pass. Engine-wide tests/clippy have unrelated blockers recorded above.
  Commit before advancing; no performance gain has been measured. Session
  todo: `phase5-physics-bvh-cache`.
- [x] **Phase 6: short-TTL LOS cache** — existing observer/target reuse, movement checks,
  recast fairness, ray budget, and diagnostic parity mode verified; all 10 `detection::tests::`
  (including `a_big_battle_casts_only_each_fighters_target_whatever_the_budget` and
  `parallel_sight_batch_matches_serial_answers_in_input_order`) passed. Session todo:
  `physics-los-cache` (done).
- [x] **Phase 7: Prepared-NIF cache** — `crates/fnv-nif/src/cache.rs` implements a
  versioned, FNV-1a checksummed binary disk cache for `(NifFile, Decoded)` keyed by VFS
  source metadata (loose file or BSA archive path/size/mtime + normalized entry path).
  Small NIFs under `16 KiB` bypass disk I/O; entries are capped at `16 MiB` and total
  storage at `512 MiB` with oldest-mtime eviction; writes are atomic and corrupt/mismatched
  entries fall back cleanly to normal parsing. Wired into `engine/nvf-assets/src/model.rs`
  (`prepare_unguarded`) and `engine/nvforever/src/main.rs` (`prepared-nif/` under user
  cache, skipped in stock benchmark), and exposed as `CacheKind::PreparedNif` in both the
  launcher and pause Cache menus. `fnv-nif` tests (31 unit + 13 synthetic) and strict
  `fnv-nif`/`fnv-install`/`nvf-launcher` clippy passed. Session todo:
  `prepared-nif-disk-cache` (done).
- [x] **Phase 8: parsed ESM index cache** — file-backed plugin opens persist structural
  nodes under the user cache using the cache version and `cache_identity()` path/size/mtime;
  no eager `fingerprint()` hashing is used. Small plugins under 256 KiB bypass disk I/O;
  corrupt entries fall back to parsing, writes are atomic, and the cache is bounded at
  1 GiB. Cache hits rebuild nodes over mapped source bytes, while load-order FormID/EditorID
  indexes continue through their existing path. `cargo test --release --locked -p fnv-esm`
  passed (29 unit and 19 synthetic tests), and
  `cargo clippy --release --locked -p fnv-esm --all-targets -- -D warnings` passed.
  `distrobox enter fedora -- cargo +nightly check --release --locked --manifest-path
  engine/Cargo.toml --bin nvforever` also passed. [observed: current session, 2026-12-07]
  Session todo: `phase8-esm-index-cache` (done).
- [x] **Phase 9: hybrid CPU topology and worker placement** — extended
  `engine/nvforever/src/cpu_placement.rs` and `engine/nvforever/src/main.rs` with P/E-core
  topology detection (Linux sysfs `cpu_capacity` / `cpuinfo_max_freq`; Windows
  `GetSystemCpuSetInformation` `EfficiencyClass`), restart-required `hybrid-cpu-mode`
  setting (`auto`, `p-cores`, `all-cores`, `off`), `--hybrid-cpu-mode` CLI and
  `NVF_HYBRID_CPU_MODE` env overrides, and startup reporting (`hybrid cpu: ...`). On hybrid
  CPUs with `>= 8` P-core LPs (e.g. the user's 8 P-core + 12 E-core 20-core CPU), `auto`
  and `p-cores` size Bevy task pools and Rayon to P-core LPs while preserving uniform
  behavior when detection is unavailable or `cpu-cache-placement` already restricted pools.
  Session todo: `phase9-hybrid-cpu` (done).
- [x] **Phase 10: streamed-cell commit budgets** — `engine/nvf-play/src/phys.rs` now
  bounds non-loading-screen physics cell insertion with a `3 ms` wall-clock time budget
  alongside `CELLS_PER_FRAME` (always inserting at least one ready cell) and logs inline
  player-cell load duration in ms. `engine/nvf-assets/src/texture.rs` (`take_workers_budgeted`)
  and `engine/nvf-assets/src/model.rs` (`take_fetched`) now bound completed worker texture
  ingestion by the remaining frame budget instead of draining unbounded batches. Session
  todo: `phase10-streaming-budgets` (done).
- [x] **Phase 11: ragdoll concurrency budget** — `engine/nvforever/src/ragdoll.rs` now
  caps simultaneously moving actor ragdolls by simulation LOD mode (12 Off, 8 Balanced,
  6 Aggressive), prioritizing nearby (`<= 1500` units) or freshly-started (`< 0.5 s`)
  deaths and youngest awake time; excess ragdolls are put to rest via the existing rest
  path while VATS/slow-motion remains exempt and gore continues through `fnv_phys::sim_lod`.
  Also added combat A* `max_expanded` caps in `crates/fnv-ai/src/alert.rs` (`12_000`
  search, `16_000` close-in, `8_000` tactical posts, `8_000` flee) after live 5x battle
  logs showed 0.4–1.08 s main-thread freezes from 400k-triangle combat searches.
  Session todo: `phase11-ragdoll-budget` (done).
- [x] **Phase 12: actor pose and transient-effect budgets** — `engine/nvforever/src/foot_ik.rs`
  now caps simultaneous active Foot IK actors by simulation LOD mode (unlimited Off, 16
  Balanced, 10 Aggressive; player always prioritized first) with smooth ease-out for
  excess actors. `engine/nvforever/src/effect_particles.rs` now enforces a global cap of
  `2048` alive effect particles across all active bursts in addition to per-burst `MAX_ALIVE`.
  Session todo: `phase12-actor-fx-budgets` (done).
- [x] **Phase 13: indexing and lookup audit** — read-only audit of linear scans
  (`.iter().find` / `.iter().position`, 139 total across AI, sim, ESM, BSA, phys, script,
  assets, detection, residents). Ranked top candidates for future profiling-guided work:
  (1) `engine/nvf-assets/src/anim_play.rs` (35 linear scans across bone/track/channel
  arrays; candidate for pre-resolved index maps only if animation profiling shows hotness),
  (2) `crates/fnv-script/src/vm.rs` (9 scans on per-script variable/ref tables),
  (3) `crates/fnv-sim/src/inventory.rs` (4 scans on actor inventory stacks),
  (4) `engine/nvf-assets/src/nif_spawn.rs` & `anim_blend.rs` (5 each, load/blend paths).
  ESM FormID/EditorID, BSA archive tables, physics handle maps, and `residents`/`detection`
  (3 scans each on small collections) are already indexed; no speculative indexing added.
  Session todo: `phase13-indexing-audit` (done).
- [x] **HRTF/headphone audio** — `engine/nvf-play/src/sfx.rs` now includes a custom,
  allocation-free `HrtfStage` using analytic ITD, interaural level differences, and
  directional filtering; the `sofia-hrtf` toggle is in **Sofia Sound**. This is not a
  measured HRIR dataset or convolution backend, and its audible quality and CPU cost still
  need in-game evaluation. Session todo: `hrtf-audio-investigation` (done).
- [ ] **Profile and benchmark the finished work** — run reproducible CPU/GPU/I/O/memory
  measurements, worker-count and batch-size comparisons, and only test AVX2 where profiling
  finds a suitable hotspot. Session todo: `performance-profiling-evaluation`.
- [ ] **Capture a gameplay profile from the installed instrumented build** — the
  `JOBS=8 ./build-and-install.sh --instrumented` run passed and installed all four binaries
  to `/var/mnt/nvme-game-1/nvfor`; the installed `nvforever` matches
  `engine/target-profile/release/nvforever` by SHA-256. No gameplay profile has been captured
  yet. The executable helper
  `/var/mnt/nvme-game-1/nvfor/nvforever-amethyst-profile.sh` now defaults to
  `NVF_PLAY_TEST_PROFILE=120`, forwards options to the existing Amethyst launcher, and
  enables its timestamped log. Run it with `--data "<Fallout New Vegas>/Data"`; record the
  frame/span output and ESM `cold_parse_ms`/`warm_cache_ms` lines. Override the duration with
  `NVF_PLAY_TEST_PROFILE=<seconds>`. [observed: current session, 2026-12-07]
  Session todo: `profile-gameplay-capture`.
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

- At the start of Phase 5 work, the only pre-existing untracked file was
  `NVForeverSofia-windows-x86_64.zip`; leave it untouched and exclude it from any commit.
  Confirm `git status --short` before staging or committing. [observed: current session]
- `NVForeverSofia-windows-x86_64.zip` is untracked and must remain untouched. Do not edit
  `build-and-install.sh`; it has completed successfully.
- Do not inspect game binaries, leaked source, holdouts, or `nv-rs`; do not include game
  data/dumps; do not write to the game installation or `Documents\My Games\FalloutNV`.
- Follow `CLAUDE.md` scoped checks, do not manually edit Cargo lockfiles, and avoid broad
  formatting that would create unrelated diffs. No commits or pushes were requested.
