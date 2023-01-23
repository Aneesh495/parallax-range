use pr_math::{Vec3, Xorshift64, yaw_pitch_from_direction};
use pr_pulse::{
    PlayerInputFrame, PulsePhysicsConfig, PulseStopReason, ScopeSettings, SimulationWorld,
    target_scripted_pose,
};
use pr_world::{LevelManifest, TargetClass};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Taxonomy of blind-play agent errors recorded across multi-seed runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum BlindPlayErrorKind {
    SwayJitterMiss,
    WindUndercompensation,
    OccludedByCoverOrScreen,
    GateTimingMiss,
    InsufficientBounce,
    NavigationTimeout,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlindPlayConfig {
    pub max_ticks: u32,
    pub aim_jitter_rad: f64,
    pub wind_estimate_gain: f64,
    pub lead_estimate_scale: f64,
}

impl Default for BlindPlayConfig {
    fn default() -> Self {
        Self {
            max_ticks: 900,
            aim_jitter_rad: 0.0045,
            wind_estimate_gain: 0.88,
            lead_estimate_scale: 0.92,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlindPlayTrialOutcome {
    pub level_id: String,
    pub seed: u64,
    pub completed: bool,
    pub elapsed_ticks: u32,
    pub shots_fired: u32,
    pub errors: BTreeMap<BlindPlayErrorKind, u32>,
    pub assists_used: Vec<String>,
}

/// Executes a single blind-play attempt without reading any authored reference plan.
/// The agent observes only live simulation state, estimates wind/drop/lead with human-like
/// jitter, repositions across safe decks if shots are occluded, and walks to the exit once unlocked.
pub fn run_blind_play_trial(
    level: &LevelManifest,
    seed: u64,
    bp_cfg: &BlindPlayConfig,
    settings: &ScopeSettings,
) -> BlindPlayTrialOutcome {
    let mut rng = Xorshift64::new(seed ^ 0xB11D_0001);
    let phys_cfg = PulsePhysicsConfig::default();
    let mut world = SimulationWorld::new(level.clone(), phys_cfg, settings.clone())
        .expect("level validates");
    let mut errors: BTreeMap<BlindPlayErrorKind, u32> = BTreeMap::new();
    let mut last_trace_checked = 0usize;

    let mut assists_used = Vec::new();
    if settings.reduced_shake {
        assists_used.push("reduced_shake".into());
    }
    if settings.aim_assist_snap {
        assists_used.push("aim_assist_snap".into());
    }
    if settings.extended_window_assist {
        assists_used.push("extended_window_assist".into());
    }
    if settings.high_contrast_reticle {
        assists_used.push("high_contrast_reticle".into());
    }

    let mut step_target_idx = 0usize;
    let mut lateral_explore_phase = 0u32;

    while world.tick < bp_cfg.max_ticks && !world.completed && world.failed_reason.is_none() {
        // Inspect newly terminated pulse traces for diagnostic error taxonomy.
        while last_trace_checked < world.pulse_traces.len() {
            let tr = &world.pulse_traces[last_trace_checked];
            if let Some(reason) = &tr.stop_reason {
                match reason {
                    PulseStopReason::OccludedObstacle(_) | PulseStopReason::OccludedScreen(_) => {
                        *errors.entry(BlindPlayErrorKind::OccludedByCoverOrScreen).or_default() += 1;
                        lateral_explore_phase = 18;
                    }
                    PulseStopReason::RejectedTarget { reason, .. } => {
                        if reason.contains("window") || reason.contains("gate") {
                            *errors.entry(BlindPlayErrorKind::GateTimingMiss).or_default() += 1;
                        } else if reason.contains("bounce") {
                            *errors.entry(BlindPlayErrorKind::InsufficientBounce).or_default() += 1;
                        }
                    }
                    PulseStopReason::OutOfBounds | PulseStopReason::ExpiredTicks => {
                        if level.weather.base_wind.length() > 1.0 {
                            *errors.entry(BlindPlayErrorKind::WindUndercompensation).or_default() += 1;
                        } else {
                            *errors.entry(BlindPlayErrorKind::SwayJitterMiss).or_default() += 1;
                        }
                    }
                    _ => {}
                }
                last_trace_checked += 1;
            } else {
                break;
            }
        }

        let exit_open = world
            .level
            .objective_dag
            .is_exit_unlocked(&world.activated_targets, world.noncontact_violated);

        if exit_open {
            let dx = world.level.exit.center.x - world.player.position.x;
            let dz = world.level.exit.center.z - world.player.position.z;
            let dir = Vec3::new(dx, 0.0, dz).normalized();
            let (yaw, _) = yaw_pitch_from_direction(dir);
            let jump = world.player.on_ground && dz.abs() > 3.0 && world.tick % 45 == 0;
            world.step_tick(&PlayerInputFrame {
                tick: world.tick,
                move_forward: 1.0,
                sprint: true,
                jump,
                absolute_yaw: Some(yaw),
                absolute_pitch: Some(0.0),
                ..Default::default()
            });
            continue;
        }

        // Select next unactivated priority target (PowerSwitch -> Gate -> Reflector -> Required).
        let candidates: Vec<_> = world
            .level
            .targets
            .iter()
            .filter(|t| {
                !t.optional
                    && (!world.activated_targets.contains(&t.id)
                        || t.class == TargetClass::SurveyReflector)
            })
            .collect();

        if candidates.is_empty() {
            world.step_tick(&PlayerInputFrame {
                tick: world.tick,
                ..Default::default()
            });
            continue;
        }

        // Prioritize switches/gates/reflectors first before sensors with prerequisites.
        let chosen = candidates
            .iter()
            .find(|t| {
                matches!(
                    t.class,
                    TargetClass::PowerSwitch | TargetClass::DelayedCausalTrigger
                ) && !world.activated_targets.contains(&t.id)
            })
            .or_else(|| {
                candidates
                    .iter()
                    .find(|t| t.starts_gate_id.is_some() && !world.activated_targets.contains(&t.id))
            })
            .or_else(|| {
                candidates
                    .iter()
                    .find(|t| t.class == TargetClass::SurveyReflector && step_target_idx % 2 == 0)
            })
            .unwrap_or_else(|| &candidates[step_target_idx % candidates.len()]);

        // Wait on firing cooldown or lateral sidestep when occluded.
        if lateral_explore_phase > 0 {
            lateral_explore_phase -= 1;
            // Stay safely on current platform boundaries.
            let move_r = if (world.tick / 30) % 2 == 0 { 0.8 } else { -0.8 };
            world.step_tick(&PlayerInputFrame {
                tick: world.tick,
                move_right: move_r,
                hold_breath: true,
                ..Default::default()
            });
            continue;
        }

        if world.player.fire_cooldown_ticks > 0 {
            world.step_tick(&PlayerInputFrame {
                tick: world.tick,
                hold_breath: true,
                ..Default::default()
            });
            continue;
        }

        // Blind-play physical lead & wind heuristic (no reference trace).
        let eye = world.player.eye_position(world.config.player_eye_height_u);
        let (s_off0, s_rot0) = target_scripted_pose(
            &world.level,
            chosen,
            world.tick as f64,
            &world.gate_start_ticks,
        );
        let (p0, _) = chosen.world_pose(world.tick as f64, s_off0, s_rot0);
        let dist = eye.distance(p0);
        let flight_t = dist / world.config.pulse_speed_u_per_t;
        let lead_ticks = (flight_t * 60.0 * bp_cfg.lead_estimate_scale).round();

        let (s_off1, s_rot1) = target_scripted_pose(
            &world.level,
            chosen,
            world.tick as f64 + lead_ticks,
            &world.gate_start_ticks,
        );
        let (p1, _) = chosen.world_pose(world.tick as f64 + lead_ticks, s_off1, s_rot1);

        let drop_comp = 0.5 * world.config.pulse_gravity_u_per_t2 * flight_t * flight_t;
        let wind_comp = world.level.weather.base_wind * (0.5 * flight_t * flight_t * bp_cfg.wind_estimate_gain);
        let aim_pt = p1 + Vec3::new(-wind_comp.x, drop_comp - wind_comp.y, -wind_comp.z);

        let (base_yaw, base_pitch) = yaw_pitch_from_direction((aim_pt - eye).normalized());
        let jitter_scale = if settings.reduced_shake { 0.45 } else { 1.0 };
        let jitter_yaw = rng.signed_f64() * bp_cfg.aim_jitter_rad * jitter_scale;
        let jitter_pitch = rng.signed_f64() * bp_cfg.aim_jitter_rad * jitter_scale;

        world.step_tick(&PlayerInputFrame {
            tick: world.tick,
            hold_breath: true,
            fire_pulse: true,
            absolute_yaw: Some(base_yaw + jitter_yaw),
            absolute_pitch: Some((base_pitch + jitter_pitch).clamp(-1.42, 1.42)),
            ..Default::default()
        });
        step_target_idx += 1;
    }

    if !world.completed {
        *errors.entry(BlindPlayErrorKind::NavigationTimeout).or_default() += 1;
    }

    BlindPlayTrialOutcome {
        level_id: level.id.clone(),
        seed,
        completed: world.completed,
        elapsed_ticks: world.completion_tick.unwrap_or(world.tick),
        shots_fired: world.shots_fired,
        errors,
        assists_used,
    }
}
