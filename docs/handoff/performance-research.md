# Performance research snapshot

This note preserves the verified repository findings gathered before the next performance
changes. It distinguishes existing behaviour from proposed work; the cache and diagnostic
ideas below are not claims of measured improvement.

For the current phase checklist, implementation status, validation blockers, and continuation
instructions, see [performance-progress.md](./performance-progress.md).

## What is already in the repository

### Navmesh cache

- [documented: `docs/design/navmesh.md` §1] The SQLite cache stores the assembled navigation
  graph under NVForever's cache root. Ordinary gameplay does not build that graph; the
  recorded full-master build took 0.33 seconds, and the cache's cold-versus-warm effect has
  not been measured on a game install.
- [documented: `docs/design/navmesh.md` §1] The cache key uses ordered plugin names and
  file path, size, and modification time; in-memory plugins use a content fingerprint.
  Replacing a file without changing its path, size, or modification time can reuse stale
  data.
- [observed: `crates/fnv-nav/src/cache.rs`] The existing cache uses `postcard` for graph
  serialization and rebuilds on a miss or invalid payload. The earlier implementation's
  tests covered cache round-tripping, corruption, and plugin-key invalidation.

### Release profiles and Rapier

- [observed: `Cargo.toml` lines 27–42; `engine/Cargo.toml` lines 56–75] Both workspaces
  use thin LTO and one codegen unit in `release`, while `release-quick` disables LTO and
  uses 16 codegen units with incremental compilation. Existing debug information settings
  were preserved.
- [observed: `crates/fnv-phys/Cargo.toml`; `vendor/rapier3d/Cargo.toml` features
  `parallel` and `enhanced-determinism`] Rapier 0.36.1 exposes `parallel` through optional
  Rayon and enables deterministic math through `enhanced-determinism`. The workspace
  resolved a single Rayon version in the root and engine lockfiles; prior determinism tests
  passed at multiple worker counts.
- [observed: `engine/nvforever/src/body_weapons.rs:273`,
  `engine/nvforever/src/dlss/win.rs:136`, and
  `crates/nvf-dlss-files/src/download/mod.rs:280`] The code uses `catch_unwind`, so
  switching release panics to abort would change existing recovery behaviour. The profile
  changes therefore leave unwind behaviour at Rust's default.
- [hypothesis] Thin LTO and Rapier parallelism may improve CPU-bound runtime work, but the
  size of any FPS gain depends on workload and hardware. No in-game before/after FPS
  measurement has been made.

## Research for the queued work

### Slow-frame diagnostics

- [observed: `engine/nvforever/src/frame_telemetry/plugin.rs`] `FrameTelemetryPlugin`
  collects `FrameCount`, `Time<Real>` duration, and optional renderer diagnostics. It is
  opt-in and writes structured captures through the existing capture pipeline.
- [observed: `engine/nvforever/src/frame_telemetry/capture.rs`] Capture records are admitted
  through bounded synchronous channels and a writer thread; normal frame collection does
  not wait for each record to be written.
- [observed: `engine/nvforever/src/profile.rs`] Per-span profiling is requested with
  `NVF_PLAY_TEST_PROFILE` and relies on Bevy tracing spans; its existing hitch line defaults
  to 100 ms. It is not a standard-release, configurable subsystem timer.
- [observed: `engine/nvforever/src/stall_watch.rs:43, 95`] The stall watcher notices a
  10-second gap without a drawn frame. It diagnoses hangs, not ordinary slow frames.
- [observed: `engine/nvforever/src/frame_pace.rs`] `NVF_PACE_LOG` measures pacing and
  main-thread time to render hand-off; it does not break down physics, AI, animation, or
  streaming.
- [observed: `engine/nvforever/src/log_queue.rs:18–62`] `log_queue::Lines` normally queues
  output to a writer thread. If the queue exceeds its 4 MiB backlog limit, the pushing
  thread drains it itself, so this path is not an absolute guarantee against caller-thread
  I/O under an overloaded logger.
- [documented: `docs/design/settings-page.md` §0; observed:
  `crates/nvf-settings-layout/src/lib.rs` Sofia AI Suite section] A new pause-menu setting
  belongs in the shared settings layout and `docs/settings-reference.md`; the current Sofia
  settings use `fnv-sim::custom_tweaks` atomics and registered choice lists in
  `engine/nvforever/src/settings.rs`.

### Physics cooked-mesh cache

- [observed: `crates/fnv-phys/src/convert.rs`] `LEAF_CACHE` has a weak index for converted
  Rapier leaves and now strongly retains recent small model-collision conversions within
  256 entries and 65,536 source geometry-weight units. Oversized shapes and entries evicted
  from that bounded retention are recooked after their last collider unloads.
- [observed: `crates/fnv-phys/src/cache.rs`, `convert.rs`, and `world.rs`] Large converted
  triangle meshes now use a versioned SQLite cache with SHA-256 payload checksums, a
  16 MiB per-entry cap, and a 256 MiB logical-payload cap. Cache keys hash the serialized
  source collision shape, conversion scale, cache-key version, and Rapier version. This
  intentionally avoids dependence on VFS file metadata or container paths, at the cost of
  serializing/hash-walking each eligible source mesh on lookup.
- [observed: `engine/nvf-play/src/phys.rs` and `phys/prepare.rs`] The cache is opened and
  used only from the background physics cell-loader job, only when game data is available,
  and only under `EngineHome::user().cache()`. Synchronous inline loads bypass persistent
  cache I/O; unattended runs without their own `NVFOREVER_HOME` also bypass it.
- [observed: `crates/fnv-phys/src/cache.rs` and `convert.rs` tests] Serialization round-trip,
  corrupted-entry fallback, content/scale key invalidation, cached conversion bounds,
  triangle/material preservation, and raycast parity are covered by focused tests.
- [observed: `vendor/rapier3d/Cargo.toml` `serde-serialize` feature; resolved Parry 0.31.1
  source] Parry's `TriMesh` serde representation includes its BVH, and `SharedShape`
  serializes through a typed-shape representation. No in-game cold/warm timing or FPS gain
  has been measured, so the real-world benefit and the cache's cold-run overhead remain
  unknown. [hypothesis]

### Other requested persistent caches

- [observed: `engine/nvforever/src/pipeline_disk_cache.rs:1–95`] Shader/pipeline reuse is
  already implemented: composed shader data, a driver pipeline cache, and a saved pipeline
  manifest are retained under the user's cache root. It has validation and bounded-cache
  behavior; `NVF_PIPELINE_CACHE=0` disables it for comparison.
- [observed: `engine/nvforever/src/pipeline_prewarm.rs:1–30`] Start/travel loading screens
  draw loaded meshes without frustum culling until their pipelines are ready, then restore
  culling before the screen drops. This targets first-use pipeline hitches, not steady-state
  rendering throughput.
- [observed: `engine/nvforever/src/pipeline_disk_cache.rs:4–27`] A Novac 22:00 test recorded
  aggregate pipeline-ready time of 6.3 s in the unmodified comparison, 6.4 s on the first
  run with the implementation and 1.2 s on its second run with a warm NVIDIA cache. With a
  cold NVIDIA cache, the corresponding values were 21.7 s, 17.7 s and 1.1 s. The measured
  loading-screen waits also changed, but these are one recorded scenario's pipeline timings,
  not a measurement of sustained FPS or a guarantee for another GPU/driver.
- [observed: `engine/nvforever/src/pipeline_prewarm.rs:18–25`] The same prewarm work drew
  about 4,800 meshes under the screen and left 43 pipelines requested after it, versus 45
  without prewarm. The user-facing benefit should therefore be evaluated as reduced
  first-use hitching/loading wait; any steady-FPS effect remains unmeasured.
- [hypothesis] For the 4080 Super/Vulkan run, compare cold and warm starts and first
  traversal after loading, using the existing pipeline-cache and prewarm disable switches
  for an A/B. GPU captures and frame-time traces can show whether a hitch is pipeline
  compilation rather than ordinary rendering. Do not add a second warm-up mechanism unless
  those measurements expose a remaining gap.
- [observed: `engine/nvforever/src/lodgen.rs:332–359`] The existing generated-LOD key uses
  stable FNV-1a over generator inputs and cheap plugin metadata (name, size, and
  modification time), rather than hashing entire plugin files.
- [observed: `crates/fnv-esm/src/plugin.rs:96–101`] `Plugin` already exposes
  `cache_identity()` and a separate lazy `fingerprint()` hook. The Parsed ESM cache still
  needs inspection of `Plugin::load`, node serialization, and downstream raw-byte needs;
  no conclusion about safe lazy-byte behaviour has been established.
- [observed: source inspection] `nvf-assets::PreparedModel` is not directly serializable:
  it contains Bevy mesh/material/bindpose handles, rig data, and model metadata, while
  worker preparation reserves handles and returns separate `DeferredAssets`. A persistent
  cache therefore needs a plain CPU-side DTO and explicit asset-handle reconstruction, not
  `serde` on `PreparedModel`. Stable VFS source identity and which prepared fields can safely
  be reconstructed remain to be designed.
- [not yet researched] HRTF support, the current audio spatialization path, and backend
  constraints have not been investigated.

### Multithreading and SIMD/AVX2: FPS evaluation plan

The goal is to establish whether these changes improve frame rate on representative
gameplay, not to assume they will.

1. **Establish the bottleneck.** Use the slow-frame diagnostics and a repeatable scene to
   capture frame-time distributions, main-thread time, subsystem timings, and GPU time when
   available. Also capture representative Vulkan frames with a GPU profiler (for example,
   NVIDIA Nsight Graphics or RenderDoc, where supported) to inspect GPU work and identify
   expensive passes. Engine GPU counters are useful for ongoing timing, but should not
   replace a frame capture when they cannot explain the cost. For streaming scenarios,
   measure asset-read latency/throughput and bytes read, plus process working set, peak
   memory, paging/page faults, and allocation or memory-bandwidth pressure where tooling
   permits. Use OS-level I/O and memory profiling to distinguish slow storage from CPU
   decompression, cache misses, or memory pressure; compare cold and warm runs separately.
   Record hardware, build profile, resolution, scene, actor count, and settings. If frames
   are GPU-bound, CPU parallelism or AVX2 may not improve FPS; if CPU-bound, GPU
   optimization may not help. Storage or memory changes matter only when their timings
   correlate with frame-time stalls.
2. **Parallel work where inputs are independent.** The LOS and hostility workloads are
   already parallelized: `detection.rs` dispatches LOS at 32 rays (chunks of 16) and
   read-only hostility queries at 256 pairs (chunks of 256), gathering stable inputs and
   applying results serially. Actor animation also uses chunked compute with serial apply
   (`locomotion.rs`). The thresholds are engineering choices, not measured optima. Verify
   parity and determinism, then compare worker counts and batch sizes; small batches should
   stay serial to avoid dispatch overhead.
3. **Evaluate SIMD only in measured numeric hot loops.** AVX2 is 256-bit SIMD on supported
   x86 CPUs. First inspect compiler output or benchmark an existing library/kernel; only
   consider explicit SIMD for dense, regular arithmetic such as batches of distances or
   geometry calculations. Physics query calls, branches, and memory-bound work may not
   vectorize well. Verify the supported CPU/build matrix and preserve a safe portable path;
   do not require AVX2 for the general build without an explicit compatibility decision.
4. **A/B one change at a time.** Compare release builds on the same saved/reproducible
   workload, with warm-up and repeated runs. Report median and tail frame times (p95/p99),
   FPS, main-thread time, CPU/GPU utilization, memory use, and storage activity; use GPU
   captures to explain changes in render cost. Include low- and high-workload cases so
   dispatch overhead and scaling are visible. Keep a change only when the improvement is
   repeatable and exceeds measurement noise without correctness or determinism regressions.

- [observed: `engine/nvforever/src/detection.rs` and `locomotion.rs`] Shared-pool LOS,
  hostility, and animation work is present. The new serial/parallel LOS test is blocked
  before execution by the unrelated `discord_rpc.rs` test-harness error, and no FPS gain is
  measured. [hypothesis] Parallel work helps only when enough independent requests exist and
  the main thread is CPU-bound. SIMD/AVX2 has a narrower opportunity and should follow
  evidence of a vectorizable numeric hotspot.
- [not yet verified] Rapier's current `parallel` and `enhanced-determinism` configuration
  does not establish that its SIMD feature is compatible or enabled. Check the vendored
  feature definitions, determinism tests, and supported CPUs before proposing that change.

## Measurement and implementation limits

- [observed: `docs/design/navmesh.md` §1 and prior validation] No game Data folder was
  available for the navmesh cold/warm benchmark. The current release-profile changes also
  have no measured in-game FPS result.
- [observed: prior session] Phase 1 code and scoped tests/checks were completed; the
  post-change `build-and-install.sh` release run later completed successfully. The script
  and untracked ZIP remain protected from edits.
- [observed: session validation, 2026-12-07] Slow-frame diagnostics' engine release check
  and settings-layout tests passed; scoped engine clippy is blocked by unchanged findings in
  `nvf-play`, and focused profile unit tests remain blocked by the unrelated
  `discord_rpc.rs` test-harness compile error. The current implementation status, exact check
  results, and remaining phases are tracked in
  [performance-progress.md](./performance-progress.md). Phase 3 simulation/animation LOD is
  implemented with focused physics tests; its engine checks and in-game performance
  measurement are tracked there. AI/LOS parallelism is present but its new parity test and
  performance validation remain outstanding. Persistent cooked-physics caching is now
  implemented and tested. Short-lived LOS answer reuse and its budget/fairness path already
  exist in `engine/nvforever/src/detection.rs`; see the Phase 6 findings in
  [performance-progress.md](./performance-progress.md). Prepared-NIF and parsed ESM caches
  remain follow-up work. No new cache performance gain has been measured in this session.
