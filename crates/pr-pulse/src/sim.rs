use crate::config::{PlayerInputFrame, PulsePhysicsConfig, ScopeSettings};
use crate::optics::{HashSetSnapshot, PulseHitOutcome, PulseTrace, PulseTrajectoryPoint, ActivePulse, step_pulse_one_tick, target_scripted_pose};
use crate::sway::{ScopeSwayState, compute_aim_ray};
use pr_math::{Aabb, CanonicalHasher, DT_T, Vec3, direction_from_yaw_pitch};
use pr_world::{LevelManifest, TargetClass, validate_level};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SimulationError {
    #[error("level failed validation: {0}")]
    InvalidLevel(#[from] pr_world::LevelValidationError),
    #[error("invalid physics config: {0}")]
    InvalidConfig(#[from] crate::config::ConfigError),
}

/// First-person player kinematic state in elevated city world units `U`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw_rad: f64,
    pub pitch_rad: f64,
    pub on_ground: bool,
    pub fire_cooldown_ticks: u32,
}

impl PlayerState {
    pub fn eye_position(&self, eye_height: f64) -> Vec3 {
        self.position + Vec3::new(0.0, eye_height, 0.0)
    }
}

/// Pending delayed causal pulse emission queued by hitting a `DelayedCausalTrigger`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingDelayedEmission {
    pub source_target_id: String,
    pub emit_at_tick: u32,
    pub origin: Vec3,
    pub velocity: Vec3,
    pub gravity_scale: f64,
}

/// Auditable simulation event emitted on state transitions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimEvent {
    pub tick: u32,
    pub kind: String,
    pub detail: String,
}

/// Complete deterministic simulation state for one Parallax Range level session.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SimulationWorld {
    pub level: LevelManifest,
    pub config: PulsePhysicsConfig,
    pub settings: ScopeSettings,
    pub tick: u32,
    pub player: PlayerState,
    pub sway: ScopeSwayState,
    pub active_pulses: Vec<ActivePulse>,
    pub pending_delayed: Vec<PendingDelayedEmission>,
    pub activated_targets: HashSet<String>,
    pub optional_collectibles_hit: HashSet<String>,
    pub gate_start_ticks: HashMap<String, u32>,
    pub screen_states: HashMap<String, bool>,
    pub field_states: HashMap<String, bool>,
    pub shots_fired: u32,
    pub shots_hit: u32,
    pub noncontact_violated: bool,
    pub completed: bool,
    pub completion_tick: Option<u32>,
    pub failed_reason: Option<String>,
    pub pulse_traces: Vec<PulseTrace>,
    pub events: Vec<SimEvent>,
    next_pulse_id: u32,
}

impl SimulationWorld {
    pub fn new(
        level: LevelManifest,
        config: PulsePhysicsConfig,
        settings: ScopeSettings,
    ) -> Result<Self, SimulationError> {
        config.validate()?;
        validate_level(&level)?;

        let mut screen_states = HashMap::new();
        for s in &level.screens {
            screen_states.insert(s.id.clone(), s.initially_active);
        }
        let mut field_states = HashMap::new();
        for f in &level.refracting_fields {
            field_states.insert(f.id.clone(), f.initially_active);
        }

        let player = PlayerState {
            position: level.spawn.position,
            velocity: Vec3::ZERO,
            yaw_rad: level.spawn.yaw_rad,
            pitch_rad: level.spawn.pitch_rad,
            on_ground: true,
            fire_cooldown_ticks: 0,
        };

        Ok(Self {
            level,
            config,
            settings,
            tick: 0,
            player,
            sway: ScopeSwayState::default(),
            active_pulses: Vec::new(),
            pending_delayed: Vec::new(),
            activated_targets: HashSet::new(),
            optional_collectibles_hit: HashSet::new(),
            gate_start_ticks: HashMap::new(),
            screen_states,
            field_states,
            shots_fired: 0,
            shots_hit: 0,
            noncontact_violated: false,
            completed: false,
            completion_tick: None,
            failed_reason: None,
            pulse_traces: Vec::new(),
            events: Vec::new(),
            next_pulse_id: 1,
        })
    }

    pub fn remaining_capacitor(&self) -> Option<u32> {
        self.level
            .difficulty
            .pulse_capacitor_limit
            .map(|cap| cap.saturating_sub(self.shots_fired))
    }

    /// Steps the entire simulation deterministically by one 60 Hz tick.
    pub fn step_tick(&mut self, input: &PlayerInputFrame) {
        if self.completed || self.failed_reason.is_some() {
            return;
        }

        // 1. Update optics settings from player input.
        if input.cycle_zoom {
            self.settings.zoom = self.settings.zoom.next();
        }
        if input.zero_delta_mrad.abs() > 1e-9 {
            self.settings.zero_elevation_mrad =
                (self.settings.zero_elevation_mrad + input.zero_delta_mrad).clamp(-40.0, 80.0);
        }
        if input.focal_delta_u.abs() > 1e-9 {
            self.settings.dof_focal_distance_u =
                (self.settings.dof_focal_distance_u + input.focal_delta_u).clamp(4.0, 240.0);
        }

        // 2. Aim orientation (supports absolute override for replays/agents or scaled deltas).
        if let Some(abs_yaw) = input.absolute_yaw {
            self.player.yaw_rad = abs_yaw;
        } else {
            self.player.yaw_rad += input.yaw_delta * self.settings.aim_sensitivity;
        }
        if let Some(abs_pitch) = input.absolute_pitch {
            self.player.pitch_rad = abs_pitch.clamp(-1.45, 1.45);
        } else {
            self.player.pitch_rad =
                (self.player.pitch_rad + input.pitch_delta * self.settings.aim_sensitivity).clamp(-1.45, 1.45);
        }

        // 3. Player rooftop locomotion and platform collision resolution.
        self.step_player_locomotion(input);
        if self.failed_reason.is_some() {
            self.tick += 1;
            return;
        }

        // 4. Camera sway & breath stabilization.
        let horizontal_speed =
            Vec3::new(self.player.velocity.x, 0.0, self.player.velocity.z).length();
        self.sway.step(
            self.tick,
            input.hold_breath,
            horizontal_speed,
            &self.level.weather,
            &self.settings,
        );

        // 5. Release delayed causal emissions scheduled for this tick.
        let mut due = Vec::new();
        let mut keep = Vec::new();
        for p in self.pending_delayed.drain(..) {
            if p.emit_at_tick <= self.tick {
                due.push(p);
            } else {
                keep.push(p);
            }
        }
        self.pending_delayed = keep;
        for em in due {
            self.spawn_pulse(em.origin, em.velocity, em.gravity_scale, true);
            self.events.push(SimEvent {
                tick: self.tick,
                kind: "DelayedCausalEmission".into(),
                detail: em.source_target_id,
            });
        }

        // 6. Fire player pulse if requested, off cooldown, and capacitor allows.
        if self.player.fire_cooldown_ticks > 0 {
            self.player.fire_cooldown_ticks -= 1;
        }
        if input.fire_pulse && self.player.fire_cooldown_ticks == 0 {
            let cap_ok = self
                .level
                .difficulty
                .pulse_capacitor_limit
                .map(|c| self.shots_fired < c)
                .unwrap_or(true);
            if cap_ok {
                let eye = self.player.eye_position(self.config.player_eye_height_u);
                let mut ray = compute_aim_ray(
                    eye,
                    self.player.yaw_rad,
                    self.player.pitch_rad,
                    &self.sway,
                    &self.settings,
                    &self.config,
                );
                if self.settings.aim_assist_snap {
                    ray.dir = self.apply_aim_assist_snap(ray.origin, ray.dir);
                }
                let muzzle = ray.origin + ray.dir * 0.45;
                let vel = ray.dir * self.config.pulse_speed_u_per_t;
                self.spawn_pulse(muzzle, vel, 1.0, false);
                self.shots_fired += 1;
                self.player.fire_cooldown_ticks = self.config.fire_cooldown_ticks;
                self.sway.add_fire_recoil(&self.settings);
                self.events.push(SimEvent {
                    tick: self.tick,
                    kind: "PulseFired".into(),
                    detail: format!("shot={}", self.shots_fired),
                });
            } else {
                self.events.push(SimEvent {
                    tick: self.tick,
                    kind: "CapacitorEmpty".into(),
                    detail: "no pulse charge remaining".into(),
                });
            }
        }

        // 7. Advance all in-flight pulses through swept continuous collision & occlusion.
        let mut still_active = Vec::new();
        let mut pending_activations = Vec::new();
        let mut pulses = std::mem::take(&mut self.active_pulses);

        for mut pulse in pulses.drain(..) {
            let idx = pulse.trace_index;
            let snapshot = HashSetSnapshot(&self.activated_targets);
            let outcomes = step_pulse_one_tick(
                &mut pulse,
                &mut self.pulse_traces[idx],
                &self.level,
                &self.config,
                self.tick,
                &self.screen_states,
                &self.field_states,
                &self.gate_start_ticks,
                &snapshot,
                self.settings.extended_window_assist,
            );
            for out in outcomes {
                match out {
                    PulseHitOutcome::Reflected { target_id, .. } => {
                        self.events.push(SimEvent {
                            tick: self.tick,
                            kind: "PulseReflected".into(),
                            detail: target_id,
                        });
                    }
                    PulseHitOutcome::Activated { target_id, .. } => {
                        pending_activations.push(target_id);
                    }
                    PulseHitOutcome::Rejected { target_id, reason } => {
                        self.events.push(SimEvent {
                            tick: self.tick,
                            kind: "TargetRejected".into(),
                            detail: format!("{target_id}: {reason}"),
                        });
                    }
                }
            }
            if self.pulse_traces[idx].stop_reason.is_none() {
                still_active.push(pulse);
            }
        }
        self.active_pulses = still_active;

        for tid in pending_activations {
            self.apply_target_activation(&tid);
        }

        // 8. Check playable exit beacon completion.
        let exit_unlocked = self
            .level
            .objective_dag
            .is_exit_unlocked(&self.activated_targets, self.noncontact_violated);
        if exit_unlocked {
            let exit_box = self.level.exit.aabb();
            let player_center = self.player.position + Vec3::new(0.0, 0.9, 0.0);
            if exit_box.contains_point(player_center) {
                self.completed = true;
                self.completion_tick = Some(self.tick);
                self.events.push(SimEvent {
                    tick: self.tick,
                    kind: "LevelCompleted".into(),
                    detail: format!("exit_reached_at_tick={}", self.tick),
                });
            }
        }

        self.tick += 1;
    }

    fn spawn_pulse(
        &mut self,
        origin: Vec3,
        velocity: Vec3,
        gravity_scale: f64,
        is_delayed_emission: bool,
    ) {
        let pulse_id = self.next_pulse_id;
        self.next_pulse_id += 1;
        let trace_index = self.pulse_traces.len();
        self.pulse_traces.push(PulseTrace {
            pulse_id,
            fired_tick: self.tick,
            origin,
            initial_velocity: velocity,
            zero_elevation_mrad: self.settings.zero_elevation_mrad,
            focal_distance_u: self.settings.dof_focal_distance_u,
            is_delayed_emission,
            points: vec![PulseTrajectoryPoint {
                tick_f: self.tick as f64,
                position: origin,
                velocity,
                inside_refracting_field: None,
            }],
            bounces: Vec::new(),
            occlusions: Vec::new(),
            hit_targets: Vec::new(),
            stop_reason: None,
        });
        self.active_pulses.push(ActivePulse {
            id: pulse_id,
            position: origin,
            velocity,
            age_ticks: 0,
            bounces: 0,
            gravity_scale,
            last_reflector_id: None,
            trace_index,
        });
    }

    fn apply_target_activation(&mut self, target_id: &str) {
        let Some(target) = self.level.targets.iter().find(|t| t.id == target_id).cloned() else {
            return;
        };
        if !target.optional {
            self.shots_hit += 1;
        } else if self.optional_collectibles_hit.insert(target.id.clone()) {
            self.shots_hit += 1;
        }
        self.activated_targets.insert(target.id.clone());

        if let Some(gate_id) = &target.starts_gate_id {
            self.gate_start_ticks.insert(gate_id.clone(), self.tick);
            self.events.push(SimEvent {
                tick: self.tick,
                kind: "GateStarted".into(),
                detail: gate_id.clone(),
            });
        }
        for sid in &target.toggles_screen_ids {
            let cur = self.screen_states.get(sid).copied().unwrap_or(true);
            self.screen_states.insert(sid.clone(), !cur);
            self.events.push(SimEvent {
                tick: self.tick,
                kind: "ScreenToggled".into(),
                detail: format!("{sid}={}", !cur),
            });
        }
        for fid in &target.toggles_field_ids {
            let cur = self.field_states.get(fid).copied().unwrap_or(true);
            self.field_states.insert(fid.clone(), !cur);
            self.events.push(SimEvent {
                tick: self.tick,
                kind: "FieldToggled".into(),
                detail: format!("{fid}={}", !cur),
            });
        }
        if target.class == TargetClass::DelayedCausalTrigger {
            if let Some(spec) = &target.delayed_emitter {
                let (s_off, s_rot) = target_scripted_pose(
                    &self.level,
                    &target,
                    self.tick as f64,
                    &self.gate_start_ticks,
                );
                let (pos, rot) = target.world_pose(self.tick as f64, s_off, s_rot);
                let origin = pos + rot.rotate_vec3(spec.muzzle_offset);
                let dir = rot.rotate_vec3(spec.emit_direction).normalized();
                self.pending_delayed.push(PendingDelayedEmission {
                    source_target_id: target.id.clone(),
                    emit_at_tick: self.tick + spec.delay_ticks,
                    origin,
                    velocity: dir * spec.emit_speed,
                    gravity_scale: spec.emit_gravity_scale,
                });
            }
        }
        self.events.push(SimEvent {
            tick: self.tick,
            kind: "TargetActivated".into(),
            detail: target.id,
        });
    }

    fn apply_aim_assist_snap(&self, origin: Vec3, dir: Vec3) -> Vec3 {
        let mut best_dir = dir;
        let mut best_cos = (1.2_f64.to_radians()).cos();
        for t in &self.level.targets {
            let (s_off, s_rot) = target_scripted_pose(
                &self.level,
                t,
                self.tick as f64,
                &self.gate_start_ticks,
            );
            let (pos, _) = t.world_pose(self.tick as f64, s_off, s_rot);
            let to_target = (pos - origin).normalized();
            let c = dir.dot(to_target);
            if c > best_cos {
                best_cos = c;
                best_dir = to_target;
            }
        }
        best_dir
    }

    fn step_player_locomotion(&mut self, input: &PlayerInputFrame) {
        let forward_flat = direction_from_yaw_pitch(self.player.yaw_rad, 0.0);
        let right_flat = Vec3::new(-forward_flat.z, 0.0, forward_flat.x).normalized();

        let move_f = input.move_forward.clamp(-1.0, 1.0);
        let move_r = input.move_right.clamp(-1.0, 1.0);
        let wish = forward_flat * move_f + right_flat * move_r;
        let wish_dir = if wish.length_sq() > 1e-6 {
            wish.normalized()
        } else {
            Vec3::ZERO
        };

        let speed = if input.sprint {
            self.config.player_sprint_speed_u_per_t
        } else {
            self.config.player_walk_speed_u_per_t
        };

        self.player.velocity.x = wish_dir.x * speed;
        self.player.velocity.z = wish_dir.z * speed;

        if input.jump && self.player.on_ground {
            self.player.velocity.y = self.config.player_jump_vel_u_per_t;
            self.player.on_ground = false;
        }
        self.player.velocity.y -= self.config.player_gravity_u_per_t2 * DT_T;

        let r = self.config.player_radius_u;
        let h = 1.8;

        // Resolve X then Z then Y against walkable platforms & solid obstacles.
        let mut pos = self.player.position;
        pos.x += self.player.velocity.x * DT_T;
        self.resolve_horizontal(&mut pos, r, h);
        pos.z += self.player.velocity.z * DT_T;
        self.resolve_horizontal(&mut pos, r, h);

        let prev_y = pos.y;
        pos.y += self.player.velocity.y * DT_T;
        self.player.on_ground = false;

        let foot_aabb = Aabb::new(
            Vec3::new(pos.x - r, pos.y, pos.z - r),
            Vec3::new(pos.x + r, pos.y + h, pos.z + r),
        );

        for plat in &self.level.platforms {
            if foot_aabb.intersects_aabb(plat.bounds) {
                if prev_y >= plat.bounds.max.y - 0.35 && self.player.velocity.y <= 0.0 {
                    pos.y = plat.bounds.max.y;
                    self.player.velocity.y = 0.0;
                    self.player.on_ground = true;
                    if plat.restricted_contact && !self.noncontact_violated {
                        self.noncontact_violated = true;
                        self.events.push(SimEvent {
                            tick: self.tick,
                            kind: "NoncontactViolated".into(),
                            detail: plat.id.clone(),
                        });
                    }
                } else if prev_y + h <= plat.bounds.min.y + 0.35 && self.player.velocity.y > 0.0 {
                    pos.y = plat.bounds.min.y - h;
                    self.player.velocity.y = 0.0;
                }
            }
        }

        for obs in &self.level.obstacles {
            if obs.decorative_skyline {
                continue;
            }
            let cur_aabb = Aabb::new(
                Vec3::new(pos.x - r, pos.y, pos.z - r),
                Vec3::new(pos.x + r, pos.y + h, pos.z + r),
            );
            if cur_aabb.intersects_aabb(obs.bounds) && prev_y >= obs.bounds.max.y - 0.35 && self.player.velocity.y <= 0.0 {
                pos.y = obs.bounds.max.y;
                self.player.velocity.y = 0.0;
                self.player.on_ground = true;
            }
        }

        if pos.y < self.level.world_bounds.min.y - 5.0 {
            self.failed_reason = Some("fell below elevated city deck".into());
            self.events.push(SimEvent {
                tick: self.tick,
                kind: "MissionFailed".into(),
                detail: "out_of_bounds_fall".into(),
            });
        }

        self.player.position = pos;
    }

    fn resolve_horizontal(&self, pos: &mut Vec3, r: f64, h: f64) {
        let player_box = Aabb::new(
            Vec3::new(pos.x - r, pos.y + 0.15, pos.z - r),
            Vec3::new(pos.x + r, pos.y + h, pos.z + r),
        );
        for obs in &self.level.obstacles {
            if obs.decorative_skyline {
                continue;
            }
            if player_box.intersects_aabb(obs.bounds) {
                let c = obs.bounds.center();
                let he = obs.bounds.half_extents();
                let dx = pos.x - c.x;
                let dz = pos.z - c.z;
                let ox = he.x + r - dx.abs();
                let oz = he.z + r - dz.abs();
                if ox < oz {
                    pos.x += if dx >= 0.0 { ox } else { -ox };
                } else {
                    pos.z += if dz >= 0.0 { oz } else { -oz };
                }
            }
        }
        // Also prevent walking directly through active protective screens.
        for scr in &self.level.screens {
            let active = self.screen_states.get(&scr.id).copied().unwrap_or(scr.initially_active);
            if !active {
                continue;
            }
            let sb = scr.obb.bounding_aabb();
            if player_box.intersects_aabb(sb) {
                let c = sb.center();
                let he = sb.half_extents();
                let dx = pos.x - c.x;
                let dz = pos.z - c.z;
                let ox = he.x + r - dx.abs();
                let oz = he.z + r - dz.abs();
                if ox < oz {
                    pos.x += if dx >= 0.0 { ox } else { -ox };
                } else {
                    pos.z += if dz >= 0.0 { oz } else { -oz };
                }
            }
        }
    }

    /// Computes canonical SHA-256 digest of the entire deterministic simulation state.
    pub fn state_hash(&self) -> String {
        let mut h = CanonicalHasher::new();
        h.update_str(&self.level.id);
        h.update_u32(self.tick);
        h.update_vec3(self.player.position);
        h.update_f64_quantized(self.player.yaw_rad);
        h.update_f64_quantized(self.player.pitch_rad);
        h.update_u32(self.shots_fired);
        h.update_u32(self.shots_hit);
        h.update_bool(self.noncontact_violated);
        h.update_bool(self.completed);
        h.update_u32(self.completion_tick.unwrap_or(u32::MAX));

        let mut act: Vec<&str> = self.activated_targets.iter().map(|s| s.as_str()).collect();
        act.sort();
        h.update_u32(act.len() as u32);
        for t in act {
            h.update_str(t);
        }

        let mut gates: Vec<(&str, u32)> = self
            .gate_start_ticks
            .iter()
            .map(|(k, v)| (k.as_str(), *v))
            .collect();
        gates.sort_by_key(|x| x.0);
        h.update_u32(gates.len() as u32);
        for (k, v) in gates {
            h.update_str(k);
            h.update_u32(v);
        }

        h.update_u32(self.pulse_traces.len() as u32);
        for tr in &self.pulse_traces {
            h.update_u32(tr.pulse_id);
            h.update_u32(tr.fired_tick);
            h.update_vec3(tr.origin);
            h.update_u32(tr.bounces.len() as u32);
            h.update_u32(tr.hit_targets.len() as u32);
            for ht in &tr.hit_targets {
                h.update_str(ht);
            }
        }
        h.finish_hex()
    }

    /// Simulates a virtual preview pulse arc without mutating `SimulationWorld`.
    pub fn preview_sightline(&self, max_ticks: u32) -> PulseTrace {
        let mut clone = self.clone();
        let eye = clone.player.eye_position(clone.config.player_eye_height_u);
        let ray = compute_aim_ray(
            eye,
            clone.player.yaw_rad,
            clone.player.pitch_rad,
            &clone.sway,
            &clone.settings,
            &clone.config,
        );
        let muzzle = ray.origin + ray.dir * 0.45;
        let vel = ray.dir * clone.config.pulse_speed_u_per_t;
        clone.spawn_pulse(muzzle, vel, 1.0, false);
        let mut pulse = clone.active_pulses.pop().expect("spawned preview pulse");
        let trace_idx = pulse.trace_index;
        for step in 0..max_ticks {
            let snapshot = HashSetSnapshot(&clone.activated_targets);
            let _ = step_pulse_one_tick(
                &mut pulse,
                &mut clone.pulse_traces[trace_idx],
                &clone.level,
                &clone.config,
                clone.tick + step,
                &clone.screen_states,
                &clone.field_states,
                &clone.gate_start_ticks,
                &snapshot,
                clone.settings.extended_window_assist,
            );
            if clone.pulse_traces[trace_idx].stop_reason.is_some() {
                break;
            }
        }
        clone.pulse_traces.swap_remove(trace_idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::{CameraTimeline, Quat, yaw_pitch_from_direction};
    use pr_world::*;

    fn test_world_with_reflector() -> SimulationWorld {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "pulse_test".into(),
            title: "Pulse Reflector Test".into(),
            subtitle: "Unit test".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 4,
                index_in_chapter: 1,
                nominal_range_u: 30.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 1,
                par_shots: 1,
                par_ticks: 180,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::SurveyReflectorBounce],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.0,
                fog_color_rgb: [0.5, 0.6, 0.7],
                sky_top_rgb: [0.2, 0.3, 0.5],
                sky_horizon_rgb: [0.6, 0.6, 0.6],
            },
            spawn: SpawnPose {
                position: Vec3::new(0.0, 0.0, 0.0),
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, 0.0),
                half_extents: Vec3::new(1.5, 1.5, 1.5),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::new(-40.0, -10.0, -60.0), Vec3::new(40.0, 40.0, 20.0)),
            platforms: vec![PlatformBlock {
                id: "roof".into(),
                bounds: Aabb::new(Vec3::new(-5.0, -1.0, -5.0), Vec3::new(5.0, 0.0, 5.0)),
                color_rgb: [0.3, 0.3, 0.3],
                restricted_contact: false,
            }],
            obstacles: vec![ObstacleBlock {
                id: "blocker".into(),
                kind: ObstacleKind::Parapet,
                bounds: Aabb::new(Vec3::new(5.0, 0.0, -5.0), Vec3::new(7.0, 5.0, 5.0)),
                color_rgb: [0.4, 0.4, 0.4],
                decorative_skyline: false,
            }],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![
                TargetEntity {
                    id: "reflector_1".into(),
                    class: TargetClass::SurveyReflector,
                    base_position: Vec3::new(0.0, 1.65, -20.0),
                    // Normal +Z rotated -45 deg around Y points toward (+X, 0, +Z) so shot along -Z reflects toward +X!
                    base_orientation: Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::FRAC_PI_4),
                    shape: TargetShape::PlateObb {
                        half_extents: Vec3::new(1.6, 1.6, 0.15),
                    },
                    periodic_track: PeriodicTrack::default(),
                    scripted_route_id: None,
                    starts_gate_id: None,
                    required_gate_window: None,
                    toggles_screen_ids: vec![],
                    toggles_field_ids: vec![],
                    optional: false,
                    min_bounces_required: 0,
                    reflector_gain: 1.0,
                    delayed_emitter: None,
                    pinned_geometry: PinnedTargetGeometry {
                        anchor_local: Vec3::ZERO,
                        wireframe_half_extents: Vec3::new(1.6, 1.6, 0.2),
                        callout_label: "R1".into(),
                        always_pinned: true,
                    },
                    accent_rgb: [0.9, 0.8, 0.3],
                },
                TargetEntity {
                    id: "sensor_bounced".into(),
                    class: TargetClass::Sensor,
                    base_position: Vec3::new(16.0, 1.4, -20.0),
                    base_orientation: Quat::IDENTITY,
                    shape: TargetShape::Sphere { radius: 1.2 },
                    periodic_track: PeriodicTrack::default(),
                    scripted_route_id: None,
                    starts_gate_id: None,
                    required_gate_window: None,
                    toggles_screen_ids: vec![],
                    toggles_field_ids: vec![],
                    optional: false,
                    min_bounces_required: 1,
                    reflector_gain: 1.0,
                    delayed_emitter: None,
                    pinned_geometry: PinnedTargetGeometry {
                        anchor_local: Vec3::ZERO,
                        wireframe_half_extents: Vec3::splat(1.2),
                        callout_label: "S1".into(),
                        always_pinned: true,
                    },
                    accent_rgb: [0.2, 0.9, 0.8],
                },
            ],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "hit_s1".into(),
                    label: "Bounce into S1".into(),
                    required_target_ids: vec!["sensor_bounced".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new("cam", false, vec![]),
            skyline_props: vec![],
            author_notes: "".into(),
        };
        let mut cfg = PulsePhysicsConfig::default();
        cfg.pulse_gravity_u_per_t2 = 0.0;
        let mut settings = ScopeSettings::default();
        settings.reduced_shake = true;
        SimulationWorld::new(level, cfg, settings).unwrap()
    }

    #[test]
    fn pulse_reflects_and_completes_objective_then_reaches_exit() {
        let mut world = test_world_with_reflector();
        let eye = world.player.eye_position(world.config.player_eye_height_u);
        let dir = (Vec3::new(0.0, 1.65, -20.0) - eye).normalized();
        let (yaw, pitch) = yaw_pitch_from_direction(dir);

        let fire_input = PlayerInputFrame {
            tick: 0,
            hold_breath: true,
            fire_pulse: true,
            absolute_yaw: Some(yaw),
            absolute_pitch: Some(pitch),
            ..Default::default()
        };
        world.step_tick(&fire_input);
        for t in 1..60 {
            world.step_tick(&PlayerInputFrame {
                tick: t,
                ..Default::default()
            });
            if world.completed {
                break;
            }
        }
        assert!(world.activated_targets.contains("sensor_bounced"));
        assert!(world.completed);
        assert_eq!(world.pulse_traces[0].bounces.len(), 1);
    }
}
