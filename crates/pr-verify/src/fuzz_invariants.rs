use pr_math::{Aabb, Segment, SplitMix64, Vec3, swept_sphere_aabb};
use pr_pulse::{PlayerInputFrame, PulsePhysicsConfig, ScopeSettings, SimulationWorld};
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FuzzInvariantReport {
    pub samples_tested: usize,
    pub thin_obstacle_catches: usize,
    pub all_finite: bool,
    pub all_passed: bool,
}

/// Fuzzes deterministic swept collision and simulation stepping over `samples` randomized
/// thin-plate shots and aim angles, enforcing finite coordinates and zero tunneling.
pub fn run_deterministic_fuzz_invariants(
    level: &LevelManifest,
    samples: usize,
    seed: u64,
) -> FuzzInvariantReport {
    let mut rng = SplitMix64::new(seed ^ 0xF022_7711);
    let mut thin_obstacle_catches = 0usize;
    let mut all_finite = true;

    // 1. Randomized thin-plate swept collision checks (thickness 0.04 U).
    let thin = Aabb::new(Vec3::new(-4.0, 0.0, -15.02), Vec3::new(4.0, 8.0, -14.98));
    for _ in 0..samples {
        let x0 = rng.range_f64(-3.5, 3.5);
        let y0 = rng.range_f64(0.5, 7.5);
        let z0 = rng.range_f64(-10.0, 0.0);
        let z1 = rng.range_f64(-30.0, -18.0);
        let seg = Segment::new(Vec3::new(x0, y0, z0), Vec3::new(x0, y0, z1));
        if let Some(hit) = swept_sphere_aabb(seg, 0.14, thin) {
            thin_obstacle_catches += 1;
            if !hit.point.is_finite() || !hit.normal.is_finite() {
                all_finite = false;
            }
        } else {
            all_finite = false;
        }
    }

    // 2. Randomized pulse firing frames inside SimulationWorld.
    let cfg = PulsePhysicsConfig::default();
    let settings = ScopeSettings::default();
    if let Ok(mut world) = SimulationWorld::new(level.clone(), cfg, settings) {
        for t in 0..60u32 {
            let f = PlayerInputFrame {
                tick: t,
                move_forward: rng.range_f64(-1.0, 1.0),
                move_right: rng.range_f64(-1.0, 1.0),
                fire_pulse: t % 20 == 0,
                absolute_yaw: Some(rng.range_f64(-0.6, 0.6)),
                absolute_pitch: Some(rng.range_f64(-0.2, 0.35)),
                ..Default::default()
            };
            world.step_tick(&f);
            if !world.player.position.is_finite() {
                all_finite = false;
            }
        }
    } else {
        all_finite = false;
    }

    let all_passed = all_finite && thin_obstacle_catches == samples;
    FuzzInvariantReport {
        samples_tested: samples,
        thin_obstacle_catches,
        all_finite,
        all_passed,
    }
}
