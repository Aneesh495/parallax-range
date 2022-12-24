use crate::motion::PeriodicTrack;
use pr_math::{Aabb, Obb, Quat, Sphere, Vec3};
use serde::{Deserialize, Serialize};

/// Distinct target classes present in the Parallax Range elevated city campaign.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TargetClass {
    /// Hovering or patrolling aerial relay drone with spherical core.
    Drone,
    /// Stationary or oscillating optical/resonance sensor dish.
    Sensor,
    /// Wind-reactive suspended signal banner with sway kinematics.
    Banner,
    /// Hinged or rotating armored mechanical plate (kinetic trigger or shutter).
    MechanicalPlate,
    /// Angled survey mirror that reflects incoming pulses into a downstream trajectory.
    SurveyReflector,
    /// Circuit switch toggling protective screens, refracting fields, or mechanical routes.
    PowerSwitch,
    /// Delayed causal resonator that stores an incoming pulse and emits a secondary pulse after `delay_ticks`.
    DelayedCausalTrigger,
    /// Optional off-path calibration prism collectible for bonus elegance score.
    OptionalCollectible,
}

/// Collision volume shape of a target entity.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum TargetShape {
    Sphere { radius: f64 },
    PlateObb { half_extents: Vec3 },
}

/// Outbound emission configuration for delayed causal triggers (Chapter 6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DelayedEmitterSpec {
    pub delay_ticks: u32,
    pub emit_direction: Vec3,
    pub emit_speed: f64,
    pub emit_gravity_scale: f64,
    pub muzzle_offset: Vec3,
}

/// Pinned wireframe and callout metadata for long-distance scope lock-on geometry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinnedTargetGeometry {
    pub anchor_local: Vec3,
    pub wireframe_half_extents: Vec3,
    pub callout_label: String,
    pub always_pinned: bool,
}

/// Interactive target, reflector, switch, or collectible in a Parallax Range level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetEntity {
    pub id: String,
    pub class: TargetClass,
    pub base_position: Vec3,
    pub base_orientation: Quat,
    pub shape: TargetShape,
    pub periodic_track: PeriodicTrack,
    pub scripted_route_id: Option<String>,
    /// Start gate ID if this target starts a timed sequence when struck.
    pub starts_gate_id: Option<String>,
    /// Required active gate ID and `[min_tick_after_gate, max_tick_after_gate]` window if gated.
    pub required_gate_window: Option<(String, u32, u32)>,
    /// Optional list of protective screen IDs or refracting field IDs toggled when hit.
    pub toggles_screen_ids: Vec<String>,
    pub toggles_field_ids: Vec<String>,
    /// If `true`, target is optional and rewards bonus score instead of blocking exit.
    pub optional: bool,
    /// Minimum bounce count required before this target accepts activation (e.g., reflector-only targets).
    pub min_bounces_required: u32,
    /// Reflector restitution / energy multiplier (1.0 preserves pulse charge/speed).
    pub reflector_gain: f64,
    /// For delayed causal triggers: stores incoming pulse and re-emits after delay.
    pub delayed_emitter: Option<DelayedEmitterSpec>,
    /// Pinned target geometry metadata for HUD and 3D wireframe markers.
    pub pinned_geometry: PinnedTargetGeometry,
    /// RGB accent tint for rendering.
    pub accent_rgb: [f32; 3],
}

impl TargetEntity {
    pub fn world_pose(
        &self,
        tick_f: f64,
        scripted_offset: Vec3,
        scripted_rot: Quat,
    ) -> (Vec3, Quat) {
        let p_off = self.periodic_track.evaluate_offset(tick_f);
        let p_rot = self.periodic_track.evaluate_rotation(self.base_orientation, tick_f);
        (
            self.base_position + p_off + scripted_offset,
            scripted_rot.mul(p_rot).normalized(),
        )
    }

    pub fn world_sphere(
        &self,
        tick_f: f64,
        scripted_offset: Vec3,
        scripted_rot: Quat,
    ) -> Option<Sphere> {
        let (pos, _) = self.world_pose(tick_f, scripted_offset, scripted_rot);
        match self.shape {
            TargetShape::Sphere { radius } => Some(Sphere::new(pos, radius)),
            TargetShape::PlateObb { .. } => None,
        }
    }

    pub fn world_obb(
        &self,
        tick_f: f64,
        scripted_offset: Vec3,
        scripted_rot: Quat,
    ) -> Option<Obb> {
        let (pos, rot) = self.world_pose(tick_f, scripted_offset, scripted_rot);
        match self.shape {
            TargetShape::PlateObb { half_extents } => Some(Obb::new(pos, half_extents, rot)),
            TargetShape::Sphere { .. } => None,
        }
    }

    pub fn bounding_aabb_at(
        &self,
        tick_f: f64,
        scripted_offset: Vec3,
        scripted_rot: Quat,
    ) -> Aabb {
        let (pos, rot) = self.world_pose(tick_f, scripted_offset, scripted_rot);
        match self.shape {
            TargetShape::Sphere { radius } => Aabb::from_center_half(pos, Vec3::splat(radius)),
            TargetShape::PlateObb { half_extents } => Obb::new(pos, half_extents, rot).bounding_aabb(),
        }
    }

    /// Returns the primary reflecting normal (+Z in reflector local frame) in world space.
    pub fn reflector_normal(&self, tick_f: f64, scripted_rot: Quat) -> Vec3 {
        let (_, rot) = self.world_pose(tick_f, Vec3::ZERO, scripted_rot);
        rot.rotate_vec3(Vec3::UNIT_Z).normalized()
    }
}
