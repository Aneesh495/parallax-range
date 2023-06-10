use crate::config::PlayerInputFrame;
use serde::{Deserialize, Serialize};

/// Controller response curve shape for gamepad thumbstick aiming.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum StickCurveMode {
    Linear,
    QuadraticPrecision,
    DualZoneFastTurn,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ControllerProfile {
    pub name: String,
    pub deadzone: f64,
    pub yaw_rate_rad_per_tick: f64,
    pub pitch_rate_rad_per_tick: f64,
    pub curve: StickCurveMode,
    pub invert_y: bool,
}

impl Default for ControllerProfile {
    fn default() -> Self {
        Self {
            name: "Standard Dual-Stick Optics".into(),
            deadzone: 0.12,
            yaw_rate_rad_per_tick: 0.036,
            pitch_rate_rad_per_tick: 0.028,
            curve: StickCurveMode::QuadraticPrecision,
            invert_y: false,
        }
    }
}

impl ControllerProfile {
    pub fn evaluate_stick_axis(&self, raw: f64) -> f64 {
        let dz = self.deadzone.clamp(0.0, 0.45);
        let mag = raw.abs();
        if mag <= dz {
            return 0.0;
        }
        let norm = ((mag - dz) / (1.0 - dz)).clamp(0.0, 1.0);
        let shaped = match self.curve {
            StickCurveMode::Linear => norm,
            StickCurveMode::QuadraticPrecision => norm * norm,
            StickCurveMode::DualZoneFastTurn => {
                if norm < 0.78 {
                    norm * 0.55
                } else {
                    0.429 + (norm - 0.78) * 2.595
                }
            }
        };
        raw.signum() * shaped.clamp(0.0, 1.0)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn map_raw_gamepad_to_input(
        &self,
        tick: u32,
        lx: f64,
        ly: f64,
        rx: f64,
        ry: f64,
        fire: bool,
        hold_breath: bool,
        jump: bool,
        cycle_zoom: bool,
    ) -> PlayerInputFrame {
        let mx = self.evaluate_stick_axis(lx);
        let my = -self.evaluate_stick_axis(ly);
        let ax = self.evaluate_stick_axis(rx);
        let ay = self.evaluate_stick_axis(ry) * if self.invert_y { 1.0 } else { -1.0 };

        PlayerInputFrame {
            tick,
            move_forward: my,
            move_right: mx,
            jump,
            sprint: my > 0.85,
            hold_breath,
            yaw_delta: ax * self.yaw_rate_rad_per_tick,
            pitch_delta: ay * self.pitch_rate_rad_per_tick,
            fire_pulse: fire,
            cycle_zoom,
            ..Default::default()
        }
    }
}
