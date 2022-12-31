use crate::config::{PulsePhysicsConfig, ScopeSettings};
use pr_math::{DT_T, Ray, Vec2, Vec3, direction_from_yaw_pitch};
use pr_world::WeatherProfile;
use serde::{Deserialize, Serialize};

/// Deterministic harmonic breath and crosswind scope sway state.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScopeSwayState {
    pub breath_stamina: f64,
    pub holding_breath: bool,
    pub cooldown_ticks: u32,
    pub current_offset_rad: Vec2,
    pub recoil_pitch_rad: f64,
}

impl Default for ScopeSwayState {
    fn default() -> Self {
        Self {
            breath_stamina: 1.0,
            holding_breath: false,
            cooldown_ticks: 0,
            current_offset_rad: Vec2::ZERO,
            recoil_pitch_rad: 0.0,
        }
    }
}

impl ScopeSwayState {
    pub fn step(
        &mut self,
        tick: u32,
        hold_breath_input: bool,
        player_speed: f64,
        weather: &WeatherProfile,
        settings: &ScopeSettings,
    ) {
        if self.cooldown_ticks > 0 {
            self.cooldown_ticks -= 1;
            self.holding_breath = false;
        } else if hold_breath_input && self.breath_stamina > 0.02 {
            self.holding_breath = true;
            self.breath_stamina = (self.breath_stamina - DT_T * 0.42).max(0.0);
            if self.breath_stamina <= 0.02 {
                self.cooldown_ticks = 90;
                self.holding_breath = false;
            }
        } else {
            self.holding_breath = false;
            self.breath_stamina = (self.breath_stamina + DT_T * 0.28).min(1.0);
        }

        let t = tick as f64 * DT_T;
        let zoom_amp = 0.0028 / settings.zoom.magnification().sqrt();
        let move_amp = 1.0 + player_speed * 0.14;
        let wind_amp = 1.0 + weather.base_wind.length() * 0.04;
        let hold_scale = if self.holding_breath { 0.14 } else { 1.0 };
        let shake_scale = if settings.reduced_shake { 0.20 } else { 1.0 };
        let amp = zoom_amp * move_amp * wind_amp * hold_scale * shake_scale;

        let sway_yaw = (t * 1.45).sin() * amp + (t * 3.10 + 0.7).sin() * amp * 0.35;
        let sway_pitch = (t * 2.15 + 0.3).cos() * amp * 0.85 + (t * 0.85).sin() * amp * 0.45;
        self.current_offset_rad = Vec2::new(sway_yaw, sway_pitch);

        // Exponentially damp shot recoil.
        self.recoil_pitch_rad *= 0.82;
        if self.recoil_pitch_rad.abs() < 1e-6 {
            self.recoil_pitch_rad = 0.0;
        }
    }

    pub fn add_fire_recoil(&mut self, settings: &ScopeSettings) {
        let scale = if settings.reduced_shake { 0.25 } else { 1.0 };
        self.recoil_pitch_rad += 0.018 * scale;
    }
}

/// Computes the exact world-space firing ray from eye pose, scope sway, recoil, and zeroing dial.
pub fn compute_aim_ray(
    eye_pos: Vec3,
    yaw_rad: f64,
    pitch_rad: f64,
    sway: &ScopeSwayState,
    settings: &ScopeSettings,
    _cfg: &PulsePhysicsConfig,
) -> Ray {
    let eff_yaw = yaw_rad + sway.current_offset_rad.x;
    let zero_rad = settings.zero_elevation_mrad * 0.001;
    let eff_pitch =
        (pitch_rad + sway.current_offset_rad.y + sway.recoil_pitch_rad + zero_rad).clamp(-1.48, 1.48);
    let dir = direction_from_yaw_pitch(eff_yaw, eff_pitch);
    Ray::new(eye_pos, dir)
}
