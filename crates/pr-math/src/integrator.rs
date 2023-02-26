use crate::vec::Vec3;
use serde::{Deserialize, Serialize};

/// Integration scheme identifiers for ballistic and oracle cross-checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum IntegratorScheme {
    SymplecticEuler,
    VelocityVerlet,
    RungeKutta4,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct KinematicState {
    pub position: Vec3,
    pub velocity: Vec3,
}

/// Advances `(position, velocity)` by `dt` under an acceleration closure `accel(pos, vel, t)`.
pub fn step_kinematic<F>(
    state: KinematicState,
    t0: f64,
    dt: f64,
    scheme: IntegratorScheme,
    mut accel: F,
) -> KinematicState
where
    F: FnMut(Vec3, Vec3, f64) -> Vec3,
{
    match scheme {
        IntegratorScheme::SymplecticEuler => {
            let a = accel(state.position, state.velocity, t0);
            let next_v = state.velocity + a * dt;
            let next_p = state.position + next_v * dt;
            KinematicState {
                position: next_p,
                velocity: next_v,
            }
        }
        IntegratorScheme::VelocityVerlet => {
            let a0 = accel(state.position, state.velocity, t0);
            let next_p = state.position + state.velocity * dt + a0 * (0.5 * dt * dt);
            let est_v = state.velocity + a0 * dt;
            let a1 = accel(next_p, est_v, t0 + dt);
            let next_v = state.velocity + (a0 + a1) * (0.5 * dt);
            KinematicState {
                position: next_p,
                velocity: next_v,
            }
        }
        IntegratorScheme::RungeKutta4 => {
            let k1_p = state.velocity;
            let k1_v = accel(state.position, state.velocity, t0);

            let p2 = state.position + k1_p * (0.5 * dt);
            let v2 = state.velocity + k1_v * (0.5 * dt);
            let k2_p = v2;
            let k2_v = accel(p2, v2, t0 + 0.5 * dt);

            let p3 = state.position + k2_p * (0.5 * dt);
            let v3 = state.velocity + k2_v * (0.5 * dt);
            let k3_p = v3;
            let k3_v = accel(p3, v3, t0 + 0.5 * dt);

            let p4 = state.position + k3_p * dt;
            let v4 = state.velocity + k3_v * dt;
            let k4_p = v4;
            let k4_v = accel(p4, v4, t0 + dt);

            KinematicState {
                position: state.position + (k1_p + k2_p * 2.0 + k3_p * 2.0 + k4_p) * (dt / 6.0),
                velocity: state.velocity + (k1_v + k2_v * 2.0 + k3_v * 2.0 + k4_v) * (dt / 6.0),
            }
        }
    }
}

/// Estimates Richardson temporal discretization error by comparing one `dt` step against two `dt/2` steps.
pub fn richardson_position_error<F>(
    state: KinematicState,
    t0: f64,
    dt: f64,
    scheme: IntegratorScheme,
    mut accel: F,
) -> f64
where
    F: FnMut(Vec3, Vec3, f64) -> Vec3,
{
    let coarse = step_kinematic(state, t0, dt, scheme, &mut accel);
    let half1 = step_kinematic(state, t0, dt * 0.5, scheme, &mut accel);
    let half2 = step_kinematic(half1, t0 + dt * 0.5, dt * 0.5, scheme, &mut accel);
    coarse.position.distance(half2.position)
}
