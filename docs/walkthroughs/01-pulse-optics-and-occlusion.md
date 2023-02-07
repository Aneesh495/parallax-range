# Walkthrough 01: Pulse Optics, Swept Occlusion, and Refracting Fields

This walkthrough traces a fired pulse from mouse/controller input through scope sway, substep integration, occlusion ordering, and target activation.

## 1. Input to Aim Ray

- Each 60 Hz frame enters `SimulationWorld::step_tick` (`crates/pr-pulse/src/sim.rs`).
- `ScopeSwayState::step` (`crates/pr-pulse/src/sway.rs`) evaluates harmonic breath/wind sway (`current_offset_rad`) and exponential recoil decay, scaled by zoom magnification, player speed, `hold_breath`, and `reduced_shake`.
- `compute_aim_ray` adds `zero_elevation_mrad * 0.001` to pitch and builds a world ray from the player's eye position (`player.eye_position`).

## 2. Continuous Substep Swept Collision

- Every active pulse advances inside `step_pulse_one_tick` (`crates/pr-pulse/src/optics.rs`) over `substeps_per_tick = 8` substeps (`sub_dt = DT_T / 8`).
- Forces combine fictional gravity (`-pulse_gravity_u_per_t2`), spatial crosswind (`evaluate_wind_at`), and active `RefractingField` acceleration (`deflection_accel * refractive_index_i`) with refractive speed scaling (`1 / refractive_index_i`).
- Each substep tests continuous swept spheres against solid obstacles (`swept_sphere_aabb`), walkable decks, active `ProtectiveScreen`s (`swept_sphere_obb`), and moving targets (`swept_sphere_moving_sphere` or `swept_sphere_obb`).
- Selecting the strictly minimum `t in [0, 1]` guarantees that thin louvers (`0.12 U` in `ch03_04`) and active protective shutters block shots before downstream targets can fire.

## 3. Verification Against Independent Oracle

- `crates/pr-verify/src/oracle.rs` runs an independent 64-substep RK4 integrator (`oracle_trace_pulse`) over the same initial pose and verifies endpoint error, bounce count, and hit target match across ballistic, crosswind, louver, refractor, reflector, and moving drone cases.
