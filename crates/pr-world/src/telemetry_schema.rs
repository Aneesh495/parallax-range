use crate::level::{CoverageLabel, DifficultyDrivers, LevelManifest, SkylineTheme};
use crate::target::TargetClass;
use pr_math::Vec3;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Current telemetry stream wire & storage schema version.
pub const TELEMETRY_SCHEMA_VERSION: u32 = 2;

/// Compact immutable tick telemetry packet emitted during live play and replay verification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TickTelemetryPacket {
    pub schema_version: u32,
    pub tick: u32,
    pub player_pos: Vec3,
    pub eye_pos: Vec3,
    pub yaw_rad: f64,
    pub pitch_rad: f64,
    pub sway_offset_rad: [f64; 2],
    pub zoom_step_mag: f64,
    pub zero_mrad: f64,
    pub wind_at_eye: Vec3,
    pub active_pulses: usize,
    pub pending_delayed: usize,
    pub activated_count: usize,
    pub optional_count: usize,
    pub noncontact_violated: bool,
    pub exit_unlocked: bool,
}

impl TickTelemetryPacket {
    /// Serializes a telemetry packet to canonical JSON bytes.
    pub fn to_json_bytes(&self) -> Result<Vec<u8>, serde_json::Error> {
        serde_json::to_vec(self)
    }

    /// Computes field-by-field deltas relative to `prev` for low-overhead streaming.
    pub fn diff_from(&self, prev: &TickTelemetryPacket) -> TelemetryFrameDiff {
        let delta_pos = self.player_pos - prev.player_pos;
        let same_counts = self.active_pulses == prev.active_pulses
            && self.pending_delayed == prev.pending_delayed
            && self.activated_count == prev.activated_count
            && self.optional_count == prev.optional_count
            && self.noncontact_violated == prev.noncontact_violated
            && self.exit_unlocked == prev.exit_unlocked;

        TelemetryFrameDiff {
            base_tick: prev.tick,
            target_tick: self.tick,
            delta_player_pos: delta_pos,
            delta_yaw_rad: self.yaw_rad - prev.yaw_rad,
            delta_pitch_rad: self.pitch_rad - prev.pitch_rad,
            sway_offset_rad: self.sway_offset_rad,
            zoom_step_mag: if (self.zoom_step_mag - prev.zoom_step_mag).abs() > 1e-6 {
                Some(self.zoom_step_mag)
            } else {
                None
            },
            zero_mrad: if (self.zero_mrad - prev.zero_mrad).abs() > 1e-6 {
                Some(self.zero_mrad)
            } else {
                None
            },
            state_snapshot: if same_counts {
                None
            } else {
                Some(TelemetryStateCounts {
                    active_pulses: self.active_pulses,
                    pending_delayed: self.pending_delayed,
                    activated_count: self.activated_count,
                    optional_count: self.optional_count,
                    noncontact_violated: self.noncontact_violated,
                    exit_unlocked: self.exit_unlocked,
                })
            },
        }
    }

    /// Reconstructs the next `TickTelemetryPacket` from `self` and a `TelemetryFrameDiff`.
    pub fn apply_diff(&self, diff: &TelemetryFrameDiff, next_wind: Vec3, eye_height: f64) -> Self {
        let pos = self.player_pos + diff.delta_player_pos;
        let counts = diff.state_snapshot.clone().unwrap_or(TelemetryStateCounts {
            active_pulses: self.active_pulses,
            pending_delayed: self.pending_delayed,
            activated_count: self.activated_count,
            optional_count: self.optional_count,
            noncontact_violated: self.noncontact_violated,
            exit_unlocked: self.exit_unlocked,
        });
        Self {
            schema_version: TELEMETRY_SCHEMA_VERSION,
            tick: diff.target_tick,
            player_pos: pos,
            eye_pos: pos + Vec3::new(0.0, eye_height, 0.0),
            yaw_rad: self.yaw_rad + diff.delta_yaw_rad,
            pitch_rad: self.pitch_rad + diff.delta_pitch_rad,
            sway_offset_rad: diff.sway_offset_rad,
            zoom_step_mag: diff.zoom_step_mag.unwrap_or(self.zoom_step_mag),
            zero_mrad: diff.zero_mrad.unwrap_or(self.zero_mrad),
            wind_at_eye: next_wind,
            active_pulses: counts.active_pulses,
            pending_delayed: counts.pending_delayed,
            activated_count: counts.activated_count,
            optional_count: counts.optional_count,
            noncontact_violated: counts.noncontact_violated,
            exit_unlocked: counts.exit_unlocked,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetryStateCounts {
    pub active_pulses: usize,
    pub pending_delayed: usize,
    pub activated_count: usize,
    pub optional_count: usize,
    pub noncontact_violated: bool,
    pub exit_unlocked: bool,
}

/// Differential telemetry frame emitted between consecutive 60 Hz ticks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelemetryFrameDiff {
    pub base_tick: u32,
    pub target_tick: u32,
    pub delta_player_pos: Vec3,
    pub delta_yaw_rad: f64,
    pub delta_pitch_rad: f64,
    pub sway_offset_rad: [f64; 2],
    pub zoom_step_mag: Option<f64>,
    pub zero_mrad: Option<f64>,
    pub state_snapshot: Option<TelemetryStateCounts>,
}

/// Allowed difficulty parameter ranges per authored campaign chapter (1..=6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterDifficultyEnvelope {
    pub chapter: u8,
    pub expected_theme: SkylineTheme,
    pub range_u_bounds: (f64, f64),
    pub crosswind_bounds: (f64, f64),
    pub max_reflector_hops: u32,
    pub max_par_shots: u32,
    pub max_par_ticks: u32,
    pub introduced_classes: Vec<TargetClass>,
}

/// Canonical per-chapter difficulty & mechanic envelope specification.
pub fn chapter_difficulty_envelope(chapter: u8) -> Option<ChapterDifficultyEnvelope> {
    match chapter {
        1 => Some(ChapterDifficultyEnvelope {
            chapter: 1,
            expected_theme: SkylineTheme::DawnViaduct,
            range_u_bounds: (16.0, 96.0),
            crosswind_bounds: (0.0, 3.0),
            max_reflector_hops: 0,
            max_par_shots: 5,
            max_par_ticks: 900,
            introduced_classes: vec![TargetClass::Sensor, TargetClass::Drone, TargetClass::OptionalCollectible],
        }),
        2 => Some(ChapterDifficultyEnvelope {
            chapter: 2,
            expected_theme: SkylineTheme::MistGantry,
            range_u_bounds: (20.0, 120.0),
            crosswind_bounds: (0.5, 16.0),
            max_reflector_hops: 1,
            max_par_shots: 6,
            max_par_ticks: 1100,
            introduced_classes: vec![TargetClass::Banner, TargetClass::Drone],
        }),
        3 => Some(ChapterDifficultyEnvelope {
            chapter: 3,
            expected_theme: SkylineTheme::AmberFoundry,
            range_u_bounds: (20.0, 130.0),
            crosswind_bounds: (0.0, 14.0),
            max_reflector_hops: 1,
            max_par_shots: 7,
            max_par_ticks: 1200,
            introduced_classes: vec![TargetClass::PowerSwitch, TargetClass::MechanicalPlate],
        }),
        4 => Some(ChapterDifficultyEnvelope {
            chapter: 4,
            expected_theme: SkylineTheme::GlassRefractor,
            range_u_bounds: (20.0, 145.0),
            crosswind_bounds: (0.0, 14.0),
            max_reflector_hops: 4,
            max_par_shots: 7,
            max_par_ticks: 1300,
            introduced_classes: vec![TargetClass::SurveyReflector],
        }),
        5 => Some(ChapterDifficultyEnvelope {
            chapter: 5,
            expected_theme: SkylineTheme::SodiumOverpass,
            range_u_bounds: (20.0, 160.0),
            crosswind_bounds: (0.0, 18.0),
            max_reflector_hops: 4,
            max_par_shots: 8,
            max_par_ticks: 1400,
            introduced_classes: vec![TargetClass::PowerSwitch, TargetClass::MechanicalPlate],
        }),
        6 => Some(ChapterDifficultyEnvelope {
            chapter: 6,
            expected_theme: SkylineTheme::ZenithDusk,
            range_u_bounds: (24.0, 180.0),
            crosswind_bounds: (0.0, 20.0),
            max_reflector_hops: 5,
            max_par_shots: 10,
            max_par_ticks: 1800,
            introduced_classes: vec![TargetClass::DelayedCausalTrigger, TargetClass::OptionalCollectible],
        }),
        _ => None,
    }
}

/// Synergy finding checking whether authored mechanics have matching world elements.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MechanicConsistencyFinding {
    pub level_id: String,
    pub rule_name: String,
    pub satisfied: bool,
    pub detail: String,
}

/// Envelope + mechanic consistency audit output across one level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelEnvelopeAudit {
    pub level_id: String,
    pub chapter: u8,
    pub within_envelope: bool,
    pub warnings: Vec<String>,
    pub findings: Vec<MechanicConsistencyFinding>,
    pub signature_hash: String,
}

/// Evaluates whether `level` adheres to its chapter difficulty envelope and mechanic pairings.
pub fn audit_level_envelope(level: &LevelManifest) -> LevelEnvelopeAudit {
    let mut warnings = Vec::new();
    let mut findings = Vec::new();
    let d: &DifficultyDrivers = &level.difficulty;

    if level.is_campaign {
        if let Some(env) = chapter_difficulty_envelope(d.chapter) {
            if level.theme != env.expected_theme {
                warnings.push(format!(
                    "expected theme {:?} for chapter {}, got {:?}",
                    env.expected_theme, d.chapter, level.theme
                ));
            }
            if d.nominal_range_u < env.range_u_bounds.0 || d.nominal_range_u > env.range_u_bounds.1 {
                warnings.push(format!(
                    "nominal_range_u {:.1} outside [{:.1}, {:.1}]",
                    d.nominal_range_u, env.range_u_bounds.0, env.range_u_bounds.1
                ));
            }
            if d.crosswind_magnitude < env.crosswind_bounds.0
                || d.crosswind_magnitude > env.crosswind_bounds.1
            {
                warnings.push(format!(
                    "crosswind {:.1} outside [{:.1}, {:.1}]",
                    d.crosswind_magnitude, env.crosswind_bounds.0, env.crosswind_bounds.1
                ));
            }
            if d.reflector_hops > env.max_reflector_hops {
                warnings.push(format!(
                    "reflector_hops {} exceeds chapter max {}",
                    d.reflector_hops, env.max_reflector_hops
                ));
            }
            if d.par_shots == 0 || d.par_shots > env.max_par_shots {
                warnings.push(format!(
                    "par_shots {} invalid for chapter {} (max {})",
                    d.par_shots, d.chapter, env.max_par_shots
                ));
            }
            if d.par_ticks == 0 || d.par_ticks > env.max_par_ticks {
                warnings.push(format!(
                    "par_ticks {} invalid for chapter {} (max {})",
                    d.par_ticks, d.chapter, env.max_par_ticks
                ));
            }
        } else {
            warnings.push(format!("unknown campaign chapter {}", d.chapter));
        }
    }

    let labels: BTreeSet<CoverageLabel> = level.coverage_labels.iter().copied().collect();
    let has_class = |cls: TargetClass| level.targets.iter().any(|t| t.class == cls);

    if labels.contains(&CoverageLabel::SurveyReflectorBounce) {
        let ok = has_class(TargetClass::SurveyReflector);
        findings.push(MechanicConsistencyFinding {
            level_id: level.id.clone(),
            rule_name: "reflector_presence".into(),
            satisfied: ok,
            detail: if ok {
                "contains SurveyReflector entity".into()
            } else {
                "missing SurveyReflector for labeled bounce level".into()
            },
        });
    }

    if labels.contains(&CoverageLabel::DelayedCausalTrigger) {
        let ok = level
            .targets
            .iter()
            .any(|t| t.class == TargetClass::DelayedCausalTrigger && t.delayed_emitter.is_some());
        findings.push(MechanicConsistencyFinding {
            level_id: level.id.clone(),
            rule_name: "delayed_emitter_spec".into(),
            satisfied: ok,
            detail: if ok {
                "DelayedCausalTrigger carries DelayedEmitterSpec".into()
            } else {
                "missing DelayedEmitterSpec on delayed trigger".into()
            },
        });
    }

    if labels.contains(&CoverageLabel::RefractingFieldBend) {
        let ok = !level.refracting_fields.is_empty();
        findings.push(MechanicConsistencyFinding {
            level_id: level.id.clone(),
            rule_name: "refracting_field_volume".into(),
            satisfied: ok,
            detail: if ok {
                format!("{} refracting field(s) defined", level.refracting_fields.len())
            } else {
                "missing refracting_fields volume".into()
            },
        });
    }

    if labels.contains(&CoverageLabel::ProtectiveScreenBypass) {
        let ok = !level.screens.is_empty() && has_class(TargetClass::PowerSwitch);
        findings.push(MechanicConsistencyFinding {
            level_id: level.id.clone(),
            rule_name: "protective_screen_bypass_pair".into(),
            satisfied: ok,
            detail: if ok {
                "ProtectiveScreen paired with PowerSwitch".into()
            } else {
                "missing screen or toggle PowerSwitch".into()
            },
        });
    }

    let mut hasher = pr_math::CanonicalHasher::new();
    hasher.update_str(&level.id);
    hasher.update_u32(d.chapter as u32);
    hasher.update_f64_quantized(d.nominal_range_u);
    hasher.update_f64_quantized(d.crosswind_magnitude);
    hasher.update_u32(level.targets.len() as u32);

    let all_satisfied = findings.iter().all(|f| f.satisfied);
    LevelEnvelopeAudit {
        level_id: level.id.clone(),
        chapter: d.chapter,
        within_envelope: warnings.is_empty() && all_satisfied,
        warnings,
        findings,
        signature_hash: hasher.finish_hex(),
    }
}

/// Computes an empirical cross-campaign coverage & difficulty summary keyed by chapter.
pub fn summarize_chapter_difficulty_profiles(
    levels: &[&LevelManifest],
) -> BTreeMap<u8, Vec<LevelEnvelopeAudit>> {
    let mut grouped: BTreeMap<u8, Vec<LevelEnvelopeAudit>> = BTreeMap::new();
    for lvl in levels {
        grouped
            .entry(lvl.difficulty.chapter)
            .or_default()
            .push(audit_level_envelope(lvl));
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dag::{ObjectiveDag, ObjectiveNode};
    use crate::level::*;
    use crate::target::{PinnedTargetGeometry, TargetEntity, TargetShape};
    use pr_math::{Aabb, CameraKeyframe, CameraTimeline, EasingCurve, Quat};

    #[test]
    fn telemetry_packet_diff_roundtrip_is_exact() {
        let p0 = TickTelemetryPacket {
            schema_version: TELEMETRY_SCHEMA_VERSION,
            tick: 10,
            player_pos: Vec3::new(1.0, 0.0, 5.0),
            eye_pos: Vec3::new(1.0, 1.65, 5.0),
            yaw_rad: 0.12,
            pitch_rad: -0.04,
            sway_offset_rad: [0.001, -0.002],
            zoom_step_mag: 2.5,
            zero_mrad: 1.5,
            wind_at_eye: Vec3::new(3.0, 0.0, 0.0),
            active_pulses: 1,
            pending_delayed: 0,
            activated_count: 1,
            optional_count: 0,
            noncontact_violated: false,
            exit_unlocked: false,
        };
        let p1 = TickTelemetryPacket {
            tick: 11,
            player_pos: Vec3::new(1.15, 0.0, 4.9),
            eye_pos: Vec3::new(1.15, 1.65, 4.9),
            yaw_rad: 0.14,
            pitch_rad: -0.03,
            sway_offset_rad: [0.0015, -0.0018],
            zoom_step_mag: 6.0,
            activated_count: 2,
            exit_unlocked: true,
            wind_at_eye: Vec3::new(3.2, 0.0, 0.0),
            ..p0.clone()
        };

        let diff = p1.diff_from(&p0);
        let reconstructed = p0.apply_diff(&diff, Vec3::new(3.2, 0.0, 0.0), 1.65);
        assert!((reconstructed.player_pos - p1.player_pos).length() < 1e-12);
        assert!((reconstructed.yaw_rad - p1.yaw_rad).abs() < 1e-12);
        assert_eq!(reconstructed.zoom_step_mag, 6.0);
        assert!(reconstructed.exit_unlocked);
        assert_eq!(reconstructed.activated_count, 2);
    }

    #[test]
    fn envelope_audit_flags_missing_refracting_volume() {
        let lvl = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "test_env".into(),
            title: "Test".into(),
            subtitle: "Test".into(),
            is_campaign: true,
            theme: SkylineTheme::GlassRefractor,
            difficulty: DifficultyDrivers {
                chapter: 4,
                index_in_chapter: 1,
                nominal_range_u: 45.0,
                crosswind_magnitude: 2.0,
                timing_window_ticks: 0,
                reflector_hops: 1,
                par_shots: 2,
                par_ticks: 300,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::RefractingFieldBend],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.005,
                fog_color_rgb: [0.5, 0.6, 0.7],
                sky_top_rgb: [0.1, 0.2, 0.3],
                sky_horizon_rgb: [0.6, 0.7, 0.8],
            },
            spawn: SpawnPose {
                position: Vec3::ZERO,
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -5.0),
                half_extents: Vec3::splat(1.5),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::splat(-50.0), Vec3::splat(50.0)),
            platforms: vec![PlatformBlock {
                id: "deck".into(),
                bounds: Aabb::new(Vec3::new(-6.0, -1.0, -8.0), Vec3::new(6.0, 0.0, 6.0)),
                color_rgb: [0.3, 0.3, 0.3],
                restricted_contact: false,
            }],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![TargetEntity {
                id: "s".into(),
                class: TargetClass::Sensor,
                base_position: Vec3::new(0.0, 2.0, -20.0),
                base_orientation: Quat::IDENTITY,
                shape: TargetShape::Sphere { radius: 1.0 },
                periodic_track: Default::default(),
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
                    wireframe_half_extents: Vec3::splat(1.0),
                    callout_label: "S".into(),
                    always_pinned: true,
                },
                accent_rgb: [0.2, 0.8, 0.9],
            }],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o1".into(),
                    label: "o1".into(),
                    required_target_ids: vec!["s".into()],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: CameraTimeline::new(
                "c",
                false,
                vec![CameraKeyframe {
                    tick: 0,
                    position: Vec3::new(0.0, 5.0, 8.0),
                    look_at: Vec3::new(0.0, 2.0, -20.0),
                    fov_deg: 60.0,
                    focal_distance_u: 28.0,
                    dof_aperture: 0.2,
                    easing: EasingCurve::Linear,
                }],
            ),
            skyline_props: vec![],
            author_notes: String::new(),
        };
        let audit = audit_level_envelope(&lvl);
        assert!(!audit.within_envelope);
        assert!(audit.findings.iter().any(|f| !f.satisfied));
    }
}
