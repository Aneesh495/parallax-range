//! Deterministic 3D math, continuous collision sweeps, camera timelines, and canonical hashing
//! for the Parallax Range fictional physics and optics system.

pub mod bvh;
pub mod color;
pub mod filters;
pub mod frustum;
pub mod geom;
pub mod hash;
pub mod integrator;
pub mod mat;
pub mod optics_math;
pub mod polynomial;
pub mod quaternion_spline;
pub mod rng;
pub mod robust_geom;
pub mod spectral;
pub mod spline;
pub mod vec;

pub use bvh::{BvhEntry, StaticBvh};
pub use color::{
    OkLab, lerp_srgb_oklab, linear_rgb_to_oklab, linear_rgb_to_srgb, linear_to_srgb,
    oklab_to_linear_rgb, pick_accessible_reticle_color, relative_luminance_srgb,
    srgb_rgb_to_linear, srgb_to_linear, wcag_contrast_ratio,
};
pub use filters::{BiquadLowPass, CriticallyDampedSpring1D, KalmanTracker3D, savitzky_golay_5pt};
pub use frustum::{ViewFrustum, project_aabb_ndc_bounds};
pub use geom::{
    Aabb, Capsule, Obb, Plane, Ray, Segment, Sphere, SweepHit, swept_sphere_aabb,
    swept_sphere_moving_sphere, swept_sphere_obb, swept_sphere_sphere,
};
pub use hash::{CanonicalHasher, ScoreTieKey, TieBreakDecision, compare_score_tie_keys};
pub use integrator::{IntegratorScheme, KinematicState, richardson_position_error, step_kinematic};
pub use mat::{Mat3, Mat4, Quat, direction_from_yaw_pitch, yaw_pitch_from_direction};
pub use optics_math::{
    ZeroingSolution, estimate_scope_zeroing, fresnel_reflectance_schlick, parallax_offset_mrad,
};
pub use polynomial::{
    BallisticArcSolution, find_root_bracketed, solve_ballistic_launch, solve_cubic_real,
    solve_quadratic_real,
};
pub use quaternion_spline::{
    QuatKeyframe, QuatSquadSpline, compute_squad_tangent, quat_align_hemisphere, quat_exp,
    quat_log, quat_squad,
};
pub use rng::{SplitMix64, Xorshift64, value_noise_2d, value_noise_3d};
pub use robust_geom::{
    MeshMassProperties, SegmentClosestPair, TriangleRayHit, capsule_capsule_penetration,
    clip_polygon_aabb, clip_polygon_halfspace, closest_points_segments, compute_mesh_mass_properties,
    interpolate_uv_barycentric, ray_triangle_intersect,
};
pub use spectral::{ExponentialSmoother, SignalStats, SpectralBin, compute_dft_spectrum, summarize_signal_spectrum};
pub use spline::{CameraKeyframe, CameraSample, CameraTimeline, EasingCurve};
pub use vec::{Vec2, Vec3, Vec4};

/// Fixed simulation tick rate in fictional ticks per nominal second.
pub const TICK_HZ: u32 = 60;

/// Fixed timestep duration in arbitrary time units `T`.
pub const DT_T: f64 = 1.0 / 60.0;

/// Numerical tolerance for swept collision and plane checks.
pub const EPS: f64 = 1e-7;

/// Arbitrary physics unit identifiers documented across HUD and telemetry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum UnitKind {
    /// Spatial elevation and range unit `U`.
    RangeU,
    /// Discrete simulation tick unit `T`.
    TickT,
    /// Pulse capacitor energy unit `K`.
    ChargeK,
    /// Dimensionless refractive index `I`.
    IndexI,
}
