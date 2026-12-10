//! Sofia fork realistic ballistics helpers for `combat.rs`.
use super::*;

/// Apply a resolved realistic ballistic profile (muzzle speed, gravity, zeroing pitch)
/// to a projectile shot, returning its drag coefficient (`0.0` when `ballistic` is `None`).
pub(super) fn apply_ballistic_profile(
    p: &mut fnv_combat::projectile::Projectile,
    ballistic: Option<fnv_sim::realistic_gunplay::BallisticProfile>,
) -> f32 {
    let Some(prof) = ballistic else { return 0.0 };
    p.hitscan = false;
    p.speed = prof.muzzle_speed;
    p.gravity = fnv_sim::realistic_gunplay::GRAVITY_UNITS_PER_SEC2 * prof.gravity_scale;
    let pitch = fnv_sim::realistic_gunplay::zeroing_pitch_offset(p.speed, p.gravity, prof.zero_distance);
    let mut d = vec::normalize(p.vel);
    if pitch > 0.0 {
        let horiz = d[0].hypot(d[1]).max(1e-4);
        let ang = d[2].atan2(horiz) + pitch;
        let c_a = ang.cos();
        d = [d[0] / horiz * c_a, d[1] / horiz * c_a, ang.sin()];
    }
    p.vel = vec::scale(d, p.speed);
    prof.drag
}
