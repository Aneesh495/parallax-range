use crate::vec::Vec3;
use serde::{Deserialize, Serialize};

/// Interpolation easing curve between camera timeline keyframes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EasingCurve {
    Linear,
    SmoothStep,
    CatmullRom,
}

/// Keyframe on a reusable camera timeline for flythroughs, replay overlays, and benchmark scenes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraKeyframe {
    pub tick: u32,
    pub position: Vec3,
    pub look_at: Vec3,
    pub fov_deg: f64,
    pub focal_distance_u: f64,
    pub dof_aperture: f64,
    pub easing: EasingCurve,
}

/// Evaluated camera pose at an arbitrary fractional tick.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraSample {
    pub tick_f: f64,
    pub position: Vec3,
    pub look_at: Vec3,
    pub fov_deg: f64,
    pub focal_distance_u: f64,
    pub dof_aperture: f64,
}

/// Reusable keyframe camera timeline supporting cubic Catmull-Rom splines and smoothstep transitions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CameraTimeline {
    pub id: String,
    pub loop_playback: bool,
    pub keyframes: Vec<CameraKeyframe>,
}

impl CameraTimeline {
    pub fn new(id: impl Into<String>, loop_playback: bool, mut keyframes: Vec<CameraKeyframe>) -> Self {
        keyframes.sort_by_key(|k| k.tick);
        Self {
            id: id.into(),
            loop_playback,
            keyframes,
        }
    }

    pub fn duration_ticks(&self) -> u32 {
        self.keyframes.last().map(|k| k.tick).unwrap_or(0)
    }

    pub fn sample(&self, tick_f: f64) -> Option<CameraSample> {
        if self.keyframes.is_empty() {
            return None;
        }
        if self.keyframes.len() == 1 {
            let k = &self.keyframes[0];
            return Some(CameraSample {
                tick_f,
                position: k.position,
                look_at: k.look_at,
                fov_deg: k.fov_deg,
                focal_distance_u: k.focal_distance_u,
                dof_aperture: k.dof_aperture,
            });
        }

        let max_t = self.duration_ticks() as f64;
        let t = if self.loop_playback && max_t > 0.0 {
            tick_f.rem_euclid(max_t)
        } else {
            tick_f.clamp(self.keyframes[0].tick as f64, max_t)
        };

        let mut seg_idx = 0usize;
        for i in 0..self.keyframes.len() - 1 {
            if t >= self.keyframes[i].tick as f64 && t <= self.keyframes[i + 1].tick as f64 {
                seg_idx = i;
                break;
            }
        }

        let k1 = &self.keyframes[seg_idx];
        let k2 = &self.keyframes[seg_idx + 1];
        let span = (k2.tick - k1.tick).max(1) as f64;
        let u = ((t - k1.tick as f64) / span).clamp(0.0, 1.0);

        let (position, look_at) = match k1.easing {
            EasingCurve::Linear => (k1.position.lerp(k2.position, u), k1.look_at.lerp(k2.look_at, u)),
            EasingCurve::SmoothStep => {
                let s = u * u * (3.0 - 2.0 * u);
                (k1.position.lerp(k2.position, s), k1.look_at.lerp(k2.look_at, s))
            }
            EasingCurve::CatmullRom => {
                let k0 = if seg_idx > 0 {
                    &self.keyframes[seg_idx - 1]
                } else {
                    k1
                };
                let k3 = if seg_idx + 2 < self.keyframes.len() {
                    &self.keyframes[seg_idx + 2]
                } else {
                    k2
                };
                (
                    catmull_rom_vec3(k0.position, k1.position, k2.position, k3.position, u),
                    catmull_rom_vec3(k0.look_at, k1.look_at, k2.look_at, k3.look_at, u),
                )
            }
        };

        let s = u * u * (3.0 - 2.0 * u);
        Some(CameraSample {
            tick_f: t,
            position,
            look_at,
            fov_deg: k1.fov_deg + (k2.fov_deg - k1.fov_deg) * s,
            focal_distance_u: k1.focal_distance_u + (k2.focal_distance_u - k1.focal_distance_u) * s,
            dof_aperture: k1.dof_aperture + (k2.dof_aperture - k1.dof_aperture) * s,
        })
    }
}

fn catmull_rom_vec3(p0: Vec3, p1: Vec3, p2: Vec3, p3: Vec3, t: f64) -> Vec3 {
    let t2 = t * t;
    let t3 = t2 * t;
    (p1 * 2.0
        + (p2 - p0) * t
        + (p0 * 2.0 - p1 * 5.0 + p2 * 4.0 - p3) * t2
        + (-p0 + p1 * 3.0 - p2 * 3.0 + p3) * t3)
        * 0.5
}
