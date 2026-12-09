//! Native **Realistic Ballistics, Over-Penetration & Gunplay** module for NVForever.
//!
//! All state is clean-room in Rust (no mutation of base ESM/ESP records), live-tweakable via
//! `Pause Menu → Settings → Gameplay → Realistic Gunplay`, and persisted in `NVForever.ini`.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

/// FNV game units per meter (1 meter ≈ 70 game units).
pub const UNITS_PER_METER: f32 = 70.0;
/// Standard Earth gravity in FNV game units/s² (`9.81 m/s² * 70 u/m`).
pub const GRAVITY_UNITS_PER_SEC2: f32 = 9.81 * UNITS_PER_METER;

// ---------------------------------------------------------------------------
// Settings (atomics, live-tweakable from Pause Menu & persisted in NVForever.ini)
// ---------------------------------------------------------------------------

static REALISTIC_BALLISTICS: AtomicBool = AtomicBool::new(false);
static NPC_BALLISTICS: AtomicBool = AtomicBool::new(false);
static BALLISTICS_GRAVITY_MULT: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
static BALLISTICS_DRAG: AtomicBool = AtomicBool::new(true);

static REALISTIC_SPREAD: AtomicBool = AtomicBool::new(false);
static SPREAD_BLOOM_CAP: AtomicU32 = AtomicU32::new(2.0_f32.to_bits());
static SPREAD_SETTLE_TIME: AtomicU32 = AtomicU32::new(2.0_f32.to_bits());

static OVERPENETRATION: AtomicBool = AtomicBool::new(false);
static OVERPEN_MAX_TARGETS: AtomicU32 = AtomicU32::new(3);

static SUBTICK_AIM: AtomicBool = AtomicBool::new(false);
static SUBTICK_DYAW_BITS: AtomicU32 = AtomicU32::new(0);
static SUBTICK_DPITCH_BITS: AtomicU32 = AtomicU32::new(0);

pub fn subtick_aim() -> bool {
    SUBTICK_AIM.load(Ordering::Relaxed)
}
pub fn set_subtick_aim(on: bool) {
    SUBTICK_AIM.store(on, Ordering::Relaxed);
}
/// Record the player's camera `(dyaw, dpitch)` delta (radians) for the current frame.
pub fn record_subtick_frame_delta(dyaw: f32, dpitch: f32) {
    SUBTICK_DYAW_BITS.store(dyaw.to_bits(), Ordering::Relaxed);
    SUBTICK_DPITCH_BITS.store(dpitch.to_bits(), Ordering::Relaxed);
}

pub fn clear_subtick_frame_delta() {
    record_subtick_frame_delta(0.0, 0.0);
}
/// Return the half-frame sub-tick click aim correction `(-0.5 * dyaw, -0.5 * dpitch)` when
/// `sofia-subtick-aim` is enabled and the player rotated this frame.
pub fn subtick_click_correction() -> Option<(f32, f32)> {
    if !subtick_aim() {
        return None;
    }
    let dyaw = f32::from_bits(SUBTICK_DYAW_BITS.load(Ordering::Relaxed));
    let dpitch = f32::from_bits(SUBTICK_DPITCH_BITS.load(Ordering::Relaxed));
    if dyaw.abs() < 1e-5 && dpitch.abs() < 1e-5 {
        return None;
    }
    Some((-0.5 * dyaw.clamp(-0.35, 0.35), -0.5 * dpitch.clamp(-0.35, 0.35)))
}

pub fn realistic_ballistics() -> bool {
    REALISTIC_BALLISTICS.load(Ordering::Relaxed)
}
pub fn set_realistic_ballistics(on: bool) {
    REALISTIC_BALLISTICS.store(on, Ordering::Relaxed);
}
pub fn npc_ballistics() -> bool {
    NPC_BALLISTICS.load(Ordering::Relaxed)
}
pub fn set_npc_ballistics(on: bool) {
    NPC_BALLISTICS.store(on, Ordering::Relaxed);
}

pub fn ballistics_gravity_mult() -> f32 {
    f32::from_bits(BALLISTICS_GRAVITY_MULT.load(Ordering::Relaxed)).clamp(0.25, 4.0)
}
pub fn set_ballistics_gravity_mult(mult: f32) {
    BALLISTICS_GRAVITY_MULT.store(mult.clamp(0.25, 4.0).to_bits(), Ordering::Relaxed);
}

pub fn ballistics_drag() -> bool {
    BALLISTICS_DRAG.load(Ordering::Relaxed)
}
pub fn set_ballistics_drag(on: bool) {
    BALLISTICS_DRAG.store(on, Ordering::Relaxed);
}

pub fn realistic_spread() -> bool {
    REALISTIC_SPREAD.load(Ordering::Relaxed)
}
pub fn set_realistic_spread(on: bool) {
    REALISTIC_SPREAD.store(on, Ordering::Relaxed);
}

pub fn spread_bloom_cap() -> f32 {
    f32::from_bits(SPREAD_BLOOM_CAP.load(Ordering::Relaxed)).clamp(1.0, 4.0)
}
pub fn set_spread_bloom_cap(cap: f32) {
    SPREAD_BLOOM_CAP.store(cap.clamp(1.0, 4.0).to_bits(), Ordering::Relaxed);
}

pub fn spread_settle_time() -> f32 {
    f32::from_bits(SPREAD_SETTLE_TIME.load(Ordering::Relaxed)).clamp(0.5, 5.0)
}
pub fn set_spread_settle_time(secs: f32) {
    SPREAD_SETTLE_TIME.store(secs.clamp(0.5, 5.0).to_bits(), Ordering::Relaxed);
}

pub fn overpenetration() -> bool {
    OVERPENETRATION.load(Ordering::Relaxed)
}
pub fn set_overpenetration(on: bool) {
    OVERPENETRATION.store(on, Ordering::Relaxed);
}

pub fn overpen_max_targets() -> u32 {
    OVERPEN_MAX_TARGETS.load(Ordering::Relaxed).clamp(1, 6)
}
pub fn set_overpen_max_targets(max: u32) {
    OVERPEN_MAX_TARGETS.store(max.clamp(1, 6), Ordering::Relaxed);
}

// ---------------------------------------------------------------------------
// 1. Realistic Ballistics: PBB INI overrides, caliber defaults, drag, zeroing
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BallisticProfile {
    /// Initial muzzle velocity in FNV game units/sec.
    pub muzzle_speed: f32,
    /// Gravity multiplier (1.0 = Earth gravity `GRAVITY_UNITS_PER_SEC2`).
    pub gravity_scale: f32,
    /// Quadratic aerodynamic drag coefficient (`v -= drag * v^2 * dt`).
    pub drag: f32,
    /// Sight zeroing distance in FNV game units (e.g. 50m = 3500u, 100m = 7000u).
    pub zero_distance: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaponClass {
    PistolSmg,
    Shotgun,
    Rifle,
    Sniper,
}

/// Optional `Config/PBB/*.ini` overrides keyed by lowercased projectile EditorID.
#[derive(Default, Debug)]
pub struct PbbOverrides {
    pub speed: HashMap<String, f32>,
    pub gravity: HashMap<String, f32>,
}

impl PbbOverrides {
    /// Parse a PBB-style INI string containing `[Speed]` and `[Gravity]` sections.
    pub fn parse_ini(&mut self, text: &str) {
        #[derive(Clone, Copy, PartialEq, Eq)]
        enum Sec {
            None,
            Speed,
            Gravity,
        }
        let mut sec = Sec::None;
        for raw in text.lines() {
            let line = raw.split(';').next().unwrap_or("").trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with('[') && line.ends_with(']') {
                let name = line[1..line.len() - 1].trim();
                sec = if name.eq_ignore_ascii_case("Speed") {
                    Sec::Speed
                } else if name.eq_ignore_ascii_case("Gravity") {
                    Sec::Gravity
                } else {
                    Sec::None
                };
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let key = k.trim().to_ascii_lowercase();
                if let Ok(val) = v.trim().parse::<f32>() {
                    match sec {
                        Sec::Speed if val > 0.0 => {
                            self.speed.insert(key, val);
                        }
                        Sec::Gravity if val >= 0.0 => {
                            self.gravity.insert(key, val);
                        }
                        _ => {}
                    }
                }
            }
        }
    }

    /// Load all `*.ini` files from `dir` (e.g. `Config/PBB`).
    pub fn load_dir(dir: &Path) -> Self {
        let mut out = Self::default();
        let Ok(entries) = std::fs::read_dir(dir) else {
            return out;
        };
        let mut paths: Vec<_> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("ini")))
            .collect();
        paths.sort();
        for p in paths {
            if let Ok(text) = std::fs::read_to_string(&p) {
                out.parse_ini(&text);
            }
        }
        out
    }
}

static PBB_CACHE: OnceLock<PbbOverrides> = OnceLock::new();

pub fn pbb_overrides() -> &'static PbbOverrides {
    PBB_CACHE.get_or_init(|| PbbOverrides::load_dir(Path::new("Config/PBB")))
}

pub fn initialize_pbb_overrides(overrides: PbbOverrides) {
    let _ = PBB_CACHE.set(overrides);
}

pub fn load_pbb_overrides(dir: &Path) -> PbbOverrides {
    PbbOverrides::load_dir(dir)
}

/// Built-in caliber/weapon-type ballistic defaults when no PBB INI override exists.
pub fn default_ballistic_profile(class: WeaponClass) -> BallisticProfile {
    match class {
        WeaponClass::PistolSmg => BallisticProfile {
            muzzle_speed: 375.0 * UNITS_PER_METER, // ~375 m/s = 26,250 u/s
            gravity_scale: 1.0,
            drag: 0.000_018,
            zero_distance: 50.0 * UNITS_PER_METER, // 50m
        },
        WeaponClass::Shotgun => BallisticProfile {
            muzzle_speed: 380.0 * UNITS_PER_METER, // ~380 m/s = 26,600 u/s
            gravity_scale: 1.0,
            drag: 0.000_035,
            zero_distance: 35.0 * UNITS_PER_METER, // 35m
        },
        WeaponClass::Rifle => BallisticProfile {
            muzzle_speed: 820.0 * UNITS_PER_METER, // ~820 m/s = 57,400 u/s
            gravity_scale: 1.0,
            drag: 0.000_008,
            zero_distance: 100.0 * UNITS_PER_METER, // 100m
        },
        WeaponClass::Sniper => BallisticProfile {
            muzzle_speed: 920.0 * UNITS_PER_METER, // ~920 m/s = 64,400 u/s
            gravity_scale: 1.0,
            drag: 0.000_005,
            zero_distance: 100.0 * UNITS_PER_METER, // 100m
        },
    }
}

/// Classify a ballistic weapon from its projectile EditorID / base speed / pellet count.
pub fn classify_ballistic_weapon(edid: Option<&str>, pellets: u8, base_damage: f32) -> WeaponClass {
    if pellets > 1 {
        return WeaponClass::Shotgun;
    }
    if let Some(id) = edid {
        let lower = id.to_ascii_lowercase();
        if lower.contains("50mg") || lower.contains("sniper") || lower.contains("308") || lower.contains("antimat") {
            return WeaponClass::Sniper;
        }
        if lower.contains("shotgun") || lower.contains("12ga") || lower.contains("20ga") {
            return WeaponClass::Shotgun;
        }
        if lower.contains("556") || lower.contains("5mm") || lower.contains("rifle") || lower.contains("4570") {
            return WeaponClass::Rifle;
        }
        if lower.contains("9mm") || lower.contains("10mm") || lower.contains("45auto") || lower.contains("357") || lower.contains("44") || lower.contains("22") || lower.contains("pistol") || lower.contains("smg") {
            return WeaponClass::PistolSmg;
        }
    }
    if base_damage >= 55.0 {
        WeaponClass::Sniper
    } else if base_damage >= 25.0 {
        WeaponClass::Rifle
    } else {
        WeaponClass::PistolSmg
    }
}

/// Resolve effective [`BallisticProfile`] for a projectile, applying any `Config/PBB/*.ini`
/// override and the user's `ballistics-gravity-mult`.
pub fn resolve_ballistic_profile(
    edid: Option<&str>,
    base_speed: f32,
    pellets: u8,
    base_damage: f32,
    overrides: &PbbOverrides,
) -> BallisticProfile {
    let class = classify_ballistic_weapon(edid, pellets, base_damage);
    let mut prof = default_ballistic_profile(class);
    if let Some(id) = edid {
        let key = id.to_ascii_lowercase();
        if let Some(&spd_mult) = overrides.speed.get(&key) {
            // PBB INI stores speed multipliers (or direct speeds > 500).
            prof.muzzle_speed = if spd_mult > 500.0 {
                spd_mult
            } else {
                base_speed.max(10_000.0) * spd_mult
            };
        }
        if let Some(&grav) = overrides.gravity.get(&key) {
            prof.gravity_scale = grav;
        }
    }
    prof.gravity_scale *= ballistics_gravity_mult();
    prof
}

/// Apply one timestep `dt` of quadratic aerodynamic drag (`v -= drag * v^2 * dt`) to velocity.
pub fn apply_ballistic_drag(vel: [f32; 3], drag: f32, dt: f32) -> [f32; 3] {
    if drag <= 0.0 || dt <= 0.0 {
        return vel;
    }
    let speed = (vel[0] * vel[0] + vel[1] * vel[1] + vel[2] * vel[2]).sqrt();
    if speed <= 100.0 {
        return vel;
    }
    let decel = (drag * speed * speed * dt).min(speed * 0.5);
    let new_speed = (speed - decel).max(100.0);
    let scale = new_speed / speed;
    [vel[0] * scale, vel[1] * scale, vel[2] * scale]
}

/// Upward pitch angle (radians) required to zero a projectile at `zero_distance` game units
/// under `gravity` (game units/s²) and `muzzle_speed` (game units/s).
pub fn zeroing_pitch_offset(muzzle_speed: f32, gravity: f32, zero_distance: f32) -> f32 {
    if muzzle_speed <= 1.0 || gravity <= 0.0 || zero_distance <= 0.0 {
        return 0.0;
    }
    let t = zero_distance / muzzle_speed;
    let drop = 0.5 * gravity * t * t;
    (drop / zero_distance).atan()
}

// ---------------------------------------------------------------------------
// 2. Realistic Spread & Recoil Bloom
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct SpreadInputs {
    pub ads: bool,
    pub meets_skill_req: bool,
    pub meets_str_req: bool,
    pub is_shotgun: bool,
    pub consecutive_shots: u32,
    pub moving: bool,
    pub crouching: bool,
    pub arm_crippled: bool,
    /// Weapon condition in `0.0..=1.0` (`1.0` = 100% condition).
    pub condition: f32,
    pub bloom_cap: f32,
}

/// Compute the dynamic spread multiplier for a player shot.
pub fn compute_spread_multiplier(inp: &SpreadInputs) -> f32 {
    let shot = inp.consecutive_shots.max(1);
    let mut mult = if inp.ads && inp.meets_skill_req {
        if inp.is_shotgun {
            match shot {
                1 | 2 => 0.50,
                3 => 1.00,
                n => 1.00 + 0.15 * (n - 3) as f32,
            }
        } else {
            match shot {
                1 => 0.10,
                2 => 0.45,
                3 => 0.75,
                n => 0.75 + 0.15 * (n - 3) as f32,
            }
        }
    } else if shot > 3 {
        1.0 + 0.15 * (shot - 3) as f32
    } else {
        1.0
    };

    mult = mult.min(inp.bloom_cap.max(1.0));

    if inp.moving {
        mult *= 1.40;
    }
    if inp.crouching {
        mult *= 0.75;
    }
    if !inp.meets_str_req && shot >= 2 {
        mult *= 1.25;
    }
    if inp.arm_crippled {
        mult *= 1.50;
    }
    if inp.condition < 0.50 {
        let frac = ((0.50 - inp.condition.clamp(0.0, 0.50)) / 0.50).clamp(0.0, 1.0);
        mult *= 1.0 + 0.35 * frac;
    }
    mult
}

/// Runtime player shot-bloom tracker (resets cleanly on weapon switch/reload/settle).
#[derive(Default, Debug)]
pub struct PlayerSpreadState {
    pub weapon_id: u32,
    pub consecutive_shots: u32,
    pub idle_secs: f32,
}

impl PlayerSpreadState {
    pub fn tick(&mut self, dt: f32, weapon_id: u32, settle_secs: f32) {
        if self.weapon_id != weapon_id {
            self.reset(weapon_id);
            return;
        }
        self.idle_secs += dt.max(0.0);
        if self.idle_secs >= settle_secs.max(0.1) {
            self.consecutive_shots = 0;
        }
    }

    pub fn record_shot(&mut self, weapon_id: u32) -> u32 {
        if self.weapon_id != weapon_id {
            self.weapon_id = weapon_id;
            self.consecutive_shots = 0;
        }
        self.idle_secs = 0.0;
        self.consecutive_shots = self.consecutive_shots.saturating_add(1);
        self.consecutive_shots
    }

    pub fn reset(&mut self, weapon_id: u32) {
        self.weapon_id = weapon_id;
        self.consecutive_shots = 0;
        self.idle_secs = 0.0;
    }
}

static PLAYER_SPREAD: OnceLock<Mutex<PlayerSpreadState>> = OnceLock::new();

pub fn tick_player_spread(dt: f32, weapon_id: u32) -> u32 {
    let lock = PLAYER_SPREAD.get_or_init(|| Mutex::new(PlayerSpreadState::default()));
    if let Ok(mut st) = lock.lock() {
        st.tick(dt, weapon_id, spread_settle_time());
        st.consecutive_shots
    } else {
        0
    }
}

pub fn record_player_shot(weapon_id: u32) -> u32 {
    let lock = PLAYER_SPREAD.get_or_init(|| Mutex::new(PlayerSpreadState::default()));
    if let Ok(mut st) = lock.lock() {
        st.record_shot(weapon_id)
    } else {
        1
    }
}

pub fn reset_player_spread(weapon_id: u32) {
    let lock = PLAYER_SPREAD.get_or_init(|| Mutex::new(PlayerSpreadState::default()));
    if let Ok(mut st) = lock.lock() {
        st.reset(weapon_id);
    }
}

// ---------------------------------------------------------------------------
// 3. DT-Based Armor Penetration & Over-Penetration
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Debug)]
pub struct PenetrationInput {
    pub current_damage: f32,
    pub original_damage: f32,
    pub current_speed: f32,
    pub muzzle_speed: f32,
    /// Ammo DT multiplier (`> 1.0` = Hollow Point / expanding, `< 1.0` = AP).
    pub ammo_dt_mult: f32,
    /// Flat ammo DT adjustment (`< 0.0` = armor piercing, e.g. `-15.0`).
    pub ammo_dt_flat: f32,
    /// Target's effective Damage Threshold.
    pub target_dt: f32,
    /// Body resistance derived from species/size & hit limb (~4 limb, ~10 torso, ~22 large creature).
    pub body_resistance: f32,
    /// Number of actors already hit by this round (1 = first hit).
    pub hits_so_far: u32,
    pub max_targets: u32,
    pub seed: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PenetrationOutcome {
    pub continue_shot: bool,
    pub remaining_damage: f32,
    pub remaining_speed: f32,
    /// Exit deflection `(yaw_rad, pitch_rad)` in `±2°..5°`.
    pub deflection_rad: (f32, f32),
}

/// Derive body resistance from actor size/creature flag and hit body part.
pub fn body_resistance(is_large_creature: bool, is_limb: bool) -> f32 {
    if is_large_creature {
        if is_limb { 14.0 } else { 22.0 }
    } else if is_limb {
        4.0
    } else {
        10.0
    }
}

/// Resolve whether a ballistic projectile over-penetrates an actor and compute its exit energy.
pub fn resolve_overpenetration(inp: &PenetrationInput) -> PenetrationOutcome {
    let stop = PenetrationOutcome {
        continue_shot: false,
        remaining_damage: 0.0,
        remaining_speed: 0.0,
        deflection_rad: (0.0, 0.0),
    };
    if inp.hits_so_far >= inp.max_targets || inp.original_damage <= 0.0 || inp.current_damage <= 0.0 {
        return stop;
    }
    // Hollow Point / expanding ammo dumps 100% energy into the first target.
    if inp.ammo_dt_mult > 1.05 || (inp.ammo_dt_flat > 0.0 && inp.ammo_dt_mult >= 1.0) {
        return stop;
    }

    let vel_ratio = (inp.current_speed / inp.muzzle_speed.max(1.0)).clamp(0.1, 1.2);
    let ap_bonus = (-inp.ammo_dt_flat).max(0.0) * 1.2 + if inp.ammo_dt_mult < 1.0 { (1.0 - inp.ammo_dt_mult) * 20.0 } else { 0.0 };
    // Penetration budget combines kinetic energy (velocity^2), base damage, and AP traits.
    let budget = (inp.current_damage * 0.55 * vel_ratio * vel_ratio) + ap_bonus;
    let resistance = inp.target_dt.max(0.0) + inp.body_resistance.max(1.0);
    let leftover = budget - resistance;
    if leftover <= 0.0 {
        return stop;
    }

    // Retain ~55-65% on clean unarmored pass-through, ~20-35% when barely punching armor.
    let retain = (leftover / budget.max(1.0)).clamp(0.20, 0.65);
    let remaining_damage = inp.current_damage * retain;
    if remaining_damage < inp.original_damage * 0.15 {
        return stop;
    }
    let remaining_speed = inp.current_speed * retain.sqrt().clamp(0.45, 0.85);

    // Deterministic exit deflection in ±2°..5°.
    let h1 = inp.seed.wrapping_mul(2654435761);
    let h2 = h1.wrapping_mul(2246822519);
    let sign1 = if (h1 & 1) == 0 { 1.0 } else { -1.0 };
    let sign2 = if (h2 & 1) == 0 { 1.0 } else { -1.0 };
    let mag1 = 2.0 + ((h1 >> 16) as f32 / 65535.0) * 3.0;
    let mag2 = 2.0 + ((h2 >> 16) as f32 / 65535.0) * 3.0;
    PenetrationOutcome {
        continue_shot: true,
        remaining_damage,
        remaining_speed,
        deflection_rad: ((sign1 * mag1).to_radians(), (sign2 * mag2).to_radians()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clearing_subtick_delta_prevents_a_stale_correction() {
        set_subtick_aim(true);
        record_subtick_frame_delta(0.1, -0.05);
        assert!(subtick_click_correction().is_some());
        clear_subtick_frame_delta();
        assert_eq!(subtick_click_correction(), None);
        set_subtick_aim(false);
    }

    #[test]
    fn pbb_ini_parses_speed_and_gravity() {
        let mut o = PbbOverrides::default();
        o.parse_ini(
            "; comment\n[Speed]\n10mmProjectile = 1.5\n[Gravity]\n10mmProjectile = 0.8\n",
        );
        assert_eq!(o.speed.get("10mmprojectile"), Some(&1.5));
        assert_eq!(o.gravity.get("10mmprojectile"), Some(&0.8));
    }

    #[test]
    fn pbb_dir_initialization_loads_data_folder_files() {
        let dir = std::env::temp_dir().join(format!("fnv-pbb-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("ballistics.ini"),
            "[Speed]\n10mmProjectile = 1.5\n[Gravity]\n10mmProjectile = 0.8\n",
        )
        .unwrap();
        let overrides = load_pbb_overrides(&dir);
        assert_eq!(overrides.speed.get("10mmprojectile"), Some(&1.5));
        assert_eq!(overrides.gravity.get("10mmprojectile"), Some(&0.8));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn drag_reduces_speed_and_zeroing_offsets_drop() {
        let v0 = [50_000.0, 0.0, 0.0];
        let v1 = apply_ballistic_drag(v0, 0.000_01, 0.1);
        assert!(v1[0] < v0[0] && v1[0] > 0.0);
        let pitch = zeroing_pitch_offset(57_400.0, GRAVITY_UNITS_PER_SEC2, 7000.0);
        assert!(pitch > 0.0 && pitch < 0.05);
    }

    #[test]
    fn spread_ads_first_shot_bloom_and_modifiers() {
        let base = SpreadInputs {
            ads: true,
            meets_skill_req: true,
            meets_str_req: true,
            is_shotgun: false,
            consecutive_shots: 1,
            moving: false,
            crouching: false,
            arm_crippled: false,
            condition: 1.0,
            bloom_cap: 2.0,
        };
        assert!((compute_spread_multiplier(&base) - 0.10).abs() < 1e-4);
        assert!((compute_spread_multiplier(&SpreadInputs { consecutive_shots: 2, ..base }) - 0.45).abs() < 1e-4);
        assert!((compute_spread_multiplier(&SpreadInputs { consecutive_shots: 3, ..base }) - 0.75).abs() < 1e-4);
        // Sustained bloom caps at bloom_cap
        assert!((compute_spread_multiplier(&SpreadInputs { consecutive_shots: 20, ..base }) - 2.0).abs() < 1e-4);
        // Shotgun ADS
        assert!((compute_spread_multiplier(&SpreadInputs { is_shotgun: true, consecutive_shots: 1, ..base }) - 0.50).abs() < 1e-4);
        // Movement, crouch, str fail, crippled arm, low condition
        let pen = compute_spread_multiplier(&SpreadInputs {
            consecutive_shots: 2,
            moving: true,
            crouching: true,
            meets_str_req: false,
            arm_crippled: true,
            condition: 0.0,
            ..base
        });
        assert!((pen - (0.45 * 1.40 * 0.75 * 1.25 * 1.50 * 1.35)).abs() < 1e-3);
    }

    #[test]
    fn spread_state_resets_after_settle_time_or_weapon_switch() {
        let mut st = PlayerSpreadState::default();
        assert_eq!(st.record_shot(10), 1);
        assert_eq!(st.record_shot(10), 2);
        st.tick(1.0, 10, 2.0);
        assert_eq!(st.consecutive_shots, 2);
        st.tick(1.5, 10, 2.0);
        assert_eq!(st.consecutive_shots, 0);
        assert_eq!(st.record_shot(10), 1);
        st.tick(0.1, 20, 2.0); // weapon switch resets
        assert_eq!(st.consecutive_shots, 0);
    }

    #[test]
    fn overpenetration_ap_passes_through_and_hollow_point_stops() {
        let ap = resolve_overpenetration(&PenetrationInput {
            current_damage: 110.0,
            original_damage: 110.0,
            current_speed: 64_000.0,
            muzzle_speed: 64_000.0,
            ammo_dt_mult: 1.0,
            ammo_dt_flat: -15.0,
            target_dt: 15.0,
            body_resistance: 10.0,
            hits_so_far: 1,
            max_targets: 3,
            seed: 42,
        });
        assert!(ap.continue_shot);
        assert!(ap.remaining_damage >= 22.0 && ap.remaining_damage <= 72.0);

        let hp = resolve_overpenetration(&PenetrationInput {
            current_damage: 110.0,
            original_damage: 110.0,
            current_speed: 64_000.0,
            muzzle_speed: 64_000.0,
            ammo_dt_mult: 3.0, // Hollow Point
            ammo_dt_flat: 0.0,
            target_dt: 0.0,
            body_resistance: 4.0,
            hits_so_far: 1,
            max_targets: 3,
            seed: 42,
        });
        assert!(!hp.continue_shot);

        // Collateral cap respected
        let capped = resolve_overpenetration(&PenetrationInput {
            current_damage: 110.0,
            original_damage: 110.0,
            current_speed: 64_000.0,
            muzzle_speed: 64_000.0,
            ammo_dt_mult: 1.0,
            ammo_dt_flat: -15.0,
            target_dt: 0.0,
            body_resistance: 4.0,
            hits_so_far: 3,
            max_targets: 3,
            seed: 42,
        });
        assert!(!capped.continue_shot);
    }
}
