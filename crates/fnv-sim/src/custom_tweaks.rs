//! Runtime gameplay tweaks exposed in the pause menu and `NVForever.ini`:
//! - `cell-respawn-hours`: override `iHoursToRespawnCell` (0 = vanilla/plugin default)
//! - `enemy-spawn-mult`: multiply respawning actors when entering/resetting a cell (1 = vanilla)
//! - `enemy-hp-mult`: scale non-player actor max health (1.0 = vanilla)
//! - `enemy-damage-mult`: scale damage dealt to the player (1.0 = vanilla)

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

static CELL_RESPAWN_HOURS: AtomicU32 = AtomicU32::new(0); // f32 bits; 0.0 = default
static SHOP_RESTOCK_HOURS: AtomicU32 = AtomicU32::new(0); // f32 bits; 0.0 = default (Wed/Sun midnight)
static SHOP_CAPS_MULT: AtomicU32 = AtomicU32::new(1); // 1x..=10x merchant caps multiplier
static ALL_CELLS_RESET: AtomicBool = AtomicBool::new(false);
static ALL_LOOT_RESPAWNS: AtomicBool = AtomicBool::new(false);
static ENEMY_SPAWN_MULT: AtomicU32 = AtomicU32::new(1);
static ENEMY_SPAWN_CAP: AtomicU32 = AtomicU32::new(20); // 0 = Unlimited, else max extra clones/cell
static ENEMY_HP_MULT: AtomicU32 = AtomicU32::new(0x3f80_0000); // 1.0f32
static ENEMY_DAMAGE_MULT: AtomicU32 = AtomicU32::new(0x3f80_0000); // 1.0f32
static HEADSHOT_DAMAGE_MULT: AtomicU32 = AtomicU32::new(0x3f80_0000); // 1.0f32
// Sofia AI Suite — Phase 1: Performance (Distance LOD, Think Budget, Sight Ray Budget)
static SOFIA_AI_LOD: AtomicU32 = AtomicU32::new(1); // 0 = Off, 1 = Balanced, 2 = Aggressive
static SOFIA_SIM_LOD: AtomicU32 = AtomicU32::new(1); // 0 = Off, 1 = Balanced, 2 = Aggressive
static SOFIA_AI_BUDGET: AtomicU32 = AtomicU32::new(16); // 0 = Unlimited, else max heavy searches/frame
static SOFIA_SIGHT_BUDGET: AtomicU32 = AtomicU32::new(512); // 256 / 512 / 1024
// Sofia AI Suite — Phase 2: Firefight Realism (Tactical Cover Reload & Bullet Suppression)
static SOFIA_COVER_RELOAD: AtomicBool = AtomicBool::new(true);
static SOFIA_SUPPRESSION: AtomicBool = AtomicBool::new(true);
// Sofia AI Suite — Phases 3-5: Unseen-Sniper Scatter, Sight-Occluded Flanking, Playstyle Adaptation
static SOFIA_SNIPER_SCATTER: AtomicBool = AtomicBool::new(true);
static SOFIA_OCCLUDED_FLANK: AtomicBool = AtomicBool::new(true);
static SOFIA_PLAYSTYLE_ADAPT: AtomicBool = AtomicBool::new(true);
// Sofia AI Suite — Wave 2: Humanized Marksmanship, Gunfire Echo, Smart Launchers & Flush Grenades
static SOFIA_HUMAN_AIM: AtomicBool = AtomicBool::new(true);
static SOFIA_BATTLE_ECHO: AtomicBool = AtomicBool::new(true);
static SOFIA_SMART_LAUNCHERS: AtomicBool = AtomicBool::new(true);
static SOFIA_FLUSH_GRENADES: AtomicBool = AtomicBool::new(true);
static SOFIA_COVER_PREFIRE: AtomicBool = AtomicBool::new(true);
static SOFIA_FIRETEAM_ROLES: AtomicBool = AtomicBool::new(true);
static SOFIA_INPUT_BUFFER_MS: AtomicU32 = AtomicU32::new(80);
static SOFIA_SWAPCHAIN_LATENCY: AtomicU32 = AtomicU32::new(0);
static SOFIA_SMART_RETREAT: AtomicBool = AtomicBool::new(true);
static SOFIA_DOOR_HOLD: AtomicBool = AtomicBool::new(true);
static SOFIA_GROUP_LOOT: AtomicBool = AtomicBool::new(false);
static SOFIA_GROUP_LOOT_RANGE: AtomicU32 = AtomicU32::new(500);
static SOFIA_BULLET_TIME: AtomicBool = AtomicBool::new(false);
static SOFIA_BULLET_TIME_SPEED: AtomicU32 = AtomicU32::new(25); // percent (10..=50)
static SOFIA_BULLET_TIME_DRAIN: AtomicU32 = AtomicU32::new(20); // AP per real second (0 = Free)
static SOFIA_BULLET_TIME_KEY: AtomicU32 = AtomicU32::new(0); // 0=B, 1=Mouse 4, 2=Mouse 5, 3=Left Alt, 4=Caps Lock, 5=X, 6=C
static SOFIA_OBJECTIVE_MARKERS: AtomicBool = AtomicBool::new(false);
static SOFIA_AI_SKILL_DIFFICULTY: AtomicU32 = AtomicU32::new(2); // 0=Very Easy..4=Very Hard (2=Normal)
static SOFIA_TACTICAL_APPROACH: AtomicBool = AtomicBool::new(false);
static SOFIA_PLAYER_LIGHT: AtomicU32 = AtomicU32::new(0x42c8_0000); // 100.0f32
static SOFIA_PIP_LIGHT_ON: AtomicBool = AtomicBool::new(false);
static MULTIPLIED_CELLS: OnceLock<Mutex<HashSet<u32>>> = OnceLock::new();
static SOFIA_NEXT_TACTIC: OnceLock<Mutex<HashMap<u32, f32>>> = OnceLock::new();
static SOFIA_SUPPRESSION_MAP: OnceLock<Mutex<HashMap<u32, f32>>> = OnceLock::new();
static SOFIA_HAS_SUPPRESSION: AtomicBool = AtomicBool::new(false);
static SOFIA_HAS_FLEE_IMMUNE: AtomicBool = AtomicBool::new(false);
static SOFIA_HAS_DOOR_HOLDS: AtomicBool = AtomicBool::new(false);
static SOFIA_HAS_PIN_WINDOW: AtomicBool = AtomicBool::new(false);
static SOFIA_HAS_LAST_SEEN: AtomicBool = AtomicBool::new(false);
static SOFIA_NO_WORLD_BORDERS: AtomicBool = AtomicBool::new(false);

pub fn no_world_borders() -> bool {
    SOFIA_NO_WORLD_BORDERS.load(Ordering::Relaxed)
}
pub fn set_no_world_borders(on: bool) {
    SOFIA_NO_WORLD_BORDERS.store(on, Ordering::Relaxed);
}
static SOFIA_LAST_PRUNE_BITS: AtomicU32 = AtomicU32::new(0);
static SOFIA_REVIVING_COMPANION: AtomicU32 = AtomicU32::new(0);
static SOFIA_SNIPER_ALERTS: OnceLock<Mutex<Vec<SofiaSniperAlert>>> = OnceLock::new();
static SOFIA_PLAYSTYLE: OnceLock<Mutex<SofiaPlaystyle>> = OnceLock::new();
static SOFIA_NPC_MOVED_AT: OnceLock<Mutex<HashMap<u32, f32>>> = OnceLock::new();
static SOFIA_PLAYER_MOTION: OnceLock<Mutex<([f32; 3], [f32; 2], f32)>> = OnceLock::new();
static SOFIA_CAMP_WATCH: OnceLock<Mutex<([f32; 3], f32)>> = OnceLock::new();
static SOFIA_FLUSH_CD: OnceLock<Mutex<(f32, HashMap<u32, f32>)>> = OnceLock::new();
static SOFIA_LAST_SEEN: OnceLock<Mutex<HashMap<u32, (u32, [f32; 3], f32)>>> = OnceLock::new();
static SOFIA_FLEE_IMMUNE: OnceLock<Mutex<HashMap<u32, f32>>> = OnceLock::new();
static SOFIA_DOOR_HOLDS: OnceLock<Mutex<HashMap<u32, ([f32; 3], f32)>>> = OnceLock::new();

#[derive(Debug, Clone, Copy)]
pub struct SofiaSniperAlert {
    pub corpse: [f32; 3],
    pub threat_from: [f32; 3],
    pub expires_at: f32,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct SofiaPlaystyle {
    pub sniper: f32,
    pub stealth: f32,
    pub rusher: f32,
    pub explosive: f32,
}

pub fn cell_respawn_hours() -> Option<f32> {
    let v = f32::from_bits(CELL_RESPAWN_HOURS.load(Ordering::Relaxed));
    (v > 0.0).then_some(v)
}

pub fn set_cell_respawn_hours(hours: Option<f32>) {
    let v = hours.filter(|&h| h > 0.0).unwrap_or(0.0);
    CELL_RESPAWN_HOURS.store(v.to_bits(), Ordering::Relaxed);
}

pub fn shop_restock_hours() -> Option<f32> {
    let v = f32::from_bits(SHOP_RESTOCK_HOURS.load(Ordering::Relaxed));
    (v > 0.0).then_some(v)
}

pub fn set_shop_restock_hours(hours: Option<f32>) {
    let v = hours.filter(|&h| h > 0.0).unwrap_or(0.0);
    SHOP_RESTOCK_HOURS.store(v.to_bits(), Ordering::Relaxed);
}

pub fn shop_caps_mult() -> u32 {
    SHOP_CAPS_MULT.load(Ordering::Relaxed).clamp(1, 20)
}

pub fn set_shop_caps_mult(mult: u32) {
    SHOP_CAPS_MULT.store(mult.clamp(1, 20), Ordering::Relaxed);
}

static SHOP_STOCK_MULT: AtomicU32 = AtomicU32::new(1);

pub fn shop_stock_mult() -> u32 {
    SHOP_STOCK_MULT.load(Ordering::Relaxed).clamp(1, 20)
}

pub fn set_shop_stock_mult(mult: u32) {
    SHOP_STOCK_MULT.store(mult.clamp(1, 20), Ordering::Relaxed);
}

/// Max humanoid companions (`1` = vanilla, `0` = Unlimited).
static MAX_HUMANOID_COMPANIONS: AtomicU32 = AtomicU32::new(1);
/// Max pet/non-humanoid companions like ED-E & Rex (`1` = vanilla, `0` = Unlimited).
static MAX_PET_COMPANIONS: AtomicU32 = AtomicU32::new(1);

pub fn max_humanoid_companions() -> u32 {
    MAX_HUMANOID_COMPANIONS.load(Ordering::Relaxed)
}

pub fn set_max_humanoid_companions(max: u32) {
    MAX_HUMANOID_COMPANIONS.store(max, Ordering::Relaxed);
}

pub fn max_pet_companions() -> u32 {
    MAX_PET_COMPANIONS.load(Ordering::Relaxed)
}

pub fn set_max_pet_companions(max: u32) {
    MAX_PET_COMPANIONS.store(max, Ordering::Relaxed);
}

static COMPANION_REVIVE: AtomicBool = AtomicBool::new(false);

pub fn companion_revive() -> bool {
    COMPANION_REVIVE.load(Ordering::Relaxed)
}

pub fn set_companion_revive(on: bool) {
    COMPANION_REVIVE.store(on, Ordering::Relaxed);
}

pub fn all_cells_reset() -> bool {
    ALL_CELLS_RESET.load(Ordering::Relaxed)
}

pub fn set_all_cells_reset(on: bool) {
    ALL_CELLS_RESET.store(on, Ordering::Relaxed);
}

static RESPAWN_QUEST_NPCS: AtomicBool = AtomicBool::new(false);

pub fn respawn_quest_npcs() -> bool {
    RESPAWN_QUEST_NPCS.load(Ordering::Relaxed)
}

pub fn set_respawn_quest_npcs(on: bool) {
    RESPAWN_QUEST_NPCS.store(on, Ordering::Relaxed);
}

static KILL_RIVAL_REP: AtomicBool = AtomicBool::new(false);
static KILL_RIVAL_REP_AMOUNT: AtomicU32 = AtomicU32::new(0.5f32.to_bits());

pub fn kill_rival_rep() -> bool {
    KILL_RIVAL_REP.load(Ordering::Relaxed)
}

pub fn set_kill_rival_rep(on: bool) {
    KILL_RIVAL_REP.store(on, Ordering::Relaxed);
}

pub fn kill_rival_rep_amount() -> f64 {
    f32::from_bits(KILL_RIVAL_REP_AMOUNT.load(Ordering::Relaxed)) as f64
}

pub fn set_kill_rival_rep_amount(val: f32) {
    KILL_RIVAL_REP_AMOUNT.store(val.clamp(0.1, 100.0).to_bits(), Ordering::Relaxed);
}

#[derive(Default)]
struct ItemMarks {
    path: Option<std::path::PathBuf>,
    trash: HashSet<u32>,
    auto_loot: HashSet<u32>,
    auto_buy: HashSet<u32>,
    auto_repair: HashSet<u32>,
}

static TRASH_AUTO_SELL: AtomicBool = AtomicBool::new(false);
static AUTO_LOOT: AtomicBool = AtomicBool::new(false);
static AUTO_BUY: AtomicBool = AtomicBool::new(false);
static AUTO_REPAIR: AtomicBool = AtomicBool::new(false);
static ITEM_MARKS: OnceLock<Mutex<ItemMarks>> = OnceLock::new();

fn item_marks() -> std::sync::MutexGuard<'static, ItemMarks> {
    ITEM_MARKS.get_or_init(|| Mutex::new(ItemMarks::default())).lock().unwrap_or_else(|e| e.into_inner())
}

fn parse_hex_ids(val: &str, out: &mut HashSet<u32>) {
    out.clear();
    for tok in val.split(',') {
        let t = tok.trim().trim_start_matches("0x").trim_start_matches("0X");
        if let Ok(id) = u32::from_str_radix(t, 16) {
            out.insert(id);
        }
    }
}

fn format_hex_ids(set: &HashSet<u32>) -> String {
    let mut ids: Vec<u32> = set.iter().copied().collect();
    ids.sort_unstable();
    ids.into_iter().map(|id| format!("{id:08X}")).collect::<Vec<_>>().join(",")
}

/// Bind `sofia-item-marks.ini` for persistent `[TRASH]`, `[AUTO]`, `[BUY]`, and `[REPAIR]`
/// item marks, and load any previously saved marks from disk.
pub fn init_item_marks_path(path: std::path::PathBuf) {
    let mut m = item_marks();
    if let Ok(text) = std::fs::read_to_string(&path) {
        for line in text.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            match k.trim() {
                "trash" => parse_hex_ids(v, &mut m.trash),
                "auto_loot" => parse_hex_ids(v, &mut m.auto_loot),
                "auto_buy" => parse_hex_ids(v, &mut m.auto_buy),
                "auto_repair" => parse_hex_ids(v, &mut m.auto_repair),
                _ => {}
            }
        }
    }
    m.path = Some(path);
}

fn save_item_marks_locked(m: &ItemMarks) {
    let Some(path) = m.path.as_deref() else { return };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let body = format!(
        "trash={}\nauto_loot={}\nauto_buy={}\nauto_repair={}\n",
        format_hex_ids(&m.trash),
        format_hex_ids(&m.auto_loot),
        format_hex_ids(&m.auto_buy),
        format_hex_ids(&m.auto_repair),
    );
    let _ = std::fs::write(path, body);
}

/// Return `(trash, auto_loot, auto_buy, auto_repair)` for `form_id` in a single lock
/// (short-circuiting without locking when all four toggles are Off).
pub fn item_mark_flags(form_id: u32) -> (bool, bool, bool, bool) {
    let (t, l, b, r) = (trash_auto_sell(), auto_loot(), auto_buy(), auto_repair());
    if !(t || l || b || r) {
        return (false, false, false, false);
    }
    let Some(m) = ITEM_MARKS.get().and_then(|m| m.lock().ok()) else {
        return (false, false, false, false);
    };
    (
        t && m.trash.contains(&form_id),
        l && m.auto_loot.contains(&form_id),
        b && m.auto_buy.contains(&form_id),
        r && m.auto_repair.contains(&form_id),
    )
}

pub fn trash_auto_sell() -> bool {
    TRASH_AUTO_SELL.load(Ordering::Relaxed)
}

pub fn set_trash_auto_sell(on: bool) {
    TRASH_AUTO_SELL.store(on, Ordering::Relaxed);
}

pub fn toggle_trash_item(form_id: u32) -> bool {
    let mut m = item_marks();
    let marked = if m.trash.remove(&form_id) { false } else { m.trash.insert(form_id); true };
    save_item_marks_locked(&m);
    marked
}

pub fn is_trash_item(form_id: u32) -> bool {
    ITEM_MARKS.get().and_then(|m| m.lock().ok()).is_some_and(|m| m.trash.contains(&form_id))
}

pub fn auto_loot() -> bool {
    AUTO_LOOT.load(Ordering::Relaxed)
}

pub fn set_auto_loot(on: bool) {
    AUTO_LOOT.store(on, Ordering::Relaxed);
}

pub fn toggle_auto_loot_item(form_id: u32) -> bool {
    let mut m = item_marks();
    let marked = if m.auto_loot.remove(&form_id) { false } else { m.auto_loot.insert(form_id); true };
    save_item_marks_locked(&m);
    marked
}

pub fn is_auto_loot_item(form_id: u32) -> bool {
    ITEM_MARKS.get().and_then(|m| m.lock().ok()).is_some_and(|m| m.auto_loot.contains(&form_id))
}

pub fn auto_buy() -> bool {
    AUTO_BUY.load(Ordering::Relaxed)
}

pub fn set_auto_buy(on: bool) {
    AUTO_BUY.store(on, Ordering::Relaxed);
}

pub fn toggle_auto_buy_item(form_id: u32) -> bool {
    let mut m = item_marks();
    let marked = if m.auto_buy.remove(&form_id) { false } else { m.auto_buy.insert(form_id); true };
    save_item_marks_locked(&m);
    marked
}

pub fn is_auto_buy_item(form_id: u32) -> bool {
    ITEM_MARKS.get().and_then(|m| m.lock().ok()).is_some_and(|m| m.auto_buy.contains(&form_id))
}

pub fn auto_repair() -> bool {
    AUTO_REPAIR.load(Ordering::Relaxed)
}

pub fn set_auto_repair(on: bool) {
    AUTO_REPAIR.store(on, Ordering::Relaxed);
}

pub fn toggle_auto_repair_item(form_id: u32) -> bool {
    let mut m = item_marks();
    let marked = if m.auto_repair.remove(&form_id) { false } else { m.auto_repair.insert(form_id); true };
    save_item_marks_locked(&m);
    marked
}

pub fn is_auto_repair_item(form_id: u32) -> bool {
    ITEM_MARKS.get().and_then(|m| m.lock().ok()).is_some_and(|m| m.auto_repair.contains(&form_id))
}

static RETROACTIVE_EXPLORER: AtomicBool = AtomicBool::new(false);

pub fn retroactive_explorer() -> bool {
    RETROACTIVE_EXPLORER.load(Ordering::Relaxed)
}

pub fn set_retroactive_explorer(on: bool) {
    RETROACTIVE_EXPLORER.store(on, Ordering::Relaxed);
}

pub fn all_loot_respawns() -> bool {
    ALL_LOOT_RESPAWNS.load(Ordering::Relaxed)
}

pub fn set_all_loot_respawns(on: bool) {
    ALL_LOOT_RESPAWNS.store(on, Ordering::Relaxed);
}

pub fn enemy_spawn_mult() -> u32 {
    ENEMY_SPAWN_MULT.load(Ordering::Relaxed).clamp(1, 10)
}

pub fn set_enemy_spawn_mult(mult: u32) {
    ENEMY_SPAWN_MULT.store(mult.clamp(1, 10), Ordering::Relaxed);
}

pub fn enemy_spawn_cap() -> u32 {
    ENEMY_SPAWN_CAP.load(Ordering::Relaxed)
}

pub fn set_enemy_spawn_cap(cap: u32) {
    ENEMY_SPAWN_CAP.store(cap, Ordering::Relaxed);
}

pub fn enemy_hp_mult() -> f64 {
    f32::from_bits(ENEMY_HP_MULT.load(Ordering::Relaxed)).clamp(0.1, 20.0) as f64
}

pub fn set_enemy_hp_mult(mult: f32) {
    ENEMY_HP_MULT.store(mult.clamp(0.1, 20.0).to_bits(), Ordering::Relaxed);
}

pub fn enemy_damage_mult() -> f64 {
    f32::from_bits(ENEMY_DAMAGE_MULT.load(Ordering::Relaxed)).clamp(0.1, 20.0) as f64
}

pub fn set_enemy_damage_mult(mult: f32) {
    ENEMY_DAMAGE_MULT.store(mult.clamp(0.1, 20.0).to_bits(), Ordering::Relaxed);
}

pub fn headshot_damage_mult() -> f64 {
    f32::from_bits(HEADSHOT_DAMAGE_MULT.load(Ordering::Relaxed)).clamp(0.1, 20.0) as f64
}

pub fn set_headshot_damage_mult(mult: f32) {
    HEADSHOT_DAMAGE_MULT.store(mult.clamp(0.1, 20.0).to_bits(), Ordering::Relaxed);
}

/// Mark `cell_id` as multiplied for the current visit. Returns `true` if it was not yet marked.
pub fn mark_cell_multiplied(cell_id: u32) -> bool {
    MULTIPLIED_CELLS
        .get_or_init(|| Mutex::new(HashSet::new()))
        .lock()
        .map(|mut s| s.insert(cell_id))
        .unwrap_or(false)
}

/// Clear `cell_id` when a cell resets so its respawned enemies can be multiplied again.
pub fn clear_cell_multiplied(cell_id: u32) {
    if let Some(m) = MULTIPLIED_CELLS.get() {
        if let Ok(mut s) = m.lock() {
            s.remove(&cell_id);
        }
    }
}

/// Sofia AI Suite — Distance LOD mode: 0 = Off, 1 = Balanced, 2 = Aggressive.
pub fn sofia_ai_lod() -> u32 {
    SOFIA_AI_LOD.load(Ordering::Relaxed).min(2)
}

pub fn set_sofia_ai_lod(mode: u32) {
    SOFIA_AI_LOD.store(mode.min(2), Ordering::Relaxed);
}

/// Sofia AI Suite — simulation and animation LOD mode: 0 = Off, 1 = Balanced, 2 = Aggressive.
pub fn sofia_sim_lod() -> u32 {
    SOFIA_SIM_LOD.load(Ordering::Relaxed).min(2)
}

pub fn set_sofia_sim_lod(mode: u32) {
    SOFIA_SIM_LOD.store(mode.min(2), Ordering::Relaxed);
}

/// Sofia AI Suite — Max heavy tactical searches per frame (0 = Unlimited).
pub fn sofia_ai_budget() -> usize {
    SOFIA_AI_BUDGET.load(Ordering::Relaxed) as usize
}

pub fn set_sofia_ai_budget(budget: u32) {
    SOFIA_AI_BUDGET.store(budget, Ordering::Relaxed);
}

/// Sofia AI Suite — Sight raycast budget per detection measurement.
pub fn sofia_sight_budget() -> usize {
    SOFIA_SIGHT_BUDGET.load(Ordering::Relaxed).clamp(64, 4096) as usize
}

pub fn set_sofia_sight_budget(budget: u32) {
    SOFIA_SIGHT_BUDGET.store(budget.clamp(64, 4096), Ordering::Relaxed);
}

/// Returns `true` if `actor_id` is allowed to run an expensive tactical search (cover,
/// bound, wall-step raycast) on this frame under the active Sofia AI LOD and budget.
pub fn sofia_allow_heavy_tactic(actor_id: u32, clock: f32, dist_to_player: f32, used_this_frame: &mut usize) -> bool {
    let budget = sofia_ai_budget();
    if budget > 0 && *used_this_frame >= budget {
        return false;
    }
    let lod = sofia_ai_lod();
    if lod > 0 {
        let interval = if dist_to_player < 1500.0 {
            0.0
        } else if dist_to_player < 3500.0 {
            if lod == 2 { 0.15 } else { 0.08 }
        } else if lod == 2 {
            0.40
        } else {
            0.20
        };
        if interval > 0.0 {
            let map = SOFIA_NEXT_TACTIC.get_or_init(|| Mutex::new(HashMap::new()));
            if let Ok(mut guard) = map.lock() {
                if guard.len() > 2048 {
                    guard.retain(|_, &mut next| next > clock);
                }
                if let Some(&next) = guard.get(&actor_id) {
                    if clock < next {
                        return false;
                    }
                }
                guard.insert(actor_id, clock + interval);
            }
        }
    }
    *used_this_frame += 1;
    true
}

/// Sofia AI Suite — Phase 2: Tactical Cover Reload toggle.
pub fn sofia_cover_reload() -> bool {
    SOFIA_COVER_RELOAD.load(Ordering::Relaxed)
}

pub fn set_sofia_cover_reload(on: bool) {
    SOFIA_COVER_RELOAD.store(on, Ordering::Relaxed);
}

/// Sofia AI Suite — Phase 2: Bullet Suppression & Pinning toggle.
pub fn sofia_suppression() -> bool {
    SOFIA_SUPPRESSION.load(Ordering::Relaxed)
}

pub fn set_sofia_suppression(on: bool) {
    SOFIA_SUPPRESSION.store(on, Ordering::Relaxed);
    if !on {
        if let Some(map) = SOFIA_SUPPRESSION_MAP.get() {
            if let Ok(mut suppression) = map.lock() {
                suppression.clear();
            }
        }
        SOFIA_HAS_SUPPRESSION.store(false, Ordering::Relaxed);
    }
}

/// Add suppression (0..=100) to `actor_id` from hits or incoming fire.
pub fn sofia_add_suppression(actor_id: u32, amount: f32) {
    if !sofia_suppression() || amount <= 0.0 {
        return;
    }
    let map = SOFIA_SUPPRESSION_MAP.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut guard) = map.lock() {
        let entry = guard.entry(actor_id).or_insert(0.0);
        *entry = (*entry + amount).min(100.0);
        SOFIA_HAS_SUPPRESSION.store(true, Ordering::Relaxed);
    }
}

/// Decay `actor_id`'s suppression by `dt` seconds and return its current level (0..=100).
pub fn sofia_tick_suppression(actor_id: u32, dt: f32) -> f32 {
    if !sofia_suppression() || !SOFIA_HAS_SUPPRESSION.load(Ordering::Relaxed) {
        return 0.0;
    }
    let Some(map) = SOFIA_SUPPRESSION_MAP.get() else {
        return 0.0;
    };
    if let Ok(mut guard) = map.lock() {
        if let Some(val) = guard.get_mut(&actor_id) {
            *val = (*val - 15.0 * dt).max(0.0);
            let cur = *val;
            if cur <= 0.0 {
                guard.remove(&actor_id);
                if guard.is_empty() {
                    SOFIA_HAS_SUPPRESSION.store(false, Ordering::Relaxed);
                }
            }
            return cur;
        }
    }
    0.0
}

/// Decay every suppression entry once for the frame, including actors not currently
/// evaluating a cover tactic.
pub fn sofia_decay_suppression(dt: f32) {
    if !sofia_suppression() || !SOFIA_HAS_SUPPRESSION.load(Ordering::Relaxed) || dt <= 0.0 {
        return;
    }
    let Some(map) = SOFIA_SUPPRESSION_MAP.get() else {
        return;
    };
    if let Ok(mut guard) = map.lock() {
        guard.retain(|_, value| {
            *value = (*value - 15.0 * dt).max(0.0);
            *value > 0.0
        });
        SOFIA_HAS_SUPPRESSION.store(!guard.is_empty(), Ordering::Relaxed);
    }
}

/// Read `actor_id`'s current suppression level (0..=100).
pub fn sofia_suppression_of(actor_id: u32) -> f32 {
    if !sofia_suppression() || !SOFIA_HAS_SUPPRESSION.load(Ordering::Relaxed) {
        return 0.0;
    }
    SOFIA_SUPPRESSION_MAP
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|g| g.get(&actor_id).copied())
        .unwrap_or(0.0)
}

/// Periodically prune expired per-NPC entries from the global Sofia AI tables
/// (runs at most once every 30s of game clock).
pub fn sofia_prune_stale(clock: f32) {
    let last = f32::from_bits(SOFIA_LAST_PRUNE_BITS.load(Ordering::Relaxed));
    if (clock - last).abs() < 30.0 {
        return;
    }
    SOFIA_LAST_PRUNE_BITS.store(clock.to_bits(), Ordering::Relaxed);
    if let Some(m) = SOFIA_NEXT_TACTIC.get() {
        if let Ok(mut g) = m.lock() {
            g.retain(|_, &mut next| next > clock);
        }
    }
    if let Some(m) = SOFIA_NPC_MOVED_AT.get() {
        if let Ok(mut g) = m.lock() {
            g.retain(|_, &mut t| (clock - t) < 60.0);
        }
    }
    if let Some(m) = SOFIA_FLUSH_CD.get() {
        if let Ok(mut g) = m.lock() {
            g.1.retain(|_, &mut next| next > clock);
        }
    }
    if let Some(m) = SOFIA_LAST_SEEN.get() {
        if let Ok(mut g) = m.lock() {
            g.retain(|_, &mut (_, _, t)| (clock - t) < 60.0);
            SOFIA_HAS_LAST_SEEN.store(!g.is_empty(), Ordering::Relaxed);
        }
    }
    if let Some(m) = SOFIA_PIN_WINDOW.get() {
        if let Ok(mut g) = m.lock() {
            g.retain(|_, &mut until| clock < until);
            SOFIA_HAS_PIN_WINDOW.store(!g.is_empty(), Ordering::Relaxed);
        }
    }
    if let Some(m) = SOFIA_FLEE_IMMUNE.get() {
        if let Ok(mut g) = m.lock() {
            g.retain(|_, &mut until| until > clock);
        }
    }
    if let Some(m) = SOFIA_DOOR_HOLDS.get() {
        if let Ok(mut g) = m.lock() {
            g.retain(|_, &mut (_, until)| until > clock);
        }
    }
}

/// Track the FormId of the companion currently reviving the downed player (0 = none).
pub fn sofia_set_reviving_companion(actor_id: u32) {
    SOFIA_REVIVING_COMPANION.store(actor_id, Ordering::Relaxed);
}

pub fn sofia_reviving_companion() -> u32 {
    SOFIA_REVIVING_COMPANION.load(Ordering::Relaxed)
}

/// Sofia AI Suite — Unseen-Sniper Scatter toggle.
pub fn sofia_sniper_scatter() -> bool {
    SOFIA_SNIPER_SCATTER.load(Ordering::Relaxed)
}

pub fn set_sofia_sniper_scatter(on: bool) {
    SOFIA_SNIPER_SCATTER.store(on, Ordering::Relaxed);
}

/// Sofia AI Suite — Sight-Occluded Flanking toggle.
pub fn sofia_occluded_flank() -> bool {
    SOFIA_OCCLUDED_FLANK.load(Ordering::Relaxed)
}

pub fn set_sofia_occluded_flank(on: bool) {
    SOFIA_OCCLUDED_FLANK.store(on, Ordering::Relaxed);
}

/// Sofia AI Suite — Playstyle Adaptation Dossier toggle.
pub fn sofia_playstyle_adapt() -> bool {
    SOFIA_PLAYSTYLE_ADAPT.load(Ordering::Relaxed)
}

pub fn set_sofia_playstyle_adapt(on: bool) {
    SOFIA_PLAYSTYLE_ADAPT.store(on, Ordering::Relaxed);
}

static SOFIA_HAS_SNIPER_ALERTS: AtomicBool = AtomicBool::new(false);

/// Record an unseen/distant sniper kill so nearby comrades scatter to cover facing the
/// estimated threat vector (±20° angular uncertainty) and avoid the corpse killzone.
pub fn sofia_record_sniper_kill(corpse: [f32; 3], shooter: [f32; 3], seed: u32) {
    if !sofia_sniper_scatter() {
        return;
    }
    let dx = shooter[0] - corpse[0];
    let dy = shooter[1] - corpse[1];
    let dist = dx.hypot(dy).max(1.0);
    // Deterministic ±20° angular uncertainty from seed.
    let frac = ((seed.wrapping_mul(2654435761) >> 16) as f32 / 65535.0) * 2.0 - 1.0;
    let jitter = frac * 20.0_f32.to_radians();
    let base_ang = dy.atan2(dx) + jitter;
    let est_dist = dist.clamp(600.0, 2400.0);
    let threat_from = [
        corpse[0] + base_ang.cos() * est_dist,
        corpse[1] + base_ang.sin() * est_dist,
        shooter[2],
    ];
    let list = SOFIA_SNIPER_ALERTS.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut guard) = list.lock() {
        if guard.len() >= 32 {
            guard.remove(0);
        }
        guard.push(SofiaSniperAlert { corpse, threat_from, expires_at: 18.0 });
        SOFIA_HAS_SNIPER_ALERTS.store(true, Ordering::Relaxed);
    }
}

/// Tick active sniper alerts once per frame.
pub fn sofia_tick_sniper_alerts(dt: f32) {
    if !sofia_sniper_scatter() || !SOFIA_HAS_SNIPER_ALERTS.load(Ordering::Relaxed) {
        return;
    }
    let Some(list) = SOFIA_SNIPER_ALERTS.get() else {
        SOFIA_HAS_SNIPER_ALERTS.store(false, Ordering::Relaxed);
        return;
    };
    if let Ok(mut guard) = list.lock() {
        for a in guard.iter_mut() {
            a.expires_at -= dt;
        }
        guard.retain(|a| a.expires_at > 0.0);
        SOFIA_HAS_SNIPER_ALERTS.store(!guard.is_empty(), Ordering::Relaxed);
    }
}

/// Return the nearest active sniper alert within 1200 units of `pos` (lock-free fast-path when none).
pub fn sofia_nearby_sniper_alert(pos: [f32; 3]) -> Option<SofiaSniperAlert> {
    if !sofia_sniper_scatter() || !SOFIA_HAS_SNIPER_ALERTS.load(Ordering::Relaxed) {
        return None;
    }
    let list = SOFIA_SNIPER_ALERTS.get()?;
    let guard = list.lock().ok()?;
    guard
        .iter()
        .copied()
        .filter(|a| (a.corpse[0] - pos[0]).hypot(a.corpse[1] - pos[1]) < 1200.0)
        .min_by(|a, b| {
            let da = (a.corpse[0] - pos[0]).hypot(a.corpse[1] - pos[1]);
            let db = (b.corpse[0] - pos[0]).hypot(b.corpse[1] - pos[1]);
            da.total_cmp(&db)
        })
}

/// Update the rolling player playstyle dossier from a player combat hit.
pub fn sofia_record_playstyle_hit(dist: f32, sneak: bool, explosion: bool) {
    if !sofia_playstyle_adapt() {
        return;
    }
    let m = SOFIA_PLAYSTYLE.get_or_init(|| Mutex::new(SofiaPlaystyle::default()));
    if let Ok(mut p) = m.lock() {
        // Gentle decay on each new evidence sample so recent tactics dominate.
        p.sniper *= 0.94;
        p.stealth *= 0.94;
        p.rusher *= 0.94;
        p.explosive *= 0.94;
        if sneak {
            p.stealth = (p.stealth + 0.30).min(1.0);
            p.rusher *= 0.80;
        }
        if dist > 1100.0 {
            p.sniper = (p.sniper + 0.28).min(1.0);
            p.rusher *= 0.82;
        } else if dist < 350.0 {
            p.rusher = (p.rusher + 0.28).min(1.0);
            p.sniper *= 0.82;
        }
        if explosion {
            p.explosive = (p.explosive + 0.35).min(1.0);
        }
    }
}

/// Read the current rolling player playstyle dossier scores (0.0..=1.0).
pub fn sofia_playstyle_scores() -> SofiaPlaystyle {
    if !sofia_playstyle_adapt() {
        return SofiaPlaystyle::default();
    }
    SOFIA_PLAYSTYLE
        .get()
        .and_then(|m| m.lock().ok())
        .map(|g| *g)
        .unwrap_or_default()
}

/// Sofia AI Suite — Humanized Marksmanship toggle.
pub fn sofia_human_aim() -> bool {
    SOFIA_HUMAN_AIM.load(Ordering::Relaxed)
}

pub fn set_sofia_human_aim(on: bool) {
    SOFIA_HUMAN_AIM.store(on, Ordering::Relaxed);
}

/// Published by `detection.rs` each measurement round: player's illumination (0..=100)
/// and whether their Pip-Boy light / flashlight is switched on.
pub fn set_sofia_player_light(light: f32, pip_on: bool) {
    SOFIA_PLAYER_LIGHT.store(light.clamp(0.0, 100.0).to_bits(), Ordering::Relaxed);
    SOFIA_PIP_LIGHT_ON.store(pip_on, Ordering::Relaxed);
}

/// Update horizontal player velocity from frame-to-frame feet movement.
pub fn sofia_update_player_motion(feet: [f32; 3], clock: f32) -> [f32; 2] {
    let m = SOFIA_PLAYER_MOTION.get_or_init(|| Mutex::new((feet, [0.0, 0.0], clock)));
    let Ok(mut g) = m.lock() else {
        return [0.0, 0.0];
    };
    let dt = clock - g.2;
    if dt > 0.001 && dt < 0.5 {
        let vx = (feet[0] - g.0[0]) / dt;
        let vy = (feet[1] - g.0[1]) / dt;
        // Smooth velocity slightly and ignore teleports (> 2000 u/s).
        if vx.hypot(vy) < 2000.0 {
            g.1 = [g.1[0] * 0.5 + vx * 0.5, g.1[1] * 0.5 + vy * 0.5];
        } else {
            g.1 = [0.0, 0.0];
        }
        g.0 = feet;
        g.2 = clock;
    } else if dt >= 0.5 {
        g.0 = feet;
        g.1 = [0.0, 0.0];
        g.2 = clock;
    }
    g.1
}

/// Record when `actor_id` was moving (> 40 u/s) so post-sprint aim settle can decay after stopping.
pub fn sofia_note_npc_speed(actor_id: u32, speed: f32, clock: f32) {
    if !sofia_human_aim() || speed <= 40.0 {
        return;
    }
    let m = SOFIA_NPC_MOVED_AT.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut g) = m.lock() {
        if g.len() > 2048 {
            g.retain(|_, &mut t| clock - t < 5.0);
        }
        g.insert(actor_id, clock);
    }
}

/// Compute additional NPC spread cone degrees (or beacon reduction) under `sofia-human-aim`:
/// 1. Post-sprint aim settle (0.6s settle window after NPC stops running: up to +2.4°)
/// 2. Lateral sprint evasion (perpendicular player velocity relative to line of fire: up to +3.0°)
/// 3. Darkness vs. Pip-Boy light (up to +3.5° in darkness when light is off; -0.5° beacon when Pip-Boy light is on!)
pub fn sofia_human_aim_bloom(
    shooter_id: u32,
    shooter_speed: f32,
    shooter_pos: [f32; 3],
    target_is_player: bool,
    target_pos: [f32; 3],
    player_vel: [f32; 2],
    clock: f32,
) -> f32 {
    if !sofia_human_aim() {
        return 0.0;
    }
    let mut bloom = 0.0_f32;

    // 1. Post-sprint aim settle (0.6s after stopping).
    if shooter_speed <= 40.0 {
        if let Some(last_moved) = SOFIA_NPC_MOVED_AT
            .get()
            .and_then(|m| m.lock().ok())
            .and_then(|g| g.get(&shooter_id).copied())
        {
            let since = (clock - last_moved).max(0.0);
            if since < 0.6 {
                bloom += (1.0 - since / 0.6) * 2.4;
            }
        }
    }

    if target_is_player {
        let dx = target_pos[0] - shooter_pos[0];
        let dy = target_pos[1] - shooter_pos[1];
        let dist = dx.hypot(dy).max(1.0);
        // Unit perpendicular vector in XY plane.
        let px = -dy / dist;
        let py = dx / dist;
        // 2. Lateral sprint evasion: perpendicular speed component (full bonus around ~280 u/s).
        let lateral_speed = (player_vel[0] * px + player_vel[1] * py).abs();
        let evade_frac = ((lateral_speed - 60.0).max(0.0) / 240.0).clamp(0.0, 1.0);
        bloom += evade_frac * 3.0;

        // 3. Darkness vs. Pip-Boy light.
        let light = f32::from_bits(SOFIA_PLAYER_LIGHT.load(Ordering::Relaxed));
        let pip_on = SOFIA_PIP_LIGHT_ON.load(Ordering::Relaxed);
        if pip_on {
            // Leaving your Pip-Boy light on makes you an easy glowing beacon!
            bloom -= 0.5;
        } else if light < 60.0 {
            let dark_frac = ((60.0 - light) / 60.0).clamp(0.0, 1.0);
            let range_scale = if dist > 800.0 { 1.35 } else { 1.0 };
            bloom += dark_frac * 3.2 * range_scale;
        }
    }

    bloom
}

/// Sofia AI Suite — Gunfire Echo & Battle-Sound Reinforcements toggle.
pub fn sofia_battle_echo() -> bool {
    SOFIA_BATTLE_ECHO.load(Ordering::Relaxed)
}

pub fn set_sofia_battle_echo(on: bool) {
    SOFIA_BATTLE_ECHO.store(on, Ordering::Relaxed);
}

/// Sofia AI Suite — Predictive Explosives & Future Ally Path Safety toggle.
pub fn sofia_smart_launchers() -> bool {
    SOFIA_SMART_LAUNCHERS.load(Ordering::Relaxed)
}

pub fn set_sofia_smart_launchers(on: bool) {
    SOFIA_SMART_LAUNCHERS.store(on, Ordering::Relaxed);
}

/// Sofia AI Suite — Anti-Camper Flush Grenades + Ceiling Headroom Check toggle.
pub fn sofia_flush_grenades() -> bool {
    SOFIA_FLUSH_GRENADES.load(Ordering::Relaxed)
}

pub fn set_sofia_flush_grenades(on: bool) {
    SOFIA_FLUSH_GRENADES.store(on, Ordering::Relaxed);
}

/// Track how many seconds the player has camped within 220 units of the same spot.
pub fn sofia_update_camp_watch(player_pos: [f32; 3], clock: f32) -> f32 {
    let m = SOFIA_CAMP_WATCH.get_or_init(|| Mutex::new((player_pos, clock)));
    let Ok(mut g) = m.lock() else {
        return 0.0;
    };
    let moved = (player_pos[0] - g.0[0]).hypot(player_pos[1] - g.0[1]);
    if moved > 220.0 || clock < g.1 {
        *g = (player_pos, clock);
        return 0.0;
    }
    (clock - g.1).max(0.0)
}

/// Reserve a flush-grenade throw slot if both global (5s) and per-actor (12s) cooldowns allow.
pub fn sofia_take_flush_slot(actor_id: u32, clock: f32) -> bool {
    let m = SOFIA_FLUSH_CD.get_or_init(|| Mutex::new((-100.0, HashMap::new())));
    let Ok(mut g) = m.lock() else {
        return false;
    };
    if clock - g.0 < 5.0 {
        return false;
    }
    if g.1.get(&actor_id).is_some_and(|&t| clock - t < 12.0) {
        return false;
    }
    g.0 = clock;
    g.1.insert(actor_id, clock);
    if g.1.len() > 256 {
        g.1.retain(|_, &mut t| clock - t < 20.0);
    }
    true
}

/// Sofia Controls — Input Buffering window in milliseconds (0 = Off, 80, 120).
pub fn sofia_input_buffer_ms() -> u32 {
    SOFIA_INPUT_BUFFER_MS.load(Ordering::Relaxed)
}

pub fn set_sofia_input_buffer_ms(ms: u32) {
    SOFIA_INPUT_BUFFER_MS.store(ms.min(200), Ordering::Relaxed);
}

static SOFIA_INPUT_BUFFER: OnceLock<Mutex<[Option<std::time::Instant>; 11]>> = OnceLock::new();

/// Record an input press for buffering (0=Jump, 1=Reload, 2=Fire, 3..=10=Hotkey 1..8).
pub fn sofia_note_input(slot: usize) {
    if sofia_input_buffer_ms() == 0 || slot >= 11 {
        return;
    }
    if let Ok(mut g) = SOFIA_INPUT_BUFFER.get_or_init(|| Mutex::new([None; 11])).lock() {
        g[slot] = Some(std::time::Instant::now());
    }
}

/// True while `slot` was pressed within the configured `sofia-input-buffer` window.
pub fn sofia_input_buffered(slot: usize) -> bool {
    let ms = sofia_input_buffer_ms();
    if ms == 0 || slot >= 11 {
        return false;
    }
    let Some(m) = SOFIA_INPUT_BUFFER.get() else { return false };
    let Ok(mut g) = m.lock() else { return false };
    if let Some(at) = g[slot] {
        if at.elapsed().as_millis() <= ms as u128 {
            return true;
        }
        g[slot] = None;
    }
    false
}

/// Sofia Controls — Swapchain max in-flight frames (0 = Auto, 1, 2, 3).
pub fn sofia_swapchain_latency() -> u32 {
    SOFIA_SWAPCHAIN_LATENCY.load(Ordering::Relaxed)
}

pub fn set_sofia_swapchain_latency(frames: u32) {
    SOFIA_SWAPCHAIN_LATENCY.store(frames.min(3), Ordering::Relaxed);
}

/// Sofia AI Suite — Squad Fireteam Roles (Pin & Push) toggle.
pub fn sofia_fireteam_roles() -> bool {
    SOFIA_FIRETEAM_ROLES.load(Ordering::Relaxed)
}

pub fn set_sofia_fireteam_roles(on: bool) {
    SOFIA_FIRETEAM_ROLES.store(on, Ordering::Relaxed);
}

static SOFIA_PIN_WINDOW: OnceLock<Mutex<HashMap<u32, f32>>> = OnceLock::new();

/// Record that a pinner is suppressing `target_id` so nearby pushers can advance.
pub fn sofia_note_pinning(target_id: u32, clock: f32) {
    if !sofia_fireteam_roles() {
        return;
    }
    let m = SOFIA_PIN_WINDOW.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut g) = m.lock() {
        if g.len() > 256 {
            g.retain(|_, &mut until| clock < until);
        }
        g.insert(target_id, clock + 2.0);
        SOFIA_HAS_PIN_WINDOW.store(true, Ordering::Relaxed);
    }
}

/// True when a squadmate is actively pinning `target_id` right now.
pub fn sofia_target_is_pinned(target_id: u32, clock: f32) -> bool {
    if !sofia_fireteam_roles() || !SOFIA_HAS_PIN_WINDOW.load(Ordering::Relaxed) {
        return false;
    }
    SOFIA_PIN_WINDOW
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|g| g.get(&target_id).copied())
        .is_some_and(|until| clock < until)
}

/// Sofia AI Suite — Suppressive Blind-Fire on Last Known Position toggle.
pub fn sofia_cover_prefire() -> bool {
    SOFIA_COVER_PREFIRE.load(Ordering::Relaxed)
}

pub fn set_sofia_cover_prefire(on: bool) {
    SOFIA_COVER_PREFIRE.store(on, Ordering::Relaxed);
}

/// Record the target's last clearly seen chest position for `actor_id`.
pub fn sofia_note_last_seen(actor_id: u32, target_id: u32, pos: [f32; 3], clock: f32) {
    if !sofia_cover_prefire() {
        return;
    }
    let m = SOFIA_LAST_SEEN.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut g) = m.lock() {
        if g.len() > 1024 {
            g.retain(|_, &mut (_, _, t)| clock - t < 5.0);
        }
        g.insert(actor_id, (target_id, pos, clock));
        SOFIA_HAS_LAST_SEEN.store(true, Ordering::Relaxed);
    }
}

/// If `actor_id` saw `target_id` within the last 2.5s, return that last known cover edge
/// position for suppressive blind-fire.
pub fn sofia_prefire_target(actor_id: u32, target_id: u32, clock: f32) -> Option<[f32; 3]> {
    if !sofia_cover_prefire() || !SOFIA_HAS_LAST_SEEN.load(Ordering::Relaxed) {
        return None;
    }
    let m = SOFIA_LAST_SEEN.get()?;
    let g = m.lock().ok()?;
    let &(tid, pos, seen_at) = g.get(&actor_id)?;
    let elapsed = clock - seen_at;
    let window = if sofia_fireteam_roles() { 4.5 } else { 2.5 };
    (tid == target_id && elapsed > 0.05 && elapsed <= window).then_some(pos)
}

/// Sofia AI Suite — Squad-Cohesive Retreat & Cornered "Last Stand" toggle.
pub fn sofia_smart_retreat() -> bool {
    SOFIA_SMART_RETREAT.load(Ordering::Relaxed)
}

pub fn set_sofia_smart_retreat(on: bool) {
    SOFIA_SMART_RETREAT.store(on, Ordering::Relaxed);
}

/// Grant `actor_id` temporary flee immunity ("Last Stand") until `until_clock`.
pub fn sofia_set_flee_immune(actor_id: u32, until_clock: f32) {
    let m = SOFIA_FLEE_IMMUNE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut g) = m.lock() {
        if g.len() > 1024 {
            g.retain(|_, &mut t| t > until_clock - 30.0);
        }
        g.insert(actor_id, until_clock);
        SOFIA_HAS_FLEE_IMMUNE.store(true, Ordering::Relaxed);
    }
}

/// Whether `actor_id` is currently in a cornered "Last Stand" (flee-immune).
pub fn sofia_is_flee_immune(actor_id: u32, clock: f32) -> bool {
    if !sofia_smart_retreat() || !SOFIA_HAS_FLEE_IMMUNE.load(Ordering::Relaxed) {
        return false;
    }
    SOFIA_FLEE_IMMUNE
        .get()
        .and_then(|m| m.lock().ok())
        .and_then(|g| g.get(&actor_id).copied())
        .is_some_and(|until| clock < until)
}

/// Sofia AI Suite — Doorway Funnel Discipline (Hold for Backup) toggle.
pub fn sofia_door_hold() -> bool {
    SOFIA_DOOR_HOLD.load(Ordering::Relaxed)
}

pub fn set_sofia_door_hold(on: bool) {
    SOFIA_DOOR_HOLD.store(on, Ordering::Relaxed);
}

/// Start or continue a doorway backup-hold for `actor_id` (up to 3.5s, with a 6s cooldown
/// before holding again). Returns the hold position while active, or `None` once expired.
pub fn sofia_door_hold_pos(actor_id: u32, hold_pos: [f32; 3], clock: f32) -> Option<[f32; 3]> {
    if !sofia_door_hold() {
        return None;
    }
    let m = SOFIA_DOOR_HOLDS.get_or_init(|| Mutex::new(HashMap::new()));
    let Ok(mut g) = m.lock() else {
        return None;
    };
    if g.len() > 512 {
        g.retain(|_, &mut (_, since)| clock - since < 12.0);
    }
    match g.get(&actor_id).copied() {
        Some((pos, since)) => {
            let elapsed = clock - since;
            if elapsed < 3.5 {
                Some(pos)
            } else if elapsed < 9.5 {
                // Cooldown before holding another doorway.
                None
            } else {
                g.insert(actor_id, (hold_pos, clock));
                Some(hold_pos)
            }
        }
        None => {
            g.insert(actor_id, (hold_pos, clock));
            SOFIA_HAS_DOOR_HOLDS.store(true, Ordering::Relaxed);
            Some(hold_pos)
        }
    }
}

/// Clear an active doorway hold when a teammate has stacked up or the target is visible.
pub fn sofia_clear_door_hold(actor_id: u32) {
    if !SOFIA_HAS_DOOR_HOLDS.load(Ordering::Relaxed) {
        return;
    }
    if let Some(m) = SOFIA_DOOR_HOLDS.get() {
        if let Ok(mut g) = m.lock() {
            g.remove(&actor_id);
            if g.is_empty() {
                SOFIA_HAS_DOOR_HOLDS.store(false, Ordering::Relaxed);
            }
        }
    }
}

pub fn group_loot() -> bool {
    SOFIA_GROUP_LOOT.load(Ordering::Relaxed)
}

pub fn set_group_loot(on: bool) {
    SOFIA_GROUP_LOOT.store(on, Ordering::Relaxed);
}

pub fn group_loot_range() -> f32 {
    SOFIA_GROUP_LOOT_RANGE.load(Ordering::Relaxed).clamp(100, 2000) as f32
}

pub fn set_group_loot_range(range: u32) {
    SOFIA_GROUP_LOOT_RANGE.store(range.clamp(100, 2000), Ordering::Relaxed);
}

pub fn bullet_time() -> bool {
    SOFIA_BULLET_TIME.load(Ordering::Relaxed)
}

pub fn set_bullet_time(on: bool) {
    SOFIA_BULLET_TIME.store(on, Ordering::Relaxed);
}

pub fn bullet_time_speed_pct() -> u32 {
    SOFIA_BULLET_TIME_SPEED.load(Ordering::Relaxed).clamp(10, 75)
}

pub fn set_bullet_time_speed_pct(pct: u32) {
    SOFIA_BULLET_TIME_SPEED.store(pct.clamp(10, 75), Ordering::Relaxed);
}

pub fn bullet_time_drain() -> u32 {
    SOFIA_BULLET_TIME_DRAIN.load(Ordering::Relaxed).min(100)
}

pub fn set_bullet_time_drain(ap_per_sec: u32) {
    SOFIA_BULLET_TIME_DRAIN.store(ap_per_sec.min(100), Ordering::Relaxed);
}

/// 0 = B, 1 = Mouse 4, 2 = Mouse 5, 3 = Left Alt, 4 = Caps Lock, 5 = X, 6 = C.
pub fn bullet_time_key() -> u32 {
    SOFIA_BULLET_TIME_KEY.load(Ordering::Relaxed).min(6)
}

pub fn set_bullet_time_key(k: u32) {
    SOFIA_BULLET_TIME_KEY.store(k.min(6), Ordering::Relaxed);
}

static SOFIA_CROSSHAIR_SCALE_PCT: AtomicU32 = AtomicU32::new(100);

pub fn crosshair_scale() -> u32 {
    SOFIA_CROSSHAIR_SCALE_PCT.load(Ordering::Relaxed).clamp(50, 200)
}

pub fn set_crosshair_scale(pct: u32) {
    SOFIA_CROSSHAIR_SCALE_PCT.store(pct.clamp(50, 200), Ordering::Relaxed);
}

static SOFIA_BULLET_TIME_ACTIVE_PCT: AtomicU32 = AtomicU32::new(100);

pub fn bullet_time_active_scale() -> f32 {
    (SOFIA_BULLET_TIME_ACTIVE_PCT.load(Ordering::Relaxed).clamp(10, 100) as f32) / 100.0
}

pub fn set_bullet_time_active_pct(pct: u32) {
    SOFIA_BULLET_TIME_ACTIVE_PCT.store(pct.clamp(10, 100), Ordering::Relaxed);
}

pub fn objective_markers() -> bool {
    SOFIA_OBJECTIVE_MARKERS.load(Ordering::Relaxed)
}

pub fn set_objective_markers(on: bool) {
    SOFIA_OBJECTIVE_MARKERS.store(on, Ordering::Relaxed);
}

static SOFIA_OBJECTIVE_MARKER_DISTANCE: AtomicBool = AtomicBool::new(true);
/// Max fade distance for objective markers in game units (`0` = Unlimited).
static SOFIA_OBJECTIVE_MARKER_FADE: AtomicU32 = AtomicU32::new(0);

pub fn objective_marker_distance() -> bool {
    SOFIA_OBJECTIVE_MARKER_DISTANCE.load(Ordering::Relaxed)
}

pub fn set_objective_marker_distance(on: bool) {
    SOFIA_OBJECTIVE_MARKER_DISTANCE.store(on, Ordering::Relaxed);
}

pub fn objective_marker_fade() -> u32 {
    SOFIA_OBJECTIVE_MARKER_FADE.load(Ordering::Relaxed)
}

pub fn set_objective_marker_fade(dist: u32) {
    SOFIA_OBJECTIVE_MARKER_FADE.store(dist, Ordering::Relaxed);
}

/// 0 = Very Easy, 1 = Easy, 2 = Normal, 3 = Hard, 4 = Very Hard.
pub fn ai_skill_difficulty() -> u32 {
    SOFIA_AI_SKILL_DIFFICULTY.load(Ordering::Relaxed).min(4)
}

pub fn set_ai_skill_difficulty(level: u32) {
    SOFIA_AI_SKILL_DIFFICULTY.store(level.min(4), Ordering::Relaxed);
}

/// NPC weapon-skill multiplier from `ai-skill-difficulty` (Very Easy 0.5x .. Very Hard 1.5x).
pub fn ai_skill_mult() -> f32 {
    match ai_skill_difficulty() {
        0 => 0.5,
        1 => 0.75,
        2 => 1.0,
        3 => 1.25,
        _ => 1.5,
    }
}

pub fn tactical_ai_approach() -> bool {
    SOFIA_TACTICAL_APPROACH.load(Ordering::Relaxed)
}

pub fn set_tactical_ai_approach(on: bool) {
    SOFIA_TACTICAL_APPROACH.store(on, Ordering::Relaxed);
}

static SOFIA_HRTF: AtomicBool = AtomicBool::new(false);

pub fn sofia_hrtf() -> bool {
    SOFIA_HRTF.load(Ordering::Relaxed)
}

pub fn set_sofia_hrtf(on: bool) {
    SOFIA_HRTF.store(on, Ordering::Relaxed);
}

#[cfg(test)]
mod sofia_tweak_tests {
    use super::*;

    static SUPPRESSION_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn disabling_suppression_clears_existing_levels() {
        let _guard = SUPPRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_sofia_suppression(true);
        sofia_add_suppression(0x1234, 75.0);
        assert_eq!(sofia_suppression_of(0x1234), 75.0);
        set_sofia_suppression(false);
        assert_eq!(sofia_suppression_of(0x1234), 0.0);
        set_sofia_suppression(true);
        assert_eq!(sofia_suppression_of(0x1234), 0.0);
    }

    #[test]
    fn suppression_decays_without_entering_the_cover_branch() {
        let _guard = SUPPRESSION_TEST_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        set_sofia_suppression(true);
        sofia_add_suppression(0x5678, 30.0);
        sofia_decay_suppression(1.0);
        assert_eq!(sofia_suppression_of(0x5678), 15.0);
        sofia_decay_suppression(2.0);
        assert_eq!(sofia_suppression_of(0x5678), 0.0);
    }
}
