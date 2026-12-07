# NVForever

An open-source, clean-room reimplementation of the **Fallout: New Vegas** engine, in the
spirit of OpenMW. It runs on the data files of *your own copy* of the game; it ships no
Bethesda content and contains no Bethesda or Gamebryo code.

NVForever is not affiliated with or endorsed by Bethesda Softworks, ZeniMax Media,
Microsoft or Obsidian Entertainment. See [LEGAL.md](LEGAL.md).

## Getting started

1. Own and install *Fallout: New Vegas* (base game; DLC optional).
2. Download a build from the [releases page](https://github.com/LootJunkieAzza/NVForever/releases)
   and unpack it **outside** the game folder.
3. Run `nvforever.exe` (or `./nvforever.sh` on Linux) and point it at your game folder
   when asked.

NVForever never writes into the game folder. Its settings, saves and logs live in
`Documents\My Games\NVForever`.

Optional: NVIDIA DLSS upscaling on an RTX graphics card (Windows), with files downloaded
from NVIDIA: see [docs/dlss.md](docs/dlss.md).

## Mods

- **Mod Organizer 2:** add `nvforever.exe` to MO2's executables (the drop-down beside
  **Run**, then **<Edit…>**) and start it from there. It loads the plugins ticked in MO2,
  in MO2's order, and the game folder MO2 manages. See
  [docs/mod-organizer-2.md](docs/mod-organizer-2.md). `--mo2` only reads that instance.
- **Without a mod manager:** put the mod in the game's `Data` folder, then turn its plugin
  on in `Documents\My Games\NVForever\plugins.txt` with a `*` in front of its line. The
  order of the lines is the load order. NVForever keeps its own list, so the original
  game's mod list is not changed. A plugin, archive, or loose file in `Data` is still read.

The launcher's Mods page is its own manager. Mod folders live in the launcher
home's `mods` folder, not in the game folder: `Documents\My Games\NVForever\mods`
on Windows, `~/.local/share/nvforever/mods` on Linux, or under `NVFOREVER_HOME`
when it is set.

- Drop a folder or an archive on the mod list. An installer that needs a choice
  opens its own window. New plugins from that folder appear in the list.
- Drag a folder to move it. The bottom checked folder wins when two share a file.
  **Conflicts** marks a shared file green when this folder's copy is used, and red
  when a lower folder's copy wins (**Hide conflicts** turns the marks off).
- Drag plugins the same way. **Apply** writes the plugin list and the folder
  order the launcher uses. It does not link or copy files into the game folder.
  The base game and a mod installed in `Data` are still read from there. A file
  of the same name in the mods folder is the one opened.

A profile is a name you type, plus the folder order and the plugin order on the
page. The name is one folder name, not a path.

- **Save** updates the open profile. **Add profile**, or Enter in the name, stores
  the same lists under that name in `profiles` next to the mods folder, and asks
  before it replaces one that already exists. There is no save-location picker.
  **Save backup** keeps a dated copy of the mod list and the load order.
  Lowering how many are kept asks before the oldest backups are deleted.
  The mods themselves stay. **Load backup** writes that copy into a profile.
  None of these copy mod files.
  A profile folder holds:
  - `modlist.txt` — one mod a line, in Mod Organizer 2's form, so MO2 can read it.
    `+` is enabled, `-` is disabled, and a separator is `-Name_separator`.
    Right-click a row for a separator above or below it. Double-click a separator to
    rename it. The winning mod is first in the file. The page shows that mod last.
  - `locks.txt` — the locked mods, one a line (MO2's list has no lock mark).
  - `plugins.txt` — plugins that are enabled, a `*` before the name.
  - `loadorder.txt` — every plugin on the page, first loaded first.
  - `note.txt` — the note on the profile.
  - `archives.txt` — archive names stored with the profile, one a line.
- **Load** puts that profile's mod list and load order on the page. It does not
  copy a mod. Profiles are saved only in the launcher's `profiles` folder. A
  profiles folder dropped on the path line (an older instance's) can be read and
  loaded, and nothing is written into it.

**Apply** and **Load** do not write the game `Data` folder. Loose files in the
launcher's Overwrite folder become a mod from the mod list's right-click menu,
**Make mod below**. The new mod sits under that row. The game folder is not
used. Reading another program's instance with `--mo2` stays read-only.

You can still drop an archive onto the Mods page. **Quick Install** opens.
OK uses the archive as it is. Manual lists the files, and `<data>` is the
folder that becomes the mod. Nothing is copied until OK, and it is not copied
into Data.



Script extenders (xNVSE, JIP LN, JohnnyGuitar and several smaller ones) are built into the
engine: their script functions run without the plugin `.dll` files, which NVForever never
loads. A mod that needs a plugin's engine patches, or a function not built yet, may not work.

## Building from source

Needs [Rust](https://rustup.rs) and Python 3.11+.

On Apple Silicon, use a native Rust toolchain and Xcode Command Line Tools. The command
below builds the macOS executable; it uses Metal and reads the same `Data` directory as
the Windows version. You don't need to run `FalloutNV.exe`. Settings, saves and logs on
macOS go in `~/Library/Application Support/NVForever`.

```bash
cd engine
cargo run --release --bin nvforever -- --data "<path to Fallout New Vegas>/Data"
```

The launcher is a separate program, from the repository root:

```bash
cargo build --release --locked -p nvf-launcher
```

The program is `target/release/nvforever-launcher` (`nvforever-launcher.exe` on Windows).

Experimental Android source builds: [docs/android.md](docs/android.md) (device qualification pending).

More: [docs/development.md](docs/development.md) (build, test, options, tools) ·
[docs/status.md](docs/status.md) (what's built and what's left) ·
[open issues](https://github.com/LootJunkieAzza/NVForever/issues) (the work to do).

## Community

Chat, questions and playtesting: [Discord](https://discord.gg/ECAY3KHFq).

## Bugs

Report bugs and differences from the original with the
[issue forms](https://github.com/LootJunkieAzza/NVForever/issues/new/choose). Crash
reports are written to `Documents\My Games\NVForever\logs`. Never attach game files.

## Contributing

Pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) first: the clean-room
rules there decide what can be merged.

## Support

NVForever is free. If you'd like to support it: [ko-fi.com/lootjunkieazza](https://ko-fi.com/lootjunkieazza).
Donations buy nothing extra; you still need your own copy of the game.

## Licence

GPL-3.0-or-later; see [LICENSE](LICENSE) and [LEGAL.md](LEGAL.md#licence).

## Sofia Changes

Custom Linux mod-manager integration, world/combat tweaks, and the **Sofia AI Suite** added in this fork. All settings are live-tweakable and searchable in **Pause Menu → Settings → Gameplay** and saved to `NVForever.ini`.

### Sofia Perf
## Navmesh cache

The launcher's **Game folder -> Navmesh cache** card can build or clear the SQLite
navigation-graph cache for the saved load order. In game, open **Pause Menu -> Settings
-> Navmesh Cache** for the same controls and the cache size. Both screens show progress
and allow a build to be cancelled; cancelling during graph assembly leaves the existing
cache intact. The cache is stored in NVForever's cache folder, not in the game's `Data`
folder. [documented: [navmesh design](docs/design/navmesh.md) §1]

The graph is only built for navigation features that need it. Reusing the cache can
shorten those startup builds; it is not a general frame-rate or FPS improvement.
[documented: [navmesh design](docs/design/navmesh.md) §1]

### Amethyst Mod Manager Support (`--amethyst`)
- Added native `--amethyst` CLI flag (optionally paired with `--profile "<Name>"`) to auto-detect Amethyst Mod Manager (Flatpak or native Linux), read `games/Fallout New Vegas/paths.json` (`staging_path` & `game_path`), and pick up the active `last_profile` from `amethyst.ini`.
- Added relaxed `plugins.txt` parsing (supporting Amethyst's headerless `plugins.txt`) and case-insensitive `default` profile lookup.

### Gameplay → Sofia Gameplay
- **Group loot** (`group-loot`, `group-loot-range`): Looking at a dead corpse and pressing `T` gathers loot from all dead actor corpses (strictly corpses only, never containers) within range (`250`–`1500` units, default `500`) into that corpse and opens its loot menu. Pressing `T` anywhere else opens **Wait** normally.
- **Bullet time** (`bullet-time`, `bullet-time-speed`, `bullet-time-drain` + `Controls → Movement → Bullet Time`): Rebindable control (supports any keyboard key, Mouse 4/5, or gamepad button) to slow world speed (`10%`–`50%`, default `25%`) while spending configurable AP per real second (`Free`–`40 AP/s`, default `20 AP/s`).
- **Dynamic crosshair scale** (`crosshair-scale`): Scales the dynamic crosshair size (`50%`–`200%`, default `100%`).
- **Objective markers** (`objective-markers`, `objective-marker-distance`, `objective-marker-fade`): Fallout 4/76/Skyrim-style floating in-world diamonds over active quest targets in your current place, with optional distance readout and configurable fade distance (`Unlimited` or `1500`–`12000` units).
- **Max humanoid companions** (`max-humanoid-companions`): `1 (Vanilla)`, `2`, `3`, `4`, `6`, or `Unlimited` humanoid companions in your party at once.
- **Max pet companions** (`max-pet-companions`): `1 (Vanilla)`, `2`, or `Unlimited` non-humanoid/pet companions (ED-E, Rex, etc.) in your party at once.
- **Companion revive (Last Stand)** (`sofia-companion-revive`): Instead of dying immediately, a living humanoid companion rushes to revive you using the co-op Downed UI (press `E` to take over & revive; Game Over if your companion dies).
- **Cell respawn hours** (`cell-respawn-hours`): Override `iHoursToRespawnCell` (`Default`, `1h`, `2h`, `6h`, `12h`, `24h`, `48h`, `72h`).
- **All cells reset** (`all-cells-reset`): Ignores Encounter Zone *Never Resets* flags so every cell can reset on your respawn timer.
- **All world loot respawns** (`all-loot-respawns`): Respawns all non-merchant containers and picked-up loose world items when a cell resets.
- **Shop restock hours** (`shop-restock-hours`): Configurable merchant stock & caps reset interval (`Default` Wed/Sun midnight, or `1h`–`72h`).
- **Store caps multiplier** (`shop-caps-mult`): `1x`, `2x`, `3x`, `5x`, `10x` multiplier on merchant caps (`Caps001`) whenever shop stock restocks.
- **Store stock multiplier** (`shop-stock-mult`): `1x`, `2x`, `3x`, `5x`, `10x` multiplier on non-caps merchant item stock whenever shop stock restocks.
- **Enemy spawn multiplier** (`enemy-spawn-mult`): `1x`–`5x` multiplier for enabled, hostile generic respawning enemies (resolved after Encounter Zone levels are locked, with save/reload dedup, 20-unit interior-safe spacing, and dead-clone cleanup on cell reset).
- **Enemy spawn cap / cell** (`enemy-spawn-cap`): `10`, `20`, `35`, `50`, or `Unlimited` max extra enemy clones added per cell.
- **Enemy HP multiplier** (`enemy-hp-mult`): `0.5x`–`5x` scaling on non-player actor max health.
- **Enemy damage multiplier** (`enemy-damage-mult`): `0.5x`–`5x` scaling on damage dealt to the player (stacks with any difficulty preset).
- **Headshot damage multiplier** (`headshot-damage-mult`): `0.5x`–`5x` scaling on headshot damage dealt to non-player actors.

### Gameplay → Realistic Gunplay
- **Sub-tick mouse aim** (`sofia-subtick-aim`): Compensates for half-frame mouse flick quantization when firing so fast flick shots land where you clicked instead of overshooting.
- **Realistic ballistics** (`sofia-realistic-ballistics`, `ballistics-gravity-mult`, `ballistics-drag`): Replaces hitscan ballistic rounds with physical projectiles featuring caliber muzzle velocities, gravity drop (`0.5x`–`2.0x`), sight zeroing, quadratic aerodynamic drag, and optional `Config/PBB/*.ini` overrides.
- **Realistic spread & recoil bloom** (`sofia-realistic-spread`, `spread-bloom-cap`, `spread-settle-time`): Tight ADS first-shot precision with sustained-fire bloom, movement/crouch, Strength requirement, crippled arm, and weapon condition modifiers.
- **Armor & body over-penetration** (`sofia-overpenetration`, `overpen-max-targets`): Kinetic/DT/body-resistance pass-through with damage & velocity decay, exit deflection, Hollow Point non-penetration, and double-hit prevention.

### Gameplay → Sofia Stealth
- **Stealth difficulty** (`sofia-stealth-difficulty`, `sofia-stealth-sight-mult`, `sofia-stealth-hear-mult`, `sofia-stealth-spot-mult`): Preset (`Vanilla` default, `Forgiving`, `Tactical`, `Hardcore`, or `Custom`) plus individual multipliers for NPC sight distance, hearing distance, and spot speed.
- **Bush & foliage concealment** (`sofia-stealth-bush-conceal`): Crouching inside bushes or foliage (with Pip-Boy light off) reduces your effective light level by `70%`, lowering the `LIGHT` meter and making you harder to spot.
- **Detection indicators above heads** (`sofia-stealth-indicators`, `sofia-stealth-indicator-range`): Overhead filling suspicion bars and `?` / `!` icons above visible NPCs, with configurable range (`Perception` or fixed distance).
- **Directional detection ring** (`sofia-stealth-dir-ring`): Ubisoft-style directional detection ring around the crosshair pointing toward NPCs spotting you (shifting white → amber → red).
- **Impact / distraction lures** (`sofia-stealth-lures`): Shooting walls or surfaces draws the nearest unaware guard toward the impact point (radius scaled by weapon/projectile energy) instead of your position.
- **Peripheral vision & darkness stealth** (`sofia-stealth-vision`, `sofia-stealth-fov`, `sofia-stealth-detection-time`): Non-linear peripheral vision cone (`75°`–`130°`), darkness/crouch/motion sight scaling, and configurable base detection time (`0.4s`–`2.5s`).
- **Action suspicion multipliers** (`sofia-stealth-actions`): Drawn weapons (`1.75x`), dragging bodies (`2.5x`), and recent shots (`3.0x`) speed up NPC detection.
- **Wall-attenuated hearing & sound error** (`sofia-stealth-hearing`): Walls muffle sound (`0.4x`), faint sounds trigger a glance instead of full alert, and distant sounds have location error.
- **Silent crouch footsteps** (`sofia-stealth-silent-crouch`): Crouching silences movement footsteps; only fast movement/sprinting is audible.
- **Smart search & single-responder noise** (`sofia-stealth-smart-search`): NPCs predict lost-target movement along velocity, search outward in sectors, and send only 1 guard for low-priority noises.
- **Corpse discovery alerts** (`sofia-stealth-body-discovery`): Guards spotting a dead comrade enter heightened search/alert mode.

### Gameplay → Sofia AI Suite
- **AI skill difficulty** (`ai-skill-difficulty`): `Very Easy`–`Very Hard` scales NPC weapon skill for shot spread and melee attack chances, without changing damage.
- **Tactical enemy approach** (`tactical-ai-approach`): Ranged fighters use spread-out flank approaches, including beyond weapon range.
- **Distance LOD** (`sofia-ai-lod`): `Off`, `Balanced`, `Aggressive` — throttles expensive cover/bound/wall-step searches for distant fighters while keeping animations and shooting smooth.
- **Think budget / frame** (`sofia-ai-budget`): `Unlimited`, `8`, `16`, `32` — caps expensive navmesh/raycast tactical searches per frame for smooth frame times in large battles.
- **Sight ray budget** (`sofia-sight-budget`): `256`, `512`, `1024` — configurable line-of-sight physics raycast budget per detection round.
- **Tactical cover reload** (`sofia-cover-reload`): NPCs reload early (`< 35%` mag) while tucked behind cover or out of sight instead of peeking empty.
- **Bullet suppression & pinning** (`sofia-suppression`): Incoming fire, hits, and near-miss cover impacts build a decaying `0–100` suppression meter that forces peeking enemies back into cover, pins them longer, and widens aim spread.
- **Unseen-sniper scatter** (`sofia-sniper-scatter`): Sneak/distant kills alert nearby comrades to avoid the corpse killzone and scramble into cover facing the estimated shot lane (`±20°` uncertainty).
- **Sight-occluded flanking** (`sofia-occluded-flank`): Flankers evaluate multiple candidate angles and prefer positions hidden from the player's line of sight.
- **Adapt to player playstyle** (`sofia-playstyle-adapt`): Rolling dossier (`sniper`, `stealth`, `rusher`, `explosive`) — enemies spread wider vs snipers/explosives and kite further back vs melee/shotgun rushers.
- **Humanized marksmanship** (`sofia-human-aim`): Post-sprint aim settle (`0.6s`), lateral sprint evasion tracking lag, and darkness accuracy penalty (unless your Pip-Boy light is on!).
- **Gunfire echo & reinforcements** (`sofia-battle-echo`): Unsilenced gunfire echoes down vaults/camps so nearby idle allies come investigate, while silenced/suppressed shots stay quiet.
- **Predictive launchers & ally safety** (`sofia-smart-launchers`): Explosive weapons lead moving targets, aim near feet for splash damage, and hold fire if a charging melee ally would run into the blast.
- **Anti-camper flush grenades** (`sofia-flush-grenades`): Armed human NPCs carrying grenades check ceiling headroom and lob flush grenades when you camp behind cover out of sight (`>= 4s`).
- **Suppressive cover prefire** (`sofia-cover-prefire`): Gunners keep firing suppressive bursts at your last-seen cover edge for `~2.5s` after you duck out of sight.
- **Squad-cohesive retreat & last stand** (`sofia-smart-retreat`): Wounded enemies fall back toward living squadmates (70% away / 30% toward allies) and snap into a cornered Last Stand instead of cowering endlessly.
- **Doorway hold for backup** (`sofia-door-hold`): Lone gunmen approaching narrow doorways/chokepoints hold back briefly for nearby teammates to stack up instead of trickling in one-by-one.
- **Fireteam Pin & Push** (`sofia-fireteam-roles`): Automatic/rifle fighters extend suppressive `sofia-cover-prefire` while shotgun/melee squadmates exploit the suppression window to push angles.

### Gameplay → Sofia Controls
- **Sub-tick mouse aim** (`sofia-subtick-aim`): Compensates for half-frame mouse flick quantization when firing so fast flick shots land where you clicked.
- **Input buffering** (`sofia-input-buffer`): `Off`, `80 ms`, `120 ms` — buffers Jump, Reload, Fire, and Hotkeys (1–8) before animations/cooldowns end so inputs fire on the first valid frame.
- **Swapchain max latency** (`sofia-swapchain-latency`): `Auto`, `1 Frame`, `2 Frames`, `3 Frames` — caps in-flight GPU frames (`desired_maximum_frame_latency`, applies on next launch).

## Native Linux Build & Install

To compile release binaries tuned for your local CPU (`-C target-cpu=native`, 20-core Core Ultra 7 265K / 32GB RAM / RTX 4080 Super) using `nightly`, `sccache`, and `clang` + `mold` inside the `fedora` distrobox, and install them to `/var/mnt/nvme-game-1/nvfor/`:

```bash
./build-and-install.sh
```

## Discord Rich Presence

Desktop builds automatically publish live Rich Presence to Discord (when running locally):

- **Details:** `{name} • Lv. {level} • {hp}% HP • {weapon}` (or `In Menus` before a save is loaded)
- **State:** `{spot} ({wasteland})` — interior cell name, exterior cell name, or nearest map marker alongside the current worldspace (supports TTW worldspaces such as Mojave Wasteland and Capital Wasteland)
- **Timestamps:** elapsed session time

## Expanded Worldspace Maps (Nova Arizona, TTW, etc.)

Worldspace expansions that extend the Pip-Boy World Map (such as *Nova Arizona* or *TTW Fallout 3 Anniversary - DC*) work automatically:

- `world_map` falls back through earlier `WRLD` overrides in load order if a patch omits `ICON` or `MNAM`.
- Runtime `SetWorldspaceMapBounds` calls (e.g. from `NVSE/Plugins/Scripts/ln_*.txt`) are applied directly to the Pip-Boy World Map.
- **Note:** Disable any standalone world-map texture replacers so the expansion's `wasteland_nv_2048_no_map.dds` wins in the VFS.
