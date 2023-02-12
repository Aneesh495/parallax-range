# Data Contracts

All persisted and network-exchanged records carry explicit schema versions and reject invalid or mismatched versions prior to state mutation.

## 1. LevelManifest (`schema_version = 2`)

Defined in `crates/pr-world/src/level.rs`:
- `id`, `title`, `subtitle`, `is_campaign: bool`, `theme: SkylineTheme`
- `difficulty: DifficultyDrivers` (`chapter`, `index_in_chapter`, `nominal_range_u`, `crosswind_magnitude`, `timing_window_ticks`, `reflector_hops`, `par_shots`, `par_ticks`, `pulse_capacitor_limit`)
- `coverage_labels: Vec<CoverageLabel>` (non-empty)
- `weather: WeatherProfile`, `spawn: SpawnPose`, `exit: ExitZone`, `world_bounds: Aabb`
- `platforms`, `obstacles`, `screens`, `refracting_fields`, `targets`, `scripted_routes`, `objective_dag`, `camera_timeline`, `skyline_props`
- Legacy v1 (`LevelManifestV1`) upgrades via `migrate_v1_to_v2` (`crates/pr-world/src/migration.rs`).

## 2. PulsePhysicsConfig (`version = 1`) and PlayerInputFrame

Defined in `crates/pr-pulse/src/config.rs`:
- `pulse_speed_u_per_t = 110.0`, `pulse_gravity_u_per_t2 = 14.0`, `pulse_radius_u = 0.14`, `substeps_per_tick = 8`, `max_bounces = 8`, `fire_cooldown_ticks = 18`.
- `PlayerInputFrame`: `tick`, `move_forward`, `move_right`, `jump`, `sprint`, `hold_breath`, `yaw_delta`, `pitch_delta`, `fire_pulse`, `cycle_zoom`, `zero_delta_mrad`, `focal_delta_u`, optional `absolute_yaw`, optional `absolute_pitch`.

## 3. CampaignSaveState (`schema_version = 2`)

Defined in `crates/pr-campaign/src/persistence.rs`:
- `profile_id`, `clean_start_verified`, `chapter_select_unlocked`, `highest_unlocked_index`, `settings: ScopeSettings`, `progress: BTreeMap<String, LevelProgressRecord>`, `credits_unlocked`, `integrity_sha256`.
- Legacy `CampaignSaveStateV1` upgrades via `migrate_save_v1_to_v2`.

## 4. ReplayBundle (`schema_version = 1`)

Defined in `crates/pr-replay/src/bundle.rs`:
- Embeds full `level`, `physics_config`, `settings`, `inputs`, `claimed_*` outcomes, `pulse_traces`, `level_sha256`, `inputs_sha256`, `final_state_sha256`, and `bundle_sha256`.
