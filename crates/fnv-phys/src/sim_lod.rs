use crate::convert::vec3;
use crate::world::{Owner, PhysWorld};
use crate::{PLACED_SLEEP_SPEED, layers};
use rapier3d::prelude::*;
use std::collections::{BTreeMap, BTreeSet, HashSet};

const SWEEP_STEPS: u64 = 12;
const BALANCED_RADIUS: f32 = 3500.0;
const BALANCED_WAKE_RADIUS: f32 = 3000.0;
const AGGRESSIVE_RADIUS: f32 = 2000.0;
const AGGRESSIVE_WAKE_RADIUS: f32 = 1600.0;
const BALANCED_SETTLE_SECS: f64 = 8.0;
const BALANCED_HARD_LIMIT_SECS: f64 = 12.0;
const AGGRESSIVE_SETTLE_SECS: f64 = 4.0;
const AGGRESSIVE_HARD_LIMIT_SECS: f64 = 8.0;
const SIM_LOD_ANGULAR_SLEEP_SPEED: f32 = 0.6;

impl PhysWorld {
    /// Periodically sleep distant, single-body clutter and settled gore. Whole Rapier
    /// islands are accepted or rejected together; active projectiles and held bodies are
    /// never candidates.
    pub fn update_sim_lod(&mut self, mode: u32, center: [f32; 3]) {
        let mode = mode.min(2);
        if mode == 0 {
            if self.sim_lod_mode != 0 || !self.sim_lod_sleeping.is_empty() {
                self.update_queries();
                self.wake_lod_sleeping(None);
                self.restore_gore_damping();
                self.sim_lod_awake_since.clear();
                self.sim_lod_speeds.clear();
            }
            self.sim_lod_mode = 0;
            self.sim_lod_last_sweep_step = None;
            return;
        }
        if !center.iter().all(|v| v.is_finite()) {
            return;
        }
        if self.sim_lod_mode != mode {
            if self.sim_lod_mode != 0 {
                self.restore_gore_damping();
            }
            self.sim_lod_mode = mode;
            self.sim_lod_last_sweep_step = None;
            self.sim_lod_awake_since.clear();
            self.sim_lod_speeds.clear();
        }
        if self
            .sim_lod_last_sweep_step
            .is_some_and(|last| self.steps.saturating_sub(last) < SWEEP_STEPS)
        {
            return;
        }
        self.sim_lod_last_sweep_step = Some(self.steps);
        self.update_queries();

        let (radius, wake_radius, settle_secs, hard_limit_secs) = match mode {
            1 => (
                BALANCED_RADIUS,
                BALANCED_WAKE_RADIUS,
                BALANCED_SETTLE_SECS,
                BALANCED_HARD_LIMIT_SECS,
            ),
            _ => (
                AGGRESSIVE_RADIUS,
                AGGRESSIVE_WAKE_RADIUS,
                AGGRESSIVE_SETTLE_SECS,
                AGGRESSIVE_HARD_LIMIT_SECS,
            ),
        };
        self.wake_lod_sleeping(Some((center, wake_radius)));

        let handles: Vec<RigidBodyHandle> = self.w.bodies.iter().map(|(h, _)| h).collect();
        let candidates: HashSet<RigidBodyHandle> = handles
            .iter()
            .copied()
            .filter(|&h| self.lod_sleep_due(h, center, radius, settle_secs, hard_limit_secs))
            .collect();
        if candidates.is_empty() {
            return;
        }

        let mut members = BTreeMap::<u32, Vec<RigidBodyHandle>>::new();
        for h in handles {
            if let Some(island) = self.w.islands.persistent_island_of(&self.w.bodies, h) {
                members.entry(island).or_default().push(h);
            }
        }
        let mut candidate_islands = BTreeMap::<u32, Vec<RigidBodyHandle>>::new();
        for &h in &candidates {
            if let Some(island) = self.w.islands.persistent_island_of(&self.w.bodies, h) {
                candidate_islands.entry(island).or_default().push(h);
            }
        }

        let mut to_sleep = Vec::new();
        for (island, group) in candidate_islands {
            let Some(all) = members.get(&island) else {
                continue;
            };
            if all.len() == group.len()
                && all.iter().all(|h| {
                    candidates.contains(h)
                        && self
                            .w
                            .bodies
                            .get(*h)
                            .is_some_and(|b| b.is_dynamic() && !b.is_sleeping())
                })
            {
                to_sleep.extend(all.iter().copied());
            }
        }
        let mut slept = false;
        for h in to_sleep {
            if let Some(body) = self
                .w
                .bodies
                .get_mut(h)
                .filter(|b| b.is_dynamic() && !b.is_sleeping())
            {
                body.sleep();
                self.sim_lod_sleeping.insert(h);
                self.sim_lod_awake_since.remove(&h);
                self.sim_lod_speeds.remove(&h);
                slept = true;
            }
        }
        if slept {
            self.repair_islands();
        }
    }

    pub(crate) fn reset_sim_lod_timer(&mut self, handle: RigidBodyHandle) {
        self.sim_lod_sleeping.remove(&handle);
        self.sim_lod_awake_since.insert(handle, self.stepped_secs);
        self.sim_lod_speeds.remove(&handle);
        let gore = self
            .w
            .bodies
            .get(handle)
            .is_some_and(|body| Self::is_gore(Owner::decode(body.user_data)));
        if gore {
            if let Some(body) = self.w.bodies.get_mut(handle) {
                body.set_linear_damping(0.1);
                body.set_angular_damping(0.5);
            }
        }
    }

    fn lod_sleep_due(
        &mut self,
        handle: RigidBodyHandle,
        center: [f32; 3],
        radius: f32,
        settle_secs: f64,
        hard_limit_secs: f64,
    ) -> bool {
        let sample = self.w.bodies.get(handle).and_then(|body| {
            if !body.is_dynamic() || body.is_sleeping() || !body.is_enabled() {
                return None;
            }
            let owner = Owner::decode(body.user_data)?;
            let position = body.position().translation / self.k;
            let linear = body.linvel() / self.k;
            Some((
                owner,
                position,
                [linear.x, linear.y, linear.z],
                [body.angvel().x, body.angvel().y, body.angvel().z],
            ))
        });
        let Some((owner, position, linear, angular)) = sample else {
            self.sim_lod_awake_since.remove(&handle);
            self.sim_lod_speeds.remove(&handle);
            return false;
        };

        let gore = Self::is_gore(Some(owner));
        let ref_layer = match owner {
            Owner::Ref { form_id, layer, .. }
                if matches!(
                    layer,
                    layers::CLUTTER
                        | layers::PROPS
                        | layers::DEBRIS_SMALL
                        | layers::DEBRIS_LARGE
                        | layers::SHELL_CASING
                ) && self
                    .refs
                    .get(&form_id)
                    .is_some_and(|bodies| bodies.len() == 1 && bodies[0] == handle)
                    && !self.keyframed.contains_key(&form_id)
                    && !self.wind.contains_key(&form_id)
                    && !self.grip.as_ref().is_some_and(|grip| {
                        self.grip_handle(grip.on, grip.body) == Some(handle)
                    }) =>
            {
                Some(form_id)
            }
            _ => None,
        };
        let is_distant =
            (gore || ref_layer.is_some()) && (position - vec3(center)).length() > radius;
        if !is_distant {
            self.sim_lod_awake_since.remove(&handle);
            self.sim_lod_speeds.remove(&handle);
            return false;
        }
        if self.submerged(handle).is_some() {
            self.sim_lod_awake_since.remove(&handle);
            self.sim_lod_speeds.remove(&handle);
            return false;
        }

        let speed = (linear, angular);
        let impulse =
            self.sim_lod_speeds
                .insert(handle, speed)
                .is_some_and(|(old_linear, old_angular)| {
                    vector_delta(linear, old_linear) > 4.0
                        || vector_delta(angular, old_angular) > 0.25
                });
        if impulse {
            self.sim_lod_awake_since.insert(handle, self.stepped_secs);
            if gore {
                if let Some(body) = self.w.bodies.get_mut(handle) {
                    body.set_linear_damping(0.1);
                    body.set_angular_damping(0.5);
                }
            }
        }
        let since = *self
            .sim_lod_awake_since
            .entry(handle)
            .or_insert(self.stepped_secs);
        let age = (self.stepped_secs - since).max(0.0);
        let slow = vector_length(linear) <= PLACED_SLEEP_SPEED
            && vector_length(angular) <= SIM_LOD_ANGULAR_SLEEP_SPEED;
        if !gore {
            return age >= settle_secs && slow;
        }

        if age >= settle_secs - 2.0 {
            let share = ((age - (settle_secs - 2.0)) / 2.0).clamp(0.0, 1.0) as f32;
            if let Some(body) = self.w.bodies.get_mut(handle) {
                body.set_linear_damping(0.1 + share * 1.9);
                body.set_angular_damping(0.5 + share * 3.5);
            }
        }
        age >= settle_secs && (slow || age >= hard_limit_secs)
    }

    fn wake_lod_sleeping(&mut self, near: Option<([f32; 3], f32)>) {
        let mut islands = BTreeSet::new();
        let mut loose = Vec::new();
        let marked: Vec<_> = self
            .w
            .bodies
            .iter()
            .filter_map(|(h, _)| self.sim_lod_sleeping.contains(&h).then_some(h))
            .collect();
        for handle in marked {
            let Some(body) = self.w.bodies.get(handle) else {
                self.sim_lod_sleeping.remove(&handle);
                self.sim_lod_awake_since.remove(&handle);
                self.sim_lod_speeds.remove(&handle);
                continue;
            };
            let should_wake = !body.is_sleeping()
                || self.submerged(handle).is_some()
                || near.is_none_or(|(center, radius)| {
                    (body.position().translation / self.k - vec3(center)).length() <= radius
                });
            if !should_wake {
                continue;
            }
            if let Some(island) = self.w.islands.persistent_island_of(&self.w.bodies, handle) {
                islands.insert(island);
            } else {
                loose.push(handle);
            }
        }

        for island in islands {
            let handles: Vec<_> = self
                .w
                .bodies
                .iter()
                .filter_map(|(h, _)| {
                    (self.w.islands.persistent_island_of(&self.w.bodies, h) == Some(island))
                        .then_some(h)
                })
                .collect();
            if let Some(first) = handles
                .iter()
                .find(|&&h| self.w.bodies.get(h).is_some_and(RigidBody::is_dynamic))
                .copied()
            {
                if let Some(body) = self.w.bodies.get_mut(first) {
                    body.wake_up(true);
                    self.struck.push(first);
                }
            }
            for h in handles {
                if self.sim_lod_sleeping.remove(&h) {
                    self.sim_lod_awake_since.insert(h, self.stepped_secs);
                    self.sim_lod_speeds.remove(&h);
                }
            }
        }
        for handle in loose {
            if let Some(body) = self.w.bodies.get_mut(handle) {
                body.wake_up(true);
                self.struck.push(handle);
            }
            self.sim_lod_sleeping.remove(&handle);
            self.sim_lod_awake_since.insert(handle, self.stepped_secs);
            self.sim_lod_speeds.remove(&handle);
        }
    }

    fn restore_gore_damping(&mut self) {
        for &handle in self.gore.values() {
            if let Some(body) = self.w.bodies.get_mut(handle) {
                body.set_linear_damping(0.1);
                body.set_angular_damping(0.5);
            }
        }
    }
}

fn vector_length(vector: [f32; 3]) -> f32 {
    vector[0].hypot(vector[1]).hypot(vector[2])
}

fn vector_delta(a: [f32; 3], b: [f32; 3]) -> f32 {
    vector_length([a[0] - b[0], a[1] - b[1], a[2] - b[2]])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{gore::GoreStart, water::WaterArea, world::PhysParams};

    fn add_ref(world: &mut PhysWorld, id: u32, at: [f32; 3], layer: u8) -> RigidBodyHandle {
        let body = RigidBodyBuilder::dynamic()
            .translation(vec3(at) * world.k)
            .user_data(
                Owner::Ref {
                    form_id: id,
                    object: 0,
                    layer,
                }
                .encode(),
            )
            .build();
        let handle = world.insert_body(body);
        let collider = ColliderBuilder::ball(0.5).build();
        world.w.insert_collider(collider, Some(handle));
        world.refs.insert(id, vec![handle]);
        world.mark_dirty_bodies();
        handle
    }

    fn sweep(world: &mut PhysWorld, step: u64, seconds: f64, mode: u32, center: [f32; 3]) {
        world.steps = step;
        world.stepped_secs = seconds;
        world.update_sim_lod(mode, center);
    }

    #[test]
    fn distant_clutter_sleeps_with_hysteresis_and_off_wakes_it() {
        let mut world = PhysWorld::new(PhysParams::default());
        let body = add_ref(&mut world, 1, [4000.0, 0.0, 0.0], layers::CLUTTER);

        sweep(&mut world, 12, 0.0, 1, [0.0; 3]);
        sweep(&mut world, 24, 8.0, 1, [0.0; 3]);
        assert!(world.w.bodies[body].is_sleeping());
        assert_eq!(world.island_split(), None);

        sweep(&mut world, 36, 9.0, 1, [600.0, 0.0, 0.0]);
        assert!(world.w.bodies[body].is_sleeping());
        sweep(&mut world, 48, 10.0, 1, [1100.0, 0.0, 0.0]);
        assert!(!world.w.bodies[body].is_sleeping());
        assert_eq!(world.island_split(), None);

        sweep(&mut world, 49, 10.1, 0, [0.0; 3]);
        assert!(!world.w.bodies[body].is_sleeping());
    }

    #[test]
    fn projectile_is_not_slept_or_split_from_a_clutter_island() {
        let mut world = PhysWorld::new(PhysParams::default());
        let clutter = add_ref(&mut world, 1, [4000.0, 0.0, 0.0], layers::CLUTTER);
        let projectile = add_ref(&mut world, 2, [4000.0, 0.0, 0.0], layers::PROJECTILE);

        sweep(&mut world, 12, 0.0, 1, [0.0; 3]);
        sweep(&mut world, 24, 8.0, 1, [0.0; 3]);
        assert!(!world.w.bodies[clutter].is_sleeping());
        assert!(!world.w.bodies[projectile].is_sleeping());
        assert_eq!(world.island_split(), None);
    }

    #[test]
    fn hit_restarts_clutter_settle_timer() {
        let mut world = PhysWorld::new(PhysParams::default());
        let body = add_ref(&mut world, 1, [4000.0, 0.0, 0.0], layers::CLUTTER);

        sweep(&mut world, 12, 0.0, 1, [0.0; 3]);
        world.stepped_secs = 7.0;
        assert!(
            world
                .push_ref(1, [4000.0, 0.0, 0.0], [10.0, 0.0, 0.0], 100.0)
                .is_some()
        );
        sweep(&mut world, 24, 7.0, 1, [0.0; 3]);
        sweep(&mut world, 36, 14.0, 1, [0.0; 3]);
        assert!(!world.w.bodies[body].is_sleeping());
    }

    #[test]
    fn removing_a_reference_cleans_its_lod_state() {
        let mut world = PhysWorld::new(PhysParams::default());
        let body = add_ref(&mut world, 1, [4000.0, 0.0, 0.0], layers::CLUTTER);

        sweep(&mut world, 12, 0.0, 1, [0.0; 3]);
        assert!(world.sim_lod_awake_since.contains_key(&body));
        assert!(world.remove_ref(1));
        assert!(!world.sim_lod_awake_since.contains_key(&body));
        assert!(!world.sim_lod_speeds.contains_key(&body));
        assert!(!world.sim_lod_sleeping.contains(&body));
    }

    #[test]
    fn moving_clutter_does_not_get_frozen_by_the_time_limit() {
        let mut world = PhysWorld::new(PhysParams::default());
        let body = add_ref(&mut world, 1, [4000.0, 0.0, 0.0], layers::CLUTTER);
        world.w.bodies[body].set_linvel(vec3([100.0, 0.0, 0.0]) * world.k, false);

        sweep(&mut world, 12, 0.0, 1, [0.0; 3]);
        sweep(&mut world, 24, 100.0, 1, [0.0; 3]);
        assert!(!world.w.bodies[body].is_sleeping());
    }

    #[test]
    fn gore_settles_and_a_new_push_restarts_its_timer() {
        let mut world = PhysWorld::new(PhysParams::default());
        world.add_gore(&GoreStart {
            id: 1,
            actor: 2,
            translation: [4000.0, 0.0, 0.0],
            rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            half_extents: [1.0; 3],
            center: [0.0; 3],
            linvel: [0.0; 3],
            angvel: [0.0; 3],
            mass: 1.0,
        });
        let body = world.gore[&1];

        sweep(&mut world, 12, 0.0, 1, [0.0; 3]);
        sweep(&mut world, 24, 8.0, 1, [0.0; 3]);
        assert!(world.w.bodies[body].is_sleeping());

        assert!(world.push_gore(1, [1.0, 0.0, 0.0]));
        sweep(&mut world, 36, 14.0, 1, [0.0; 3]);
        assert!(!world.w.bodies[body].is_sleeping());
        assert_eq!(world.island_split(), None);
    }

    #[test]
    fn submerged_bodies_are_not_frozen_by_lod() {
        let mut world = PhysWorld::new(PhysParams::default());
        world.set_water(WaterArea::Interior, Some(0.0));
        world.add_gore(&GoreStart {
            id: 1,
            actor: 2,
            translation: [4000.0, 0.0, -5.0],
            rotation: [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0],
            half_extents: [1.0; 3],
            center: [0.0; 3],
            linvel: [0.0; 3],
            angvel: [0.0; 3],
            mass: 1.0,
        });
        let body = world.gore[&1];

        sweep(&mut world, 12, 0.0, 1, [0.0; 3]);
        sweep(&mut world, 24, 100.0, 1, [0.0; 3]);
        assert!(!world.w.bodies[body].is_sleeping());
    }
}
