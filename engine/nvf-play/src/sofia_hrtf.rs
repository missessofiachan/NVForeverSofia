//! Sofia Sound: zero-allocation binaural headphone HRTF spatializer.

/// Zero-allocation binaural headphone spatializer (Woodworth ITD delay + far-ear head
/// shadow low-pass + rear pinna high-frequency cue + subtle elevation tilt).
#[derive(Clone, Debug)]
pub(super) struct HrtfStage {
    rate: f32,
    dir: Option<[f32; 3]>,
    coefficient_dir: Option<[f32; 3]>,
    delays: [f32; 2],
    gains: [f32; 2],
    low_pass: [f32; 2],
    ring: [f32; 64],
    write: usize,
    lp_l: f32,
    lp_r: f32,
}

impl HrtfStage {
    pub(super) fn new(rate: u32) -> Self {
        Self {
            rate: rate.max(1) as f32,
            dir: None,
            coefficient_dir: None,
            delays: [0.0; 2],
            gains: [1.0; 2],
            low_pass: [1.0; 2],
            ring: [0.0; 64],
            write: 0,
            lp_l: 0.0,
            lp_r: 0.0,
        }
    }

    pub(super) fn process(&mut self, sample: f32, target: [f32; 3], step: f32) -> (f32, f32) {
        let dir = match self.dir {
            None => target.map(|t| if t.is_finite() { t } else { 0.0 }),
            Some(cur) => [0, 1, 2].map(|i| {
                if target[i].is_finite() {
                    cur[i] + (target[i] - cur[i]).clamp(-step, step)
                } else {
                    cur[i]
                }
            }),
        };
        self.dir = Some(dir);

        let side = dir[0].clamp(-1.0, 1.0);
        let forward = dir[1].clamp(-1.0, 1.0);
        let up = dir[2].clamp(-1.0, 1.0);
        if self
            .coefficient_dir
            .is_none_or(|old| {
                (dir[0] - old[0]).abs().max((dir[1] - old[1]).abs()).max((dir[2] - old[2]).abs())
                    > 1.0 / 256.0
            })
        {
            self.refresh_coefficients(side, forward, up);
        }

        // Write mono sample into fixed ring buffer for fractional ITD delay.
        self.ring[self.write] = sample;
        let read_delayed = |delay_samples: f32| -> f32 {
            let d = delay_samples.clamp(0.0, 62.0);
            let i0 = d.floor() as usize;
            let frac = d - i0 as f32;
            let p0 = (self.write + 64 - i0) & 63;
            let p1 = (p0 + 63) & 63;
            self.ring[p0] * (1.0 - frac) + self.ring[p1] * frac
        };

        let raw_l = read_delayed(self.delays[0]);
        let raw_r = read_delayed(self.delays[1]);
        self.write = (self.write + 1) & 63;

        self.lp_l += self.low_pass[0] * (raw_l - self.lp_l);
        self.lp_r += self.low_pass[1] * (raw_r - self.lp_r);

        (self.lp_l * self.gains[0], self.lp_r * self.gains[1])
    }

    pub(super) fn refresh_coefficients(&mut self, side: f32, forward: f32, up: f32) {
        let abs_side = side.abs();
        let theta = abs_side.asin();
        let itd_samples = (0.0875 / 343.0) * (theta + abs_side) * self.rate;
        self.delays = if side >= 0.0 {
            [itd_samples, 0.0]
        } else {
            [0.0, itd_samples]
        };

        let rear = (-forward).max(0.0);
        let shadow_l = side.max(0.0);
        let shadow_r = (-side).max(0.0);
        let alpha_for = |shadow: f32| -> f32 {
            let shadow_hz = 18_000.0 * (1.6 / 18.0f32).powf(shadow);
            let rear_hz = 18_000.0 * (3.8 / 18.0f32).powf(rear);
            let elev_scale = 1.0 + 0.12 * up;
            let fc = (shadow_hz.min(rear_hz) * elev_scale).clamp(1_200.0, self.rate * 0.45);
            let rc = 1.0 / (std::f32::consts::TAU * fc);
            let dt = 1.0 / self.rate;
            (dt / (rc + dt)).clamp(0.02, 1.0)
        };
        self.low_pass = [alpha_for(shadow_l), alpha_for(shadow_r)];
        let rear_gain = 1.0 - 0.12 * rear;
        self.gains = [
            (1.0 - 0.42 * shadow_l) * rear_gain,
            (1.0 - 0.42 * shadow_r) * rear_gain,
        ];
        self.coefficient_dir = Some([side, forward, up]);
    }
}

