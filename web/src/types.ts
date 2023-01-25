export interface Vec3 {
  x: number;
  y: number;
  z: number;
}

export interface Quat {
  x: number;
  y: number;
  z: number;
  w: number;
}

export interface Aabb {
  min: Vec3;
  max: Vec3;
}

export interface Obb {
  center: Vec3;
  half_extents: Vec3;
  orientation: Quat;
}

export type ZoomStep = "X1" | "X2_5" | "X6" | "X12";

export interface ScopeSettings {
  zoom: ZoomStep;
  zero_elevation_mrad: number;
  aim_sensitivity: number;
  controller_sensitivity: number;
  controller_deadzone: number;
  dof_focal_distance_u: number;
  dof_aperture: number;
  reduced_shake: boolean;
  spectacle_effects: boolean;
  aim_assist_snap: boolean;
  extended_window_assist: boolean;
  high_contrast_reticle: boolean;
}

export interface PlayerInputFrame {
  tick: number;
  move_forward: number;
  move_right: number;
  jump: boolean;
  sprint: boolean;
  hold_breath: boolean;
  yaw_delta: number;
  pitch_delta: number;
  fire_pulse: boolean;
  cycle_zoom: boolean;
  zero_delta_mrad: number;
  focal_delta_u: number;
  absolute_yaw?: number | null;
  absolute_pitch?: number | null;
}

export interface TargetPoseSnapshot {
  id: string;
  class: string;
  position: Vec3;
  orientation: Quat;
  activated: boolean;
  optional: boolean;
  callout: string;
  accent_rgb: [number, number, number];
}

export interface PulseOverlayFrame {
  pulse_id: number;
  fired_tick: number;
  is_delayed_emission: boolean;
  polyline_world: Vec3[];
  bounce_points: Vec3[];
  occlusion_points: Vec3[];
  hit_targets: string[];
  outcome_label: string;
}

export interface LevelScoreBreakdown {
  level_id: string;
  completed: boolean;
  total_score: number;
  accuracy_millipct: number;
  shots_fired: number;
  elapsed_ticks: number;
  optional_collectibles: number;
  assist_penalty_pts: number;
}

export interface WorldSnapshot {
  tick: number;
  level_id: string;
  title: string;
  player_position: Vec3;
  player_yaw: number;
  player_pitch: number;
  sway_offset: [number, number];
  breath_stamina: number;
  settings: ScopeSettings;
  shots_fired: number;
  shots_hit: number;
  remaining_capacitor: number | null;
  noncontact_violated: boolean;
  exit_unlocked: boolean;
  completed: boolean;
  completion_tick: number | null;
  failed_reason: string | null;
  target_poses: TargetPoseSnapshot[];
  active_pulses: { id: number; position: Vec3; velocity: Vec3; bounces: number }[];
  screen_states: Record<string, boolean>;
  field_states: Record<string, boolean>;
  objective_statuses: Record<string, "Locked" | "Available" | "Completed">;
  pulse_overlays: PulseOverlayFrame[];
  score: LevelScoreBreakdown;
  recent_events: { tick: number; kind: string; detail: string }[];
  state_sha256: string;
}

export interface LevelManifest {
  id: string;
  title: string;
  subtitle: string;
  is_campaign: boolean;
  theme: string;
  weather: {
    base_wind: Vec3;
    mist_density: number;
    fog_color_rgb: [number, number, number];
    sky_top_rgb: [number, number, number];
    sky_horizon_rgb: [number, number, number];
  };
  exit: { center: Vec3; half_extents: Vec3; label: string };
  platforms: { id: string; bounds: Aabb; color_rgb: [number, number, number]; restricted_contact: boolean }[];
  obstacles: { id: string; kind: string; bounds: Aabb; color_rgb: [number, number, number]; decorative_skyline: boolean }[];
  screens: { id: string; obb: Obb; initially_active: boolean; color_rgb: [number, number, number] }[];
  refracting_fields: { id: string; bounds: Aabb; initially_active: boolean; refractive_index_i: number; color_rgb: [number, number, number] }[];
  targets: {
    id: string;
    class: string;
    shape: { Sphere?: { radius: number }; PlateObb?: { half_extents: Vec3 } };
    optional: boolean;
    pinned_geometry: { wireframe_half_extents: Vec3; callout_label: string; always_pinned: boolean };
  }[];
  objective_dag: {
    nodes: { id: string; label: string; depends_on: string[]; unlocks_exit: boolean }[];
  };
  skyline_props: { id: string; position: Vec3; scale: Vec3; rotation: Quat; color_rgb: [number, number, number] }[];
}

export interface CampaignSummaryItem {
  id: string;
  chapter: number;
  index_in_chapter: number;
  title: string;
  subtitle: string;
  nominal_range_u: number;
  crosswind_magnitude: number;
  par_shots: number;
  par_ticks: number;
  unlocked: boolean;
  completed: boolean;
  best_score: number | null;
}

export interface PlayJournalEntry {
  chapter: number;
  index_in_chapter: number;
  level_id: string;
  title: string;
  par_shots: number;
  par_ticks: number;
  field_note: string;
  route_summary: { step_index: number; action: string; target_or_zone: string }[];
}
