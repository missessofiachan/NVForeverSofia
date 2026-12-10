//! Native **Sofia Stealth** module for NVForever, inspired by *Advanced Stealth*.
//!
//! All state is clean-room in Rust, live-tweakable via
//! `Pause Menu → Settings → Gameplay → Sofia Stealth`, and persisted in `NVForever.ini`.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

// ---------------------------------------------------------------------------
// Settings (atomics, live-tweakable from Pause Menu & persisted in NVForever.ini)
// ---------------------------------------------------------------------------

static STEALTH_VISION: AtomicBool = AtomicBool::new(false);
static STEALTH_FOV: AtomicU32 = AtomicU32::new(92);
static STEALTH_DETECTION_TIME: AtomicU32 = AtomicU32::new(0.6_f32.to_bits());
static STEALTH_ACTIONS: AtomicBool = AtomicBool::new(false);
static STEALTH_HEARING: AtomicBool = AtomicBool::new(false);
static STEALTH_SILENT_CROUCH: AtomicBool = AtomicBool::new(false);
static STEALTH_SMART_SEARCH: AtomicBool = AtomicBool::new(false);
static STEALTH_BODY_DISCOVERY: AtomicBool = AtomicBool::new(false);
static STEALTH_INDICATORS: AtomicBool = AtomicBool::new(false);
static STEALTH_DIR_RING: AtomicBool = AtomicBool::new(false);
static STEALTH_INDICATOR_RANGE: AtomicU32 = AtomicU32::new(2500);
static STEALTH_LURES: AtomicBool = AtomicBool::new(false);
static STEALTH_BUSH_CONCEAL: AtomicBool = AtomicBool::new(false);

pub fn stealth_bush_conceal() -> bool {
    STEALTH_BUSH_CONCEAL.load(Ordering::Relaxed)
}
pub fn set_stealth_bush_conceal(on: bool) {
    STEALTH_BUSH_CONCEAL.store(on, Ordering::Relaxed);
}
/// Individual stealth difficulty multipliers (default 1.0 = Vanilla).
static STEALTH_SIGHT_MULT: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
static STEALTH_HEAR_MULT: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());
static STEALTH_SPOT_MULT: AtomicU32 = AtomicU32::new(1.0_f32.to_bits());

pub fn stealth_sight_mult() -> f32 {
    f32::from_bits(STEALTH_SIGHT_MULT.load(Ordering::Relaxed)).clamp(0.25, 3.0)
}
pub fn set_stealth_sight_mult(v: f32) {
    STEALTH_SIGHT_MULT.store(v.clamp(0.25, 3.0).to_bits(), Ordering::Relaxed);
}

pub fn stealth_hear_mult() -> f32 {
    f32::from_bits(STEALTH_HEAR_MULT.load(Ordering::Relaxed)).clamp(0.25, 3.0)
}
pub fn set_stealth_hear_mult(v: f32) {
    STEALTH_HEAR_MULT.store(v.clamp(0.25, 3.0).to_bits(), Ordering::Relaxed);
}

pub fn stealth_spot_mult() -> f32 {
    f32::from_bits(STEALTH_SPOT_MULT.load(Ordering::Relaxed)).clamp(0.25, 3.0)
}
pub fn set_stealth_spot_mult(v: f32) {
    STEALTH_SPOT_MULT.store(v.clamp(0.25, 3.0).to_bits(), Ordering::Relaxed);
}

/// Apply a stealth difficulty preset (`0` = Vanilla, `1` = Forgiving, `2` = Tactical, `3` = Hardcore).
pub fn set_stealth_difficulty(level: u32) {
    let (s, h, p) = match level {
        1 => (0.75, 0.75, 0.70), // Forgiving
        2 => (1.25, 1.25, 1.35), // Tactical
        3 => (1.50, 1.50, 1.75), // Hardcore
        _ => (1.00, 1.00, 1.00), // Vanilla (default)
    };
    set_stealth_sight_mult(s);
    set_stealth_hear_mult(h);
    set_stealth_spot_mult(p);
}

/// Return the matching preset name for the current multipliers, or `"Custom"`.
pub fn stealth_difficulty_name() -> &'static str {
    let (s, h, p) = stealth_difficulty_mults();
    let eq = |a: f32, b: f32| (a - b).abs() < 0.01;
    if eq(s, 1.00) && eq(h, 1.00) && eq(p, 1.00) {
        "Vanilla"
    } else if eq(s, 0.75) && eq(h, 0.75) && eq(p, 0.70) {
        "Forgiving"
    } else if eq(s, 1.25) && eq(h, 1.25) && eq(p, 1.35) {
        "Tactical"
    } else if eq(s, 1.50) && eq(h, 1.50) && eq(p, 1.75) {
        "Hardcore"
    } else {
        "Custom"
    }
}

/// Returns `(sight_dist_mult, hear_dist_mult, spot_speed_mult)` for the current stealth settings.
pub fn stealth_difficulty_mults() -> (f32, f32, f32) {
    (stealth_sight_mult(), stealth_hear_mult(), stealth_spot_mult())
}

pub fn stealth_vision() -> bool {
    STEALTH_VISION.load(Ordering::Relaxed)
}
pub fn set_stealth_vision(on: bool) {
    STEALTH_VISION.store(on, Ordering::Relaxed);
}

pub fn stealth_fov() -> f32 {
    STEALTH_FOV.load(Ordering::Relaxed).clamp(45, 160) as f32
}
pub fn set_stealth_fov(deg: u32) {
    STEALTH_FOV.store(deg.clamp(45, 160), Ordering::Relaxed);
}

pub fn stealth_detection_time() -> f32 {
    f32::from_bits(STEALTH_DETECTION_TIME.load(Ordering::Relaxed)).clamp(0.2, 6.0)
}
pub fn set_stealth_detection_time(secs: f32) {
    STEALTH_DETECTION_TIME.store(secs.clamp(0.2, 6.0).to_bits(), Ordering::Relaxed);
}

pub fn stealth_actions() -> bool {
    STEALTH_ACTIONS.load(Ordering::Relaxed)
}
pub fn set_stealth_actions(on: bool) {
    STEALTH_ACTIONS.store(on, Ordering::Relaxed);
}

pub fn stealth_hearing() -> bool {
    STEALTH_HEARING.load(Ordering::Relaxed)
}
pub fn set_stealth_hearing(on: bool) {
    STEALTH_HEARING.store(on, Ordering::Relaxed);
}

pub fn stealth_silent_crouch() -> bool {
    STEALTH_SILENT_CROUCH.load(Ordering::Relaxed)
}
pub fn set_stealth_silent_crouch(on: bool) {
    STEALTH_SILENT_CROUCH.store(on, Ordering::Relaxed);
}

static STEALTH_QUIET_WALK: AtomicBool = AtomicBool::new(false);

pub fn stealth_quiet_walk() -> bool {
    STEALTH_QUIET_WALK.load(Ordering::Relaxed)
}
pub fn set_stealth_quiet_walk(on: bool) {
    STEALTH_QUIET_WALK.store(on, Ordering::Relaxed);
}

pub fn stealth_smart_search() -> bool {
    STEALTH_SMART_SEARCH.load(Ordering::Relaxed)
}
pub fn set_stealth_smart_search(on: bool) {
    STEALTH_SMART_SEARCH.store(on, Ordering::Relaxed);
}

pub fn stealth_body_discovery() -> bool {
    STEALTH_BODY_DISCOVERY.load(Ordering::Relaxed)
}
pub fn set_stealth_body_discovery(on: bool) {
    STEALTH_BODY_DISCOVERY.store(on, Ordering::Relaxed);
}

pub fn stealth_indicators() -> bool {
    STEALTH_INDICATORS.load(Ordering::Relaxed)
}
pub fn set_stealth_indicators(on: bool) {
    STEALTH_INDICATORS.store(on, Ordering::Relaxed);
}

pub fn stealth_dir_ring() -> bool {
    STEALTH_DIR_RING.load(Ordering::Relaxed)
}
pub fn set_stealth_dir_ring(on: bool) {
    STEALTH_DIR_RING.store(on, Ordering::Relaxed);
}

struct BushVolume {
    pos: [f32; 3],
    radius: f32,
    cell: u64,
}

const BUSH_GRID_CELL: f32 = 512.0;

fn bush_bucket(x: f32, y: f32) -> (i32, i32) {
    ((x / BUSH_GRID_CELL).floor() as i32, (y / BUSH_GRID_CELL).floor() as i32)
}

static BUSH_VOLUMES: OnceLock<Mutex<std::collections::HashMap<(i32, i32), Vec<BushVolume>>>> = OnceLock::new();
static HAS_BUSHES: AtomicBool = AtomicBool::new(false);

/// Register a bush/foliage concealment volume `(center_pos, radius)` when a cell spawns.
pub fn register_bush_volume(pos: [f32; 3], radius: f32, cell: u64) {
    let grid = BUSH_VOLUMES.get_or_init(|| Mutex::new(std::collections::HashMap::new()));
    if let Ok(mut guard) = grid.lock() {
        let bucket = guard.entry(bush_bucket(pos[0], pos[1])).or_default();
        if bucket.iter().any(|v| v.cell == cell
            && (v.pos[0] - pos[0]).abs() < 4.0
            && (v.pos[1] - pos[1]).abs() < 4.0
            && (v.pos[2] - pos[2]).abs() < 4.0)
        {
            return;
        }
        bucket.push(BushVolume { pos, radius, cell });
        HAS_BUSHES.store(true, Ordering::Relaxed);
    }
}

pub fn clear_bush_volumes(cell: u64) {
    let Some(grid) = BUSH_VOLUMES.get() else {
        return;
    };
    if let Ok(mut guard) = grid.lock() {
        guard.retain(|_, bucket| {
            bucket.retain(|v| v.cell != cell);
            !bucket.is_empty()
        });
        HAS_BUSHES.store(!guard.is_empty(), Ordering::Relaxed);
    }
}

/// Returns `true` if `feet` is tucked inside a registered bush/foliage volume.
pub fn in_bush_concealment(feet: [f32; 3]) -> bool {
    if !HAS_BUSHES.load(Ordering::Relaxed) {
        return false;
    }
    let Some(grid) = BUSH_VOLUMES.get() else {
        return false;
    };
    let Ok(guard) = grid.lock() else {
        return false;
    };
    let (bx, by) = bush_bucket(feet[0], feet[1]);
    for dx_b in -1..=1 {
        for dy_b in -1..=1 {
            if let Some(bucket) = guard.get(&(bx + dx_b, by + dy_b)) {
                if bucket.iter().any(|v| {
                    let dx = feet[0] - v.pos[0];
                    let dy = feet[1] - v.pos[1];
                    let dz = feet[2] - v.pos[2];
                    dx * dx + dy * dy <= v.radius * v.radius && dz >= -50.0 && dz <= v.radius + 40.0
                }) {
                    return true;
                }
            }
        }
    }
    false
}

/// Max distance in game units (`0` = Perception-based, matching the compass).
pub fn stealth_indicator_range() -> f32 {
    let v = STEALTH_INDICATOR_RANGE.load(Ordering::Relaxed);
    if v == 0 { 0.0 } else { v.clamp(500, 10000) as f32 }
}
pub fn set_stealth_indicator_range(dist: u32) {
    STEALTH_INDICATOR_RANGE.store(if dist == 0 { 0 } else { dist.clamp(500, 10000) }, Ordering::Relaxed);
}

pub fn stealth_lures() -> bool {
    STEALTH_LURES.load(Ordering::Relaxed)
}
pub fn set_stealth_lures(on: bool) {
    STEALTH_LURES.store(on, Ordering::Relaxed);
    if !on {
        if let Some(lock) = LURE_QUEUE.get() {
            if let Ok(mut queue) = lock.lock() {
                queue.clear();
            }
        }
        HAS_ACTIVE_LURES.store(false, Ordering::Relaxed);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct StealthLure {
    pub pos: [f32; 3],
    pub range: f32,
    pub ttl: f32,
}

static LURE_QUEUE: OnceLock<Mutex<Vec<StealthLure>>> = OnceLock::new();
static HAS_ACTIVE_LURES: AtomicBool = AtomicBool::new(false);

/// Fast lock-free check whether any distraction lure is currently active.
pub fn has_active_lures() -> bool {
    HAS_ACTIVE_LURES.load(Ordering::Relaxed)
}

/// Record a world/wall impact distraction lure at `pos` with hearing radius `range`.
pub fn record_impact_lure(pos: [f32; 3], range: f32) {
    if !stealth_lures() || range <= 0.0 {
        return;
    }
    let lock = LURE_QUEUE.get_or_init(|| Mutex::new(Vec::new()));
    if let Ok(mut q) = lock.lock() {
        if q.len() >= 16 {
            q.remove(0);
        }
        q.push(StealthLure { pos, range, ttl: 8.0 });
        HAS_ACTIVE_LURES.store(true, Ordering::Relaxed);
    }
}

/// Tick all active distraction lures once per frame. Returns `true` if any lures remain.
pub fn tick_impact_lures(dt: f32) -> bool {
    if !stealth_lures() || !HAS_ACTIVE_LURES.load(Ordering::Relaxed) {
        return false;
    }
    let Some(lock) = LURE_QUEUE.get() else {
        HAS_ACTIVE_LURES.store(false, Ordering::Relaxed);
        return false;
    };
    if let Ok(mut q) = lock.lock() {
        for l in q.iter_mut() {
            l.ttl -= dt;
        }
        q.retain(|l| l.ttl > 0.0);
        let any = !q.is_empty();
        HAS_ACTIVE_LURES.store(any, Ordering::Relaxed);
        any
    } else {
        false
    }
}

/// Snapshot active distraction lures for one simulation tick.
pub fn impact_lures_snapshot() -> Vec<StealthLure> {
    if !stealth_lures() || !HAS_ACTIVE_LURES.load(Ordering::Relaxed) {
        return Vec::new();
    }
    LURE_QUEUE
        .get()
        .and_then(|lures| lures.lock().ok().map(|q| q.clone()))
        .unwrap_or_default()
}

/// Return the nearest active distraction lure within range of `npc_pos` (read-only; call
/// [`tick_impact_lures`] once per frame before querying).
pub fn nearest_impact_lure(npc_pos: [f32; 3]) -> Option<[f32; 3]> {
    if !stealth_lures() || !HAS_ACTIVE_LURES.load(Ordering::Relaxed) {
        return None;
    }
    let lock = LURE_QUEUE.get()?;
    let q = lock.lock().ok()?;
    q.iter()
        .filter_map(|l| {
            let d = (l.pos[0] - npc_pos[0]).hypot(l.pos[1] - npc_pos[1]);
            (d <= l.range).then_some((l.pos, d))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(p, _)| p)
}

// ---------------------------------------------------------------------------
// Perception Math (ported cleanly from Advanced Stealth sh_perception.lua)
// ---------------------------------------------------------------------------

/// Normalize raw light level into `0.0..=1.0` with perceptual gamma curve (`^ 1.35`).
pub fn normalize_light(raw: f32, dark: f32, bright: f32) -> f32 {
    let denom = (bright - dark).max(0.01);
    ((raw - dark) / denom).clamp(0.0, 1.0).powf(1.35)
}

/// Non-linear peripheral vision cone weight (`0.0` outside cone, `1.0` in central fovea).
/// Inner 35% of half-FOV is full sensitivity; outer 65% falls off quadratically.
pub fn angular_weight(yaw_deg: f32, pitch_deg: f32, fov_deg: f32, vertical_deg: f32) -> f32 {
    let half = fov_deg * 0.5;
    let half_v = vertical_deg * 0.5;
    if yaw_deg.abs() >= half || pitch_deg.abs() >= half_v || half <= 0.0 || half_v <= 0.0 {
        return 0.0;
    }
    let horizontal = 1.0 - ((yaw_deg.abs() - half * 0.35) / (half * 0.65)).clamp(0.0, 1.0);
    let height = 1.0 - (pitch_deg.abs() / half_v).powi(2);
    horizontal * horizontal * height
}

/// Effective sight range scaled by light level, crouched posture in darkness, and target speed.
pub fn sight_range(
    light: f32,
    dark_range: f32,
    bright_range: f32,
    crouched: bool,
    stance: f32,
    speed: f32,
    speed_factor: f32,
) -> f32 {
    let l = light.clamp(0.0, 1.0);
    let darkness = 1.0 - l;
    let posture = if crouched {
        (1.0 - 0.35 * stance * darkness.powf(1.5)).clamp(0.25, 1.0)
    } else {
        1.0
    };
    let motion = 1.0 + (speed / 220.0).clamp(0.0, 1.5) * speed_factor * 0.45;
    (dark_range + (bright_range.max(dark_range) - dark_range) * l) * posture * motion
}

/// Gradual suspicion build rate per second.
pub fn detection_rate(
    distance: f32,
    range: f32,
    angle_weight: f32,
    coverage: f32,
    seconds: f32,
    light: f32,
) -> f32 {
    if range <= 0.0 || distance >= range || angle_weight <= 0.0 || coverage <= 0.0 {
        return 0.0;
    }
    let proximity = 0.25 + 1.15 * (1.0 - distance / range);
    let illumination = 0.35 + 0.65 * light.clamp(0.0, 1.0);
    angle_weight * coverage * proximity * illumination / seconds.max(0.2)
}

/// Accumulate or decay suspicion in `0.0..=1.0`.
pub fn accumulate_suspicion(suspicion: f32, rate: f32, dt: f32, decay: f32) -> f32 {
    let delta = if rate > 0.0 { rate } else { -decay };
    (suspicion + delta * dt).clamp(0.0, 1.0)
}

/// Action suspicion multiplier (drawn weapon, dragging body, recently fired).
pub fn action_multiplier(weapon_drawn: bool, dragging_body: bool, recently_shot: bool, weapon_factor: f32) -> f32 {
    let mut factor = 1.0;
    if weapon_drawn {
        factor *= weapon_factor.max(1.0);
    }
    if dragging_body {
        factor *= 2.5;
    }
    if recently_shot {
        factor *= 3.0;
    }
    factor
}

/// Hearing range attenuation through walls (`transmission` default `0.4`).
pub fn can_hear(distance: f32, range: f32, blocked: bool, transmission: f32) -> bool {
    distance < range * if blocked { transmission.clamp(0.05, 1.0) } else { 1.0 }
}

/// Location error (in game units) for faint/distant sounds.
pub fn location_error(margin_db: f32, distance: f32) -> f32 {
    const MARGIN_PRECISE: f32 = 10.0;
    if margin_db >= MARGIN_PRECISE {
        return 0.0;
    }
    ((MARGIN_PRECISE - margin_db) / MARGIN_PRECISE).clamp(0.0, 1.0) * (60.0 + distance * 0.25).min(260.0)
}

/// Predict where a lost target was heading along their last velocity vector.
pub fn predict_lost_position(pos: [f32; 3], vel: [f32; 3], seconds: f32, cap: f32) -> [f32; 3] {
    let speed = vel[0].hypot(vel[1]);
    if speed < 40.0 {
        return pos;
    }
    let travel = (speed * seconds).min(cap);
    let scale = travel / speed;
    [pos[0] + vel[0] * scale, pos[1] + vel[1] * scale, pos[2]]
}

/// Expanding sector search radius (`150` → `800` game units).
pub fn search_radius(progress: f32) -> f32 {
    150.0 + progress.clamp(0.0, 1.0) * 650.0
}

/// Low-priority noises send at most 1 responder; high-priority (`>= 3`) alerts the group.
pub fn responders_for_priority(count: usize, priority: u8) -> usize {
    if priority >= 3 { count } else { count.min(1) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bush_volume_cap_does_not_evict_loaded_entries() {
        clear_bush_volumes(900);
        register_bush_volume([1.0, 1.0, 1.0], 75.0, 900);
        let grid = BUSH_VOLUMES.get().unwrap();
        {
            let mut guard = grid.lock().unwrap();
            guard.clear();
            for i in 0..4096u64 {
                let pos = [i as f32 * 100.0, 0.0, 0.0];
                guard.entry(bush_bucket(pos[0], pos[1])).or_default().push(BushVolume {
                    pos,
                    radius: 75.0,
                    cell: 901,
                });
            }
        }
        register_bush_volume([500_000.0, 500_000.0, 1.0], 75.0, 902);
        let guard = grid.lock().unwrap();
        let total: usize = guard.values().map(Vec::len).sum();
        assert_eq!(total, 4097);
        assert!(guard.values().flatten().any(|v| v.cell == 901 && v.pos[0] == 0.0));
        drop(guard);
        clear_bush_volumes(901);
        clear_bush_volumes(902);
        clear_bush_volumes(900);
    }

    #[test]
    fn bushes_on_the_same_xy_at_different_height_are_kept_and_lure_toggle_clears() {
        clear_bush_volumes(903);
        register_bush_volume([20.0, 30.0, 10.0], 75.0, 903);
        register_bush_volume([20.0, 30.0, 110.0], 75.0, 903);
        let guard = BUSH_VOLUMES.get().unwrap().lock().unwrap();
        assert_eq!(guard.values().flatten().filter(|v| v.cell == 903).count(), 2);
        drop(guard);
        clear_bush_volumes(903);

        set_stealth_lures(true);
        record_impact_lure([1.0, 2.0, 3.0], 500.0);
        assert!(has_active_lures());
        set_stealth_lures(false);
        assert!(!has_active_lures());
        assert!(nearest_impact_lure([1.0, 2.0, 3.0]).is_none());
    }

    #[test]
    fn bush_volumes_are_removed_by_cell() {
        clear_bush_volumes(100);
        clear_bush_volumes(101);
        register_bush_volume([10.0, 20.0, 30.0], 75.0, 100);
        register_bush_volume([100.0, 100.0, 30.0], 75.0, 101);
        assert!(in_bush_concealment([10.0, 20.0, 30.0]));
        clear_bush_volumes(100);
        assert!(!in_bush_concealment([10.0, 20.0, 30.0]));
        assert!(in_bush_concealment([100.0, 100.0, 30.0]));
        clear_bush_volumes(101);
    }

    #[test]
    fn angular_weight_full_in_fovea_and_zero_outside() {
        assert!((angular_weight(0.0, 0.0, 92.0, 90.0) - 1.0).abs() < 1e-4);
        assert!((angular_weight(10.0, 0.0, 92.0, 90.0) - 1.0).abs() < 1e-4);
        let edge = angular_weight(40.0, 0.0, 92.0, 90.0);
        assert!(edge > 0.0 && edge < 0.2);
        assert_eq!(angular_weight(50.0, 0.0, 92.0, 90.0), 0.0);
    }

    #[test]
    fn sight_range_shrinks_in_dark_crouch_and_grows_with_speed() {
        let dark_crouch = sight_range(0.0, 300.0, 2000.0, true, 1.0, 0.0, 1.0);
        let bright_run = sight_range(1.0, 300.0, 2000.0, false, 1.0, 220.0, 1.0);
        assert!(dark_crouch < 300.0);
        assert!(bright_run > 2000.0);
    }

    #[test]
    fn action_multiplier_and_predict_lost() {
        assert!((action_multiplier(true, false, false, 1.75) - 1.75).abs() < 1e-4);
        assert!((action_multiplier(true, true, true, 1.75) - 1.75 * 2.5 * 3.0).abs() < 1e-3);
        let p = predict_lost_position([0.0, 0.0, 10.0], [200.0, 0.0, 0.0], 1.2, 300.0);
        assert!((p[0] - 240.0).abs() < 1e-3);
        assert_eq!(responders_for_priority(5, 1), 1);
        assert_eq!(responders_for_priority(5, 3), 5);
    }
}
