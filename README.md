# NVForever

An open-source, clean-room reimplementation of the **Fallout: New Vegas** engine, in the spirit of OpenMW. It runs on the data files of *your own copy* of the game; it ships no Bethesda content and contains no Bethesda or Gamebryo code.

> **Disclaimer:** NVForever is not affiliated with or endorsed by Bethesda Softworks, ZeniMax Media, Microsoft, or Obsidian Entertainment. See [LEGAL.md](LEGAL.md).

---

## Contents

- [Getting Started](#getting-started)
- [Mods](#mods)
- [Building from Source](#building-from-source)
- [Sofia Fork Changes](#sofia-fork-changes)
  - [Disk Caches](#disk-caches)
  - [Runtime Performance & Physics Parallelism](#runtime-performance--physics-parallelism)
  - [Amethyst Mod Manager Support (`--amethyst`)](#amethyst-mod-manager-support---amethyst)
  - [Gameplay, Gunplay, Stealth, AI & Controls](#gameplay-gunplay-stealth-ai--controls)
  - [Discord Rich Presence](#discord-rich-presence)
  - [Expanded Worldspace Maps (Nova Arizona, TTW, etc.)](#expanded-worldspace-maps-nova-arizona-ttw-etc)
  - [Native Linux Build & Install](#native-linux-build--install)
- [Community, Bugs & Contributing](#community-bugs--contributing)
- [Support & Licence](#support--licence)

---

## Getting Started

1. Own and install *Fallout: New Vegas* (base game; DLC optional).
2. Download a build from the [releases page](https://github.com/LootJunkieAzza/NVForever/releases) and unpack it **outside** the game folder.
3. Run `nvforever.exe` (or `./nvforever.sh` on Linux) and point it at your game folder when asked.

NVForever **never writes into the game folder**. Its settings, saves, and logs live in:

| Platform | Default Data Directory |
| :--- | :--- |
| **Windows** | `Documents\My Games\NVForever` |
| **Linux** | `~/.local/share/nvforever` (or `$NVFOREVER_HOME`) |
| **macOS** | `~/Library/Application Support/NVForever` |

**Optional:** NVIDIA DLSS upscaling on an RTX graphics card (Windows), using files downloaded from NVIDIA — see [docs/dlss.md](docs/dlss.md).

---

Optional: the launcher's look, from its built-in themes to your own colours: see
[docs/launcher-themes.md](docs/launcher-themes.md).

## Mods

- **Mod Organizer 2:** add `nvforever.exe` to MO2's executables (the drop-down beside
  **Run**, then **<Edit…>**) and start it from there. It loads the plugins ticked in MO2,
  in MO2's order, and the game folder MO2 manages. See
  [docs/mod-organizer-2.md](docs/mod-organizer-2.md). `--mo2` only reads that instance.
  Started from MO2, NVForever leaves out the launcher's own mods folder.
- **Without a mod manager:** put the mod in the game's `Data` folder, then turn its plugin
  on in `Documents\My Games\NVForever\plugins.txt` with a `*` in front of its line. The
  order of the lines is the load order. NVForever keeps its own list, so the original
  game's mod list is not changed. A plugin, archive, or loose file in `Data` is still read.

### Built-in Launcher Mod Manager

The launcher's **Mods** page acts as its own virtual mod manager. Mod folders live in the launcher home's `mods` folder (`Documents\My Games\NVForever\mods` on Windows, `~/.local/share/nvforever/mods` on Linux, or under `NVFOREVER_HOME`), never inside the game directory.

- **Installing:** Drop a folder or an archive onto the mod list. **Quick Install** opens — click **OK** to use the archive as-is, or **Manual** to browse files and set `<data>` as the mod root. Interactive installers open in their own window. Nothing is copied until you confirm, and nothing is written into `Data`.
- **Ordering & Conflicts:** Drag folders or plugins to reorder them; the **bottom checked folder wins** when two share a file. Click **Conflicts** to highlight shared files (**green** = this folder wins, **red** = a lower folder wins; **Hide conflicts** clears the marks).
- **Applying:** Click **Apply** to write the active plugin list and folder order. Base game files and mods in `Data` are still read, with matching files in `mods` taking priority.
- **Overwrite:** Turn loose files in the launcher's Overwrite folder into a mod via right-click → **Make mod below**.

### Profiles & Backups

A profile stores a single-folder name alongside your mod folder order and plugin load order inside the launcher's `profiles` directory.

- **Save / Add profile:** **Save** updates the open profile. **Add profile** (or pressing Enter) saves under the typed name and prompts before overwriting an existing profile.
- **Load:** Loads a profile's mod list and load order without copying mod files. Dropping an older instance's `profiles` folder onto the path line lets you read and load it read-only.
- **Backups:** **Save backup** stores a dated copy of your mod list and load order; **Load backup** restores it into a profile. Lowering the retention count asks before deleting old backups. Mod files themselves are never copied or deleted.

You can still drop an archive onto the Mods page. **Quick Install** opens.
OK uses the archive as it is. Manual lists the files, and `<data>` is the
folder that becomes the mod. Nothing is copied until OK, and it is not copied
into Data. The install runs in the background with a progress bar and a **Stop**
button; the rest of the Mods page and Play wait until it ends. After an install, a copy of the archive (or of a single file installed by
itself, such as a plugin) is kept in the launcher's `downloads` folder (the **Downloads**
tab). **Saves** is a tab on the right of the Mods page.

Each profile folder contains:

| File | Description |
| :--- | :--- |
| `modlist.txt` | One mod per line in Mod Organizer 2 format (`+` enabled, `-` disabled, `-Name_separator` separator). Highest-priority (winning) mod is listed first in the file and shown last on the page. Right-click a row to add separators; double-click to rename. |
| `locks.txt` | Locked mods, one per line (MO2's format has no lock mark). |
| `plugins.txt` | Enabled plugins, prefixed with `*`. |
| `loadorder.txt` | Every plugin on the page, first loaded first. |
| `note.txt` | Profile note. |
| `archives.txt` | Archive names stored with the profile, one per line. |

### Mod Organizer 2

Add `nvforever.exe` to MO2's executables (drop-down beside **Run** → **\<Edit…\>**) and launch from there. NVForever reads MO2's ticked plugins, load order, and managed game folder in read-only mode (`--mo2`). See [docs/mod-organizer-2.md](docs/mod-organizer-2.md).

### Manual Installation (No Mod Manager)

Place the mod inside the game's `Data` folder and enable its plugin in `Documents\My Games\NVForever\plugins.txt` by prefixing its line with `*`. Line order sets load order. NVForever keeps its own list so the original game's load order stays untouched. Plugins, archives, and loose files in `Data` are all read normally.

### Script Extenders

Script extenders (**xNVSE**, **JIP LN**, **JohnnyGuitar**, and several smaller extenders) are built directly into the engine. Their script functions run natively without loading `.dll` plugins (which NVForever never loads). Mods relying on engine memory patches or unimplemented functions may not work yet.

---

## Building from Source

**Requirements:** [Rust](https://rustup.rs) and Python 3.11+.

On **Apple Silicon**, use a native Rust toolchain and Xcode Command Line Tools. The build uses Metal and reads the same `Data` directory as Windows — `FalloutNV.exe` is not required.

```bash
# Build and run the engine
cd engine
cargo run --release --bin nvforever -- --data "<path to Fallout New Vegas>/Data"
```

```bash
# Build the standalone launcher (from repository root)
cargo build --release --locked -p nvf-launcher
# Output: target/release/nvforever-launcher (or nvforever-launcher.exe on Windows)
```

- **Android (experimental):** [docs/android.md](docs/android.md) *(device qualification pending)*
- **More docs:** [docs/development.md](docs/development.md) (build, test, options, tools) · [docs/status.md](docs/status.md) (what's built and what's left) · [Open Issues](https://github.com/LootJunkieAzza/NVForever/issues)

---

## Sofia Fork Changes

Custom Linux mod-manager integration, world/combat/gunplay/stealth overhauls, performance tooling, and the **Sofia AI Suite** added in this fork. All gameplay settings are live-tweakable and searchable in **Pause Menu → Settings → Gameplay** and saved to `NVForever.ini`.

### Disk Caches

Inspect and manage NVForever's persistent disk caches (all stored under NVForever's own cache folder, never in `Data`):
- **Launcher:** `Game folder → CACHE` — shows total and per-cache sizes for **Navmesh**, **Physics**, **ESM Index**, **Prepared NIFs**, **Shaders & Pipelines**, and **World LOD**, with per-cache **Clear** buttons plus **Build Navmesh Cache** / **Cancel**.
- **In-Game:** `Pause Menu → Settings → Cache` — displays the on-disk size breakdown for all caches alongside Navmesh cache build/clear/cancel controls.
- **Code references:** [navmesh cache](crates/fnv-nav/src/cache.rs), [cooked physics cache](crates/fnv-phys/src/cache.rs), [ESM index cache](crates/fnv-esm/src/cache.rs), [prepared-NIF cache](crates/fnv-nif/src/cache.rs), [cache layout](crates/fnv-install/src/lib.rs), [launcher cache UI](crates/nvf-launcher/src/app/sofia_cache.rs), [in-game cache UI](engine/nvf-play/src/sofia_cache_ui.rs).

> **Note:** Reusing disk caches can shorten startup, streaming, or navigation-graph builds, but they are **not** a general steady-state FPS guarantee. *(See [docs/design/navmesh.md](docs/design/navmesh.md) §1.)*

### Runtime Performance & Physics Parallelism

Release builds use thin LTO and one codegen unit for cross-crate optimization while
retaining debug information for backtraces. `release-quick` keeps incremental builds,
disables LTO, and uses 16 codegen units for faster iteration. [documented: [Cargo.toml](Cargo.toml), [engine/Cargo.toml](engine/Cargo.toml)]

Desktop `nvforever` builds enable the `mimalloc` global allocator by default (with purge
delay `0`) to reduce multi-threaded heap contention in heavy scenes, at the cost of
~1 GB more committed memory. [documented: [nvforever Cargo.toml](engine/nvforever/Cargo.toml), [allocator setup](engine/nvforever/src/main.rs)]

Physics uses Rapier's `parallel` feature together with `enhanced-determinism`; it uses
Rayon's shared worker pool unless a dedicated pool is configured. Rapier's worker-count
test verifies identical simulation results with 1, 2, and 8 workers, and `fnv-phys`
determinism tests pass with parallel enabled. No additional Rayon version is introduced.
[documented: [fnv-phys Cargo.toml](crates/fnv-phys/Cargo.toml), [Rapier thread-count test](vendor/rapier3d/tests/thread_count_determinism.rs)]

Large AI detection batches also use Bevy's shared compute pool: line-of-sight rays and
read-only hostility checks are gathered in stable order, computed in chunks, and applied
serially. Smaller batches stay on the calling thread. This is intended to reduce CPU
work on busy scenes; no in-game FPS gain has been measured.
[documented: [detection batches](engine/nvforever/src/detection.rs),
[round hostility](crates/fnv-game/src/awareness.rs)]

Detection reuses a prior line-of-sight answer for a still observer/target pair when both
endpoints remain within 4 game units; under budget, it is reused once before a recast.
The 512-ray budget prioritizes the player and current combat targets, then rotates older
deferred pairs.
`NVF_PLAY_TEST_SIGHT_CHECK=1` compares these shortcuts with fresh rays. The detector's
profile notes report a reduction from 21.6 to 5.0 ms per frame in a 118-actor battle at
the 512-ray budget; this is a recorded profile, not a general FPS guarantee.
[observed: [detection implementation and profile notes](engine/nvforever/src/detection.rs)]

File-backed ESM plugins also use a persistent structural-index cache in NVForever's cache
folder. It keys entries by cache version and source path, size, and modification time
without hashing the full plugin; small plugins under 256 KiB bypass it. Cache hits reuse
the parsed node layout over the mapped source bytes, while normal FormID/EditorID index
construction still runs. This targets repeat startup parsing, not per-frame FPS; its
real-world startup benefit has not yet been measured.
[documented: [ESM cache](crates/fnv-esm/src/cache.rs), [plugin loading](crates/fnv-esm/src/plugin.rs)]

These settings may improve CPU-bound frame time through optimized code and parallel
physics work, but actual FPS gains depend on the scene and hardware and have not been
measured in-game. Release retains Rust's default unwind behavior because the engine and
supporting crates use `catch_unwind`. [documented: [engine body handling](engine/nvforever/src/body_weapons.rs), [DLSS handling](crates/nvf-dlss-files/src/download/mod.rs)]

Optional slow-frame diagnostics are available under **Pause Menu → Settings → Gameplay → Sofia Performance** (`sofia-slow-frame-log-ms`).
They are off by default; choose a threshold or start with `--slow-frame-log-ms 17`
(`NVF_SLOW_FRAME_LOG_MS=17`) to log a summary every 60 frames. The summary attributes
Bevy system-span time to physics, AI/detection, animation/foot IK, script tick, asset
streaming and render/GPU sync. GPU time is included only when renderer diagnostics provide
a sample; these timings identify likely hotspots and do not themselves establish an FPS
gain. [documented: [profile span collection](engine/nvforever/src/profile.rs), [settings](engine/nvforever/src/settings.rs), [settings layout](crates/nvf-settings-layout/src/lib.rs)]

**Gameplay → Sofia Performance → Sofia: Simulation LOD** offers Off, Balanced, and Aggressive
modes. The modes reduce distant actor-animation and Foot IK work, shorten distant ragdoll
awake limits, and gradually settle distant clutter and gore; held bodies, projectiles, and
submerged bodies are excluded from physics LOD. Actors in combat, dialogue, scripted layers,
held sequences, death, or flinch keep full-rate animation. Off wakes bodies put to sleep by
this setting. [documented: [simulation LOD policy](engine/nvforever/src/sim_lod.rs), [physics LOD](crates/fnv-phys/src/sim_lod.rs)]
The feature has focused physics tests, but no in-game FPS gain has been measured.
[observed: no gameplay benchmark recorded, [performance handoff](docs/handoff/performance-progress.md)]

Recent small model-collision conversions are retained in a bounded in-memory cache across
cell streaming (up to 256 entries and 65,536 geometry-weight units); oversized shapes are
not retained. Large triangle meshes also use a bounded SQLite cooked-mesh cache under
NVForever's own cache folder (16 MiB per entry, 256 MiB total payload); it is used only by
the background cell loader, keyed by source geometry and scale, and invalid or unavailable
entries fall back to normal conversion. It never writes to the game folder. Neither cache
has a measured FPS gain yet. [observed: [physics conversion cache](crates/fnv-phys/src/convert.rs),
[cooked-mesh cache](crates/fnv-phys/src/cache.rs), [performance handoff](docs/handoff/performance-progress.md)]

Additional staged performance controls (unbenchmarked in-game until a before/after profile is recorded):
- **Prepared-NIF disk cache:** Parsed and decoded NIFs (`>= 16 KiB`) are cached under `prepared-nif/` keyed by VFS source metadata (16 MiB entry cap, 512 MiB total budget, atomic writes, corruption fallback). [documented: [NIF cache](crates/fnv-nif/src/cache.rs)]
- **Hybrid CPU worker sizing:** Detects P-core / E-core topology (Linux sysfs / Windows `EfficiencyClass`) and sizes Bevy/Rayon pools to P-core LPs on hybrid CPUs when `hybrid-cpu-mode` is `auto` (default) or `p-cores`. Override with `--hybrid-cpu-mode auto|p-cores|all-cores|off` or `NVF_HYBRID_CPU_MODE`. [documented: [CPU placement](engine/nvforever/src/cpu_placement.rs)]
- **Streaming & battle budgets:** Bounds non-loading-screen physics cell insertion (`3 ms`/frame) and worker texture ingestion, caps real-time combat A\* expansions (`8k–16k` triangles), caps concurrent moving actor ragdolls (12 Off / 8 Balanced / 6 Aggressive) and active Foot IK actors (unlimited Off / 16 Balanced / 10 Aggressive), and caps global active effect particles at `2048`. [documented: [performance handoff](docs/handoff/performance-progress.md)]

### Amethyst Mod Manager Support (`--amethyst`)

- Native `--amethyst` CLI flag (optionally paired with `--profile "<Name>"`) auto-detects Amethyst Mod Manager (Flatpak or native Linux), reads `games/Fallout New Vegas/paths.json` (`staging_path` & `game_path`), and picks up `last_profile` from `amethyst.ini`.
- Relaxed `plugins.txt` parsing supports Amethyst's headerless `plugins.txt` and case-insensitive `default` profile lookup.
- **Code references:** [install & Amethyst detection](crates/fnv-install/src/lib.rs), [CLI wiring](engine/nvforever/src/main.rs).

### Gameplay, Gunplay, Stealth, AI & Controls

<details open>
<summary><strong>Gameplay → Sofia Gameplay</strong> (World, Companions, Economy & Combat Scaling)</summary>

| Setting | INI Key(s) | Options & Behavior |
| :--- | :--- | :--- |
| **Group loot** | `group-loot`, `group-loot-range` | Press `T` while looking at a dead corpse to gather loot from all dead actor corpses (never containers) within `250`–`1500` units (default `500`) and open its loot menu. Pressing `T` elsewhere opens **Wait** normally. |
| **Mark & auto-sell trash** | `sofia-trash-auto-sell` | `Middle Click`, `Ctrl + Left Click`, or `J` in the Pip-Boy marks/unmarks items as `[TRASH]` and auto-sells them when opening a vendor with cap sound & HUD notice (stays marked for future loot, never oversells past the vendor's caps). |
| **Mark & auto-loot items** | `sofia-auto-loot` | Press `L` in the Pip-Boy or a container menu to mark/unmark items as `[AUTO]` and auto-loot them when opening containers or corpses (skips stealing; stacks with `[TRASH]`). |
| **Mark & auto-buy items** | `sofia-auto-buy` | Press `K` in the Pip-Boy, container, or vendor menu to mark/unmark items as `[BUY]` and auto-buy them when opening a vendor (runs after `[TRASH]` auto-sell, up to your available caps). |
| **Mark & auto-repair items** | `sofia-auto-repair` | Press `H` in the Pip-Boy to mark/unmark items as `[REPAIR]` and auto-repair only marked items when opening a repair vendor's menu (up to your available caps), with repair sound & HUD notice. All `[TRASH]`, `[AUTO]`, `[BUY]`, and `[REPAIR]` marks persist in `sofia-item-marks.ini`. |
| **Retroactive Explorer perk** | `sofia-retroactive-explorer` | Having the Explorer perk dynamically reveals all map markers on the world map — including new landmarks added by mods after picking the perk (without granting free fast travel). |
| **Bullet time** | `bullet-time`, `bullet-time-speed`, `bullet-time-drain` | Rebindable under `Controls → Movement → Bullet Time` (keyboard, Mouse 4/5, or gamepad). Slows world speed (`10%`–`50%`, default `25%`) at a configurable AP drain (`Free`–`40 AP/s`, default `20 AP/s`). |
| **Dynamic crosshair scale** | `crosshair-scale` | Scales the dynamic crosshair size (`50%`–`200%`, default `100%`). |
| **Objective markers** | `objective-markers`, `objective-marker-distance`, `objective-marker-fade` | Floating in-world diamonds (Fallout 4/76/Skyrim style) over active quest targets in your current cell/worldspace, with optional distance readout and fade distance (`Unlimited` or `1500`–`12000` units). |
| **Max humanoid companions** | `max-humanoid-companions` | `1 (Vanilla)`, `2`, `3`, `4`, `6`, or `Unlimited`. |
| **Max pet companions** | `max-pet-companions` | `1 (Vanilla)`, `2`, or `Unlimited` non-humanoid companions (ED-E, Rex, etc.). |
| **Companion revive (Last Stand)** | `sofia-companion-revive` | Instead of dying immediately, a living humanoid companion rushes to revive you via the co-op Downed UI (`E` to take over & revive; Game Over if your companion dies). |
| **Walk past world borders (no invisible walls)** | `sofia-no-world-borders` | Lets the player walk through invisible world border walls and mountain barriers (NPCs still respect invisible walls). |
| **Cell respawn hours** | `cell-respawn-hours` | Overrides `iHoursToRespawnCell` (`Default`, `1h`, `2h`, `6h`, `12h`, `24h`, `48h`, `72h`). |
| **All cells reset** | `all-cells-reset` | Ignores Encounter Zone *Never Resets* flags and brings back dead generic actors on cell reset (never quest, essential, persistent, merchant, or unique named NPCs). |
| **Respawn quest & named NPCs** | `respawn-quest-npcs` | Dead quest, essential, persistent, merchant, and unique named NPCs also come back on cell reset (for fun; may break quests). |
| **Kill rivals for reputation** | `kill-rival-rep`, `kill-rival-rep-amount` | Killing a faction's member gives configurable fame (`0.5`–`10.0`, default `0.5`) with the reputations of that faction's enemies (supports Fallout: New Vegas and TTW `TTW Reputations.esm` for now; more mod support planned). |
| **All world loot respawns** | `all-loot-respawns` | Respawns all non-merchant containers and picked-up loose world items on cell reset. |
| **Shop restock hours** | `shop-restock-hours` | Merchant stock & caps reset interval (`Default` Wed/Sun midnight, or `1h`–`72h`). |
| **Store caps multiplier** | `shop-caps-mult` | `1x`, `2x`, `3x`, `5x`, `10x` multiplier on merchant caps (`Caps001`) on restock. |
| **Store stock multiplier** | `shop-stock-mult` | `1x`, `2x`, `3x`, `5x`, `10x` multiplier on non-caps merchant item stock on restock. |
| **Enemy spawn multiplier** | `enemy-spawn-mult` | `1x`–`5x` multiplier for enabled, hostile generic respawning enemies (resolved after Encounter Zone level locks, with save/reload dedup, 20-unit interior-safe spacing, and dead-clone cleanup on cell reset). |
| **Enemy spawn cap / cell** | `enemy-spawn-cap` | `10`, `20`, `35`, `50`, or `Unlimited` max extra enemy clones per cell. |
| **Enemy HP multiplier** | `enemy-hp-mult` | `0.5x`–`5x` scaling on non-player actor max health. |
| **Enemy damage multiplier** | `enemy-damage-mult` | `0.5x`–`5x` scaling on damage dealt to the player (stacks with any difficulty preset). |
| **Headshot damage multiplier** | `headshot-damage-mult` | `0.5x`–`5x` scaling on headshot damage dealt to non-player actors. |

</details>

<details>
<summary><strong>Gameplay → Realistic Gunplay</strong> (Ballistics, Spread & Over-Penetration)</summary>

| Setting | INI Key(s) | Options & Behavior |
| :--- | :--- | :--- |
| **Sub-tick mouse aim** | `sofia-subtick-aim` | Compensates for half-frame mouse flick quantization when firing so fast flick shots land where you clicked instead of overshooting. |
| **Realistic ballistics** | `sofia-realistic-ballistics`, `ballistics-gravity-mult`, `ballistics-drag` | Replaces hitscan rounds with physical projectiles featuring caliber muzzle velocities, gravity drop (`0.5x`–`2.0x`), sight zeroing, quadratic aerodynamic drag, and optional layered `Config/PBB/*.ini` overrides from Data and enabled mods. |
| **Realistic spread & recoil bloom** | `sofia-realistic-spread`, `spread-bloom-cap`, `spread-settle-time` | Tight ADS first-shot precision with sustained-fire bloom plus movement, crouch, Strength requirement, crippled arm, and weapon condition modifiers. |
| **Armor & body over-penetration** | `sofia-overpenetration`, `overpen-max-targets` | Kinetic/DT/body-resistance pass-through with damage & velocity decay, exit deflection, Hollow Point non-penetration, and double-hit prevention. |

</details>

<details>
<summary><strong>Gameplay → Sofia Stealth</strong> (Vision, Sound, Concealment & HUD)</summary>

| Setting | INI Key(s) | Options & Behavior |
| :--- | :--- | :--- |
| **Stealth difficulty** | `sofia-stealth-difficulty`, `sofia-stealth-sight-mult`, `sofia-stealth-hear-mult`, `sofia-stealth-spot-mult` | Presets (`Vanilla`, `Forgiving`, `Tactical`, `Hardcore`, `Custom`) plus individual multipliers for NPC sight distance, hearing distance, and spot speed. |
| **Bush & foliage concealment** | `sofia-stealth-bush-conceal` | Crouching inside bushes/foliage (with Pip-Boy light off) cuts effective light level by `70%`, lowering the `LIGHT` meter. |
| **Detection indicators** | `sofia-stealth-indicators`, `sofia-stealth-indicator-range` | Overhead filling suspicion bars and `?` / `!` icons above visible NPCs (`Perception` or fixed distance). |
| **Directional detection ring** | `sofia-stealth-dir-ring` | Directional ring around the crosshair pointing toward spotting NPCs (white → amber → red). |
| **Impact / distraction lures** | `sofia-stealth-lures` | Shooting walls or surfaces draws the nearest unaware guard toward the impact point (radius scaled by projectile energy) instead of your position. |
| **Peripheral vision & darkness** | `sofia-stealth-vision`, `sofia-stealth-fov`, `sofia-stealth-detection-time` | Non-linear peripheral vision cone (`75°`–`130°`), darkness/crouch/motion sight scaling, and configurable base detection time (`0.4s`–`2.5s`). |
| **Action suspicion multipliers** | `sofia-stealth-actions` | Drawn weapons (`1.75x`), dragging bodies (`2.5x`), and recent shots (`3.0x`) accelerate NPC detection. |
| **Wall-attenuated hearing** | `sofia-stealth-hearing` | Walls muffle sound (`0.4x`), faint sounds trigger a glance rather than full alert, and distant sounds carry location error. |
| **Silent crouch footsteps** | `sofia-stealth-silent-crouch` | Crouching silences footsteps; only fast movement or sprinting is audible. |
| **Quiet walking footsteps** | `sofia-stealth-quiet-walk` | Walking instead of running reduces footstep noise (`0.65x` while sneaking, `0.75x` while standing). |
| **Enhanced noise feedback** | `sneak-gauges` | The existing LIGHT/NOISE HUD identifies `Silent`, `Footsteps`, `Gunshot`, and `Impact`. Segments are subdued while ambient sound cover masks the noise; values refresh on the detection pass rather than every frame. |
| **Smart search & single-responder** | `sofia-stealth-smart-search` | Lost searches expand outward by sector, and low-priority noises send only the nearest eligible guard. |
| **Corpse discovery alerts** | `sofia-stealth-body-discovery` | A guard spotting a corpse raises a search alarm at the body, then remembers that discovery for 60 seconds. |

</details>

<details>
<summary><strong>Gameplay → Sofia AI Suite</strong> (Tactics, Suppression, Squads & Performance Budgets)</summary>

| Setting | INI Key(s) | Options & Behavior |
| :--- | :--- | :--- |
| **AI skill difficulty** | `ai-skill-difficulty` | `Very Easy`–`Very Hard` scales NPC weapon skill for shot spread and melee attack chances without changing damage. |
| **Tactical enemy approach** | `tactical-ai-approach` | Ranged fighters use spread-out flank approaches, including beyond weapon range. |
| **Distance LOD** | `sofia-ai-lod` | `Off`, `Balanced`, `Aggressive` — throttles expensive cover/bound/wall-step searches for distant fighters while keeping animations and shooting smooth. |
| **Simulation LOD** | `sofia-sim-lod` | `Off`, `Balanced`, `Aggressive` — reduces distant animation, Foot IK, ragdoll, clutter, and gore work; see the performance notes above. [documented: [engine policy](engine/nvforever/src/sim_lod.rs), [physics policy](crates/fnv-phys/src/sim_lod.rs)] |
| **Think budget / frame** | `sofia-ai-budget` | `Unlimited`, `8`, `16`, `32` — caps expensive navmesh/raycast tactical searches per frame for smooth frame times in large battles. |
| **Sight ray budget** | `sofia-sight-budget` | `256`, `512`, `1024` — line-of-sight physics raycast budget per detection round. |
| **Tactical cover reload** | `sofia-cover-reload` | NPCs reload early (`< 35%` mag) while behind cover or out of sight instead of peeking empty. |
| **Bullet suppression & pinning** | `sofia-suppression` | Incoming fire, hits, and near-miss cover impacts build a decaying `0`–`100` suppression meter that forces enemies into cover, pins them longer, and widens aim spread. It now decays for every NPC each combat frame, even when the NPC is not evaluating cover. |
| **Cover search backoff** | existing tactical AI settings | Failed cover searches use exponential backoff and bounded, deduplicated rejected-cover memory, avoiding repeated expensive nav/physics searches at the same locations. |
| **Unseen-sniper scatter** | `sofia-sniper-scatter` | Sneak/distant kills alert nearby comrades to avoid the killzone and scramble to cover facing the estimated shot lane (`±20°` uncertainty). |
| **Sight-occluded flanking** | `sofia-occluded-flank` | Flankers evaluate candidate angles and prefer positions hidden from the player's line of sight. |
| **Adapt to player playstyle** | `sofia-playstyle-adapt` | Rolling dossier (`sniper`, `stealth`, `rusher`, `explosive`) — enemies spread wider vs. snipers/explosives and kite further back vs. melee/shotgun rushers. |
| **Humanized marksmanship** | `sofia-human-aim` | Post-sprint aim settle (`0.6s`), lateral sprint tracking lag, and darkness accuracy penalty (unless your Pip-Boy light is on). |
| **Gunfire echo & reinforcements** | `sofia-battle-echo` | Unsilenced gunfire echoes down vaults/camps to draw nearby idle allies; suppressed shots stay quiet. |
| **Predictive launchers & ally safety** | `sofia-smart-launchers` | Explosive weapons lead moving targets, aim near feet for splash damage, and hold fire if a charging melee ally would enter the blast. |
| **Anti-camper flush grenades** | `sofia-flush-grenades` | Armed human NPCs carrying grenades check ceiling headroom and lob flush grenades if you camp behind cover out of sight (`>= 4s`). |
| **Suppressive cover prefire** | `sofia-cover-prefire` | Gunners fire suppressive bursts at your last-seen cover edge for `~2.5s` after you duck out of sight. |
| **Squad-cohesive retreat & last stand** | `sofia-smart-retreat` | Wounded enemies fall back toward living squadmates (70% away / 30% toward allies) and snap into a cornered Last Stand instead of cowering endlessly. |
| **Doorway hold for backup** | `sofia-door-hold` | Lone gunmen approaching narrow doorways/chokepoints hold briefly for teammates to stack up instead of trickling in one-by-one. |
| **Fireteam Pin & Push** | `sofia-fireteam-roles` | Automatic/rifle fighters extend suppressive `sofia-cover-prefire` while shotgun/melee squadmates exploit the window to push angles. |

</details>

<details>
<summary><strong>Gameplay → Sofia Controls</strong> (Aim, Input Buffering & Latency)</summary>

| Setting | INI Key(s) | Options & Behavior |
| :--- | :--- | :--- |
| **Sub-tick mouse aim** | `sofia-subtick-aim` | Compensates for half-frame mouse flick quantization when firing so fast flick shots land where you clicked. |
| **Input buffering** | `sofia-input-buffer` | `Off`, `80 ms`, `120 ms` — buffers Jump, Reload, Fire, and Hotkeys (1–8) before animations/cooldowns end so inputs fire on the first valid frame. |
| **Swapchain max latency** | `sofia-swapchain-latency` | `Auto`, `1 Frame`, `2 Frames`, `3 Frames` — caps in-flight GPU frames (`desired_maximum_frame_latency`, applies on next launch). |

</details>

**Code references:** [tweak atomics & AI state](crates/fnv-sim/src/custom_tweaks.rs), [stealth system](crates/fnv-sim/src/sofia_stealth.rs), [ballistics helpers](engine/nvf-play/src/sofia_combat.rs), [item marks & auto-actions](engine/nvf-play/src/sofia_marks.rs), [tactical AI](crates/fnv-ai/src/alert.rs), [detection & LOS](engine/nvforever/src/detection.rs), [settings layout](crates/nvf-settings-layout/src/lib.rs), [Sofia settings registration](engine/nvforever/src/sofia_settings.rs).

### Sofia Sound (Headphone HRTF)

Live-toggleable binaural headphone spatialization under **Pause Menu → Settings → Audio → Sofia Sound → Sofia: Headphone HRTF** (`sofia-hrtf`, default `Off`):
- **Binaural cues:** Zero-allocation audio-thread `HrtfStage` with Woodworth ITD fractional-sample delay, far-ear head-shadow low-pass filtering (ILD), rear pinna high-frequency shading for front/back separation, and subtle elevation tilt.
- **Compatibility:** Chains cleanly after upstream NVForever's built-in wall-occlusion muffle (`pan.muffle()`), and is bit-identical to standard stereo panning when `Off`.
- **Code references:** [HRTF toggle atomic](crates/fnv-sim/src/custom_tweaks.rs), [Audio › Sofia Sound layout](crates/nvf-settings-layout/src/lib.rs), [Sofia settings registration](engine/nvforever/src/sofia_settings.rs), [binaural HRTF DSP](engine/nvf-play/src/sofia_hrtf.rs), [audio integration & unit test](engine/nvf-play/src/sfx.rs).
The spatial cues use a lightweight analytic model, not a measured HRIR dataset.

### Discord Rich Presence

Desktop builds automatically publish live Rich Presence to Discord when running locally:
- **Details:** `{name} • Lv. {level} • {hp}% HP • {weapon}` *(or `In Menus` before a save is loaded)*
- **State:** `{spot} ({wasteland})` — interior cell, exterior cell, or nearest map marker with the active worldspace (supports TTW worldspaces such as Mojave Wasteland and Capital Wasteland)
- **Timestamps:** Elapsed session time
- **Non-blocking IPC & cached markers:** Discord IPC (`connect` / `set_activity`) runs on a dedicated `discord-rpc` background thread via `mpsc::sync_channel(1)`, and worldspace map markers are cached once per worldspace instead of scanning all placed refs every 5 seconds. [documented: [Discord RPC](engine/nvforever/src/discord_rpc.rs)]

### Expanded Worldspace Maps (Nova Arizona, TTW, etc.)

Worldspace expansions that extend the Pip-Boy World Map (such as *Nova Arizona* or *TTW Fallout 3 Anniversary - DC*) work automatically:
- `world_map` falls back through earlier `WRLD` overrides in load order if a patch omits `ICON` or `MNAM`.
- Runtime `SetWorldspaceMapBounds` calls (e.g., from `NVSE/Plugins/Scripts/ln_*.txt`) apply directly to the Pip-Boy World Map.
- **Note:** Disable standalone world-map texture replacers so the expansion's `wasteland_nv_2048_no_map.dds` wins in the VFS.
- **Code references:** [world-map loading and fallback](engine/nvf-play/src/pipboy/data/read.rs), [runtime map bounds](engine/nvf-play/src/pipboy/data.rs).

### Native Linux Build & Install

Compile release binaries tuned for your local CPU (`-C target-cpu=native`, 20-core Core Ultra 7 265K / 32GB RAM / RTX 4080 Super) using `nightly`, `sccache`, and `clang` + `mold` inside the `fedora` distrobox, installing to `/var/mnt/nvme-game-1/nvfor/` ([build-and-install.sh](build-and-install.sh)):

```bash
./build-and-install.sh
```

For Bevy span profiling, build and install the instrumented release binaries, then launch
the game with a profile window:

```bash
JOBS=8 ./build-and-install.sh --instrumented
cd /var/mnt/nvme-game-1/nvfor
NVF_PLAY_TEST_PROFILE=120 ./nvforever --data "<path to Fallout New Vegas>/Data"
```

The profile lines are written to the game log; plugin startup also reports
`cold_parse_ms` or `warm_cache_ms` for cached ESM indexes. [documented:
[profiling instructions](docs/design/frame-rate-audit.md),
[ESM cache timing](crates/fnv-esm/src/plugin.rs)]

---

## Community, Bugs & Contributing

- **Community:** Chat, questions, and playtesting on [Discord](https://discord.gg/ECAY3KHFq).
- **Bug Reports:** Report bugs and differences from the original game via the [issue forms](https://github.com/LootJunkieAzza/NVForever/issues/new/choose). Crash logs are written to `Documents\My Games\NVForever\logs`. **Never attach game files.**
- **Contributing:** Pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first — the clean-room rules there determine what can be merged.

---

## Support & Licence

- **Support:** NVForever is free. To support upstream development: [ko-fi.com/lootjunkieazza](https://ko-fi.com/lootjunkieazza). Donations buy nothing extra; you still need your own copy of the game.
- **Licence:** GPL-3.0-or-later — see [LICENSE](LICENSE) and [LEGAL.md](LEGAL.md#licence).
