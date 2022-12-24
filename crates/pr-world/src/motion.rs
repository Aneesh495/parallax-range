use pr_math::{Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Periodic deterministic trajectory evaluator for moving drones, oscillating plates,
/// swaying banners, and rotating survey reflectors.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum PeriodicWaveform {
    Static,
    /// Linear shuttle between `origin - amplitude` and `origin + amplitude`.
    LinearShuttle {
        amplitude: Vec3,
        period_ticks: u32,
        phase_ticks: u32,
    },
    /// Planar/tilted elliptical orbit around `origin`.
    EllipticalOrbit {
        radius_a: Vec3,
        radius_b: Vec3,
        period_ticks: u32,
        phase_ticks: u32,
    },
    /// Figure-eight Lissajous oscillation.
    FigureEight {
        amplitude_x: Vec3,
        amplitude_y: Vec3,
        period_ticks: u32,
        phase_ticks: u32,
    },
    /// Wind-driven pendulum sway around an anchor pivot.
    PendulumSway {
        axis: Vec3,
        max_angle_rad: f64,
        arm_offset: Vec3,
        period_ticks: u32,
        phase_ticks: u32,
    },
    /// Stepwise dwell schedule alternating between rest offsets.
    DwellShuttle {
        offset: Vec3,
        move_ticks: u32,
        dwell_ticks: u32,
        phase_ticks: u32,
    },
}

/// Periodic motion specification plus optional angular spin around local axis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PeriodicTrack {
    pub waveform: PeriodicWaveform,
    pub spin_axis: Vec3,
    pub spin_rad_per_tick: f64,
}

impl Default for PeriodicTrack {
    fn default() -> Self {
        Self {
            waveform: PeriodicWaveform::Static,
            spin_axis: Vec3::UNIT_Y,
            spin_rad_per_tick: 0.0,
        }
    }
}

impl PeriodicTrack {
    pub fn evaluate_offset(&self, tick_f: f64) -> Vec3 {
        match &self.waveform {
            PeriodicWaveform::Static => Vec3::ZERO,
            PeriodicWaveform::LinearShuttle {
                amplitude,
                period_ticks,
                phase_ticks,
            } => {
                let p = (*period_ticks).max(1) as f64;
                let angle = std::f64::consts::TAU * ((tick_f + *phase_ticks as f64) / p);
                *amplitude * angle.sin()
            }
            PeriodicWaveform::EllipticalOrbit {
                radius_a,
                radius_b,
                period_ticks,
                phase_ticks,
            } => {
                let p = (*period_ticks).max(1) as f64;
                let angle = std::f64::consts::TAU * ((tick_f + *phase_ticks as f64) / p);
                *radius_a * angle.cos() + *radius_b * angle.sin()
            }
            PeriodicWaveform::FigureEight {
                amplitude_x,
                amplitude_y,
                period_ticks,
                phase_ticks,
            } => {
                let p = (*period_ticks).max(1) as f64;
                let angle = std::f64::consts::TAU * ((tick_f + *phase_ticks as f64) / p);
                *amplitude_x * angle.sin() + *amplitude_y * (2.0 * angle).sin()
            }
            PeriodicWaveform::PendulumSway {
                axis,
                max_angle_rad,
                arm_offset,
                period_ticks,
                phase_ticks,
            } => {
                let p = (*period_ticks).max(1) as f64;
                let theta =
                    *max_angle_rad * (std::f64::consts::TAU * ((tick_f + *phase_ticks as f64) / p)).sin();
                let q = Quat::from_axis_angle(*axis, theta);
                q.rotate_vec3(*arm_offset) - *arm_offset
            }
            PeriodicWaveform::DwellShuttle {
                offset,
                move_ticks,
                dwell_ticks,
                phase_ticks,
            } => {
                let m = (*move_ticks).max(1) as f64;
                let d = *dwell_ticks as f64;
                let half_cycle = m + d;
                let full_cycle = half_cycle * 2.0;
                let t = (tick_f + *phase_ticks as f64).rem_euclid(full_cycle);
                let alpha = if t < m {
                    smoothstep(t / m)
                } else if t < half_cycle {
                    1.0
                } else if t < half_cycle + m {
                    1.0 - smoothstep((t - half_cycle) / m)
                } else {
                    0.0
                };
                *offset * alpha
            }
        }
    }

    pub fn evaluate_rotation(&self, base_rot: Quat, tick_f: f64) -> Quat {
        let mut rot = base_rot;
        if let PeriodicWaveform::PendulumSway {
            axis,
            max_angle_rad,
            period_ticks,
            phase_ticks,
            ..
        } = &self.waveform
        {
            let p = (*period_ticks).max(1) as f64;
            let theta =
                *max_angle_rad * (std::f64::consts::TAU * ((tick_f + *phase_ticks as f64) / p)).sin();
            rot = Quat::from_axis_angle(*axis, theta).mul(rot);
        }
        if self.spin_rad_per_tick.abs() > 1e-12 && self.spin_axis.length_sq() > 1e-12 {
            let spin = Quat::from_axis_angle(self.spin_axis, self.spin_rad_per_tick * tick_f);
            rot = spin.mul(rot);
        }
        rot.normalized()
    }
}

/// Waypoint along a trigger-activated scripted mechanical route.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScriptedWaypoint {
    pub tick_offset: u32,
    pub position_offset: Vec3,
    pub rotation_offset: Quat,
}

/// Mechanical rail or gantry route triggered by a start gate or power switch.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScriptedRoute {
    pub id: String,
    pub trigger_source_id: String,
    pub loop_after_trigger: bool,
    pub total_duration_ticks: u32,
    pub waypoints: Vec<ScriptedWaypoint>,
}

impl ScriptedRoute {
    /// Evaluates scripted offset & rotation given ticks elapsed since activation (`None` = unstarted).
    pub fn evaluate(&self, elapsed_ticks_since_trigger: Option<f64>) -> (Vec3, Quat) {
        let Some(raw_t) = elapsed_ticks_since_trigger else {
            return (Vec3::ZERO, Quat::IDENTITY);
        };
        if self.waypoints.is_empty() {
            return (Vec3::ZERO, Quat::IDENTITY);
        }
        let dur = self.total_duration_ticks.max(1) as f64;
        let t = if self.loop_after_trigger {
            raw_t.rem_euclid(dur)
        } else {
            raw_t.clamp(0.0, dur)
        };

        let mut prev = &self.waypoints[0];
        if t <= prev.tick_offset as f64 {
            return (prev.position_offset, prev.rotation_offset);
        }
        for next in &self.waypoints[1..] {
            if t <= next.tick_offset as f64 {
                let span = (next.tick_offset.saturating_sub(prev.tick_offset)).max(1) as f64;
                let u = smoothstep(((t - prev.tick_offset as f64) / span).clamp(0.0, 1.0));
                return (
                    prev.position_offset.lerp(next.position_offset, u),
                    prev.rotation_offset.slerp(next.rotation_offset, u),
                );
            }
            prev = next;
        }
        (prev.position_offset, prev.rotation_offset)
    }
}

#[inline]
fn smoothstep(t: f64) -> f64 {
    let x = t.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}
