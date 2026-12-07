use bevy::prelude::Vec3;
use std::collections::{HashMap, HashSet};

pub(crate) fn foot_ik_radius(mode: u32) -> f32 {
    if mode >= 2 {
        1800.0
    } else {
        crate::foot_ik::ACTIVE_RADIUS
    }
}

pub(crate) fn foot_ik_in_range(mode: u32, distance: f32) -> bool {
    distance <= foot_ik_radius(mode)
}

pub(crate) fn ragdoll_awake_limit(
    mode: u32,
    distance: Option<f32>,
    base: f32,
    in_water: bool,
) -> f32 {
    if in_water {
        return base.max(30.0);
    }
    match mode {
        1 if distance.is_some_and(|d| d > 3500.0) => base.min(6.0),
        2 if distance.is_some_and(|d| d > 1800.0) => base.min(4.0),
        _ => base,
    }
}

#[derive(Default)]
pub(crate) struct ActorLodClock {
    frame: u64,
    mode: u32,
    initialized: bool,
    elapsed: HashMap<u32, f32>,
}

impl ActorLodClock {
    pub(crate) fn begin_frame(&mut self, mode: u32) {
        let mode = mode.min(2);
        if self.initialized && self.mode != mode {
            self.frame = 0;
        }
        self.mode = mode;
        self.initialized = true;
        self.frame = self.frame.wrapping_add(1);
    }

    pub(crate) fn tick(
        &mut self,
        actor: u32,
        distance: Option<f32>,
        full_rate: bool,
        dt: f32,
    ) -> Option<f32> {
        let interval = if full_rate || self.mode == 0 {
            1
        } else {
            match self.mode {
                1 if distance.is_some_and(|d| d > 3200.0) => 2,
                2 if distance.is_some_and(|d| d > 1800.0) => 4,
                _ => 1,
            }
        };
        if interval == 1 {
            return Some(dt + self.elapsed.remove(&actor).unwrap_or_default());
        }

        let elapsed = self.elapsed.entry(actor).or_default();
        *elapsed += dt;
        if self.frame.wrapping_add(actor as u64) % interval == 0 {
            Some(self.elapsed.remove(&actor).unwrap_or(dt))
        } else {
            None
        }
    }

    pub(crate) fn should_prune(&self) -> bool {
        self.frame % 120 == 0
    }

    pub(crate) fn retain(&mut self, live: &HashSet<u32>) {
        self.elapsed.retain(|actor, _| live.contains(actor));
    }
}

pub(crate) fn distance(a: [f32; 3], b: [f32; 3]) -> f32 {
    Vec3::from_array(a).distance(Vec3::from_array(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distant_animation_ticks_are_staggered_and_accumulate_dt() {
        let mut clock = ActorLodClock::default();
        clock.begin_frame(1);
        assert_eq!(clock.tick(2, Some(4000.0), false, 1.0 / 60.0), None);
        assert_eq!(
            clock.tick(1, Some(4000.0), false, 1.0 / 60.0),
            Some(1.0 / 60.0)
        );

        clock.begin_frame(1);
        assert_eq!(
            clock.tick(2, Some(4000.0), false, 1.0 / 60.0),
            Some(2.0 / 60.0)
        );
        assert_eq!(clock.tick(1, Some(4000.0), false, 1.0 / 60.0), None);
    }

    #[test]
    fn full_rate_transition_catches_up_and_foot_ik_cutoff_tracks_mode() {
        let mut clock = ActorLodClock::default();
        clock.begin_frame(2);
        assert_eq!(clock.tick(2, Some(4000.0), false, 1.0 / 60.0), None);
        clock.begin_frame(0);
        assert_eq!(
            clock.tick(2, Some(4000.0), false, 1.0 / 60.0),
            Some(2.0 / 60.0)
        );

        assert_eq!(foot_ik_radius(0), 2500.0);
        assert_eq!(foot_ik_radius(1), 2500.0);
        assert_eq!(foot_ik_radius(2), 1800.0);
        assert!(foot_ik_in_range(1, 2500.0));
        assert!(!foot_ik_in_range(2, 1800.1));
        assert!(foot_ik_in_range(2, 1800.0));
    }

    #[test]
    fn ragdoll_limits_preserve_default_water_and_apply_distance_modes() {
        assert_eq!(ragdoll_awake_limit(0, Some(5000.0), 8.0, false), 8.0);
        assert_eq!(ragdoll_awake_limit(1, Some(5000.0), 8.0, false), 6.0);
        assert_eq!(ragdoll_awake_limit(1, Some(1000.0), 8.0, false), 8.0);
        assert_eq!(ragdoll_awake_limit(2, Some(1000.0), 8.0, false), 8.0);
        assert_eq!(ragdoll_awake_limit(2, Some(5000.0), 8.0, false), 4.0);
        assert_eq!(ragdoll_awake_limit(2, Some(5000.0), 1.0, false), 1.0);
        assert_eq!(ragdoll_awake_limit(2, Some(5000.0), 8.0, true), 30.0);
    }
}
