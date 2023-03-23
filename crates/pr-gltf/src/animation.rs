use pr_math::DT_T;
use pr_world::{PeriodicWaveform, TargetEntity};
use serde::{Deserialize, Serialize};

/// Sampled glTF 2.0 keyframe track exported for periodic moving targets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GltfAnimationTrack {
    pub target_node_name: String,
    pub times_sec: Vec<f32>,
    pub translations: Vec<[f32; 3]>,
    pub rotations: Vec<[f32; 4]>,
}

/// Samples a `TargetEntity`'s periodic motion over one cycle into glTF animation keyframes.
pub fn sample_target_animation_track(
    target: &TargetEntity,
    sample_count: usize,
) -> Option<GltfAnimationTrack> {
    let period_ticks = match &target.periodic_track.waveform {
        PeriodicWaveform::Static if target.periodic_track.spin_rad_per_tick.abs() < 1e-9 => {
            return None;
        }
        PeriodicWaveform::Static => 120,
        PeriodicWaveform::LinearShuttle { period_ticks, .. }
        | PeriodicWaveform::EllipticalOrbit { period_ticks, .. }
        | PeriodicWaveform::FigureEight { period_ticks, .. }
        | PeriodicWaveform::PendulumSway { period_ticks, .. } => (*period_ticks).max(12),
        PeriodicWaveform::DwellShuttle {
            move_ticks,
            dwell_ticks,
            ..
        } => ((*move_ticks + *dwell_ticks) * 2).max(12),
    };

    let count = sample_count.max(4);
    let mut times_sec = Vec::with_capacity(count + 1);
    let mut translations = Vec::with_capacity(count + 1);
    let mut rotations = Vec::with_capacity(count + 1);

    for i in 0..=count {
        let tick_f = (i as f64 / count as f64) * period_ticks as f64;
        let (pos, rot) = target.world_pose(tick_f, pr_math::Vec3::ZERO, pr_math::Quat::IDENTITY);
        times_sec.push((tick_f * DT_T) as f32);
        translations.push(pos.to_f32_array());
        rotations.push(rot.to_f32_array());
    }

    Some(GltfAnimationTrack {
        target_node_name: target.id.clone(),
        times_sec,
        translations,
        rotations,
    })
}
