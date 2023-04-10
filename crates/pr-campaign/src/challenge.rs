use crate::scoring::LevelScoreBreakdown;
use pr_pulse::{PulsePhysicsConfig, ScopeSettings};
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MedalRank {
    None,
    Bronze,
    Silver,
    Gold,
    ZenithPar,
}

/// Evaluates campaign mastery medal from score breakdown and par metrics.
pub fn evaluate_medal_rank(score: &LevelScoreBreakdown, par_shots: u32, par_ticks: u32) -> MedalRank {
    if !score.completed {
        return MedalRank::None;
    }
    if score.assist_penalty_pts == 0
        && score.shots_fired <= par_shots
        && score.elapsed_ticks <= par_ticks
        && score.accuracy_millipct >= 95_000
    {
        return MedalRank::ZenithPar;
    }
    if score.shots_fired <= par_shots + 1 && score.assist_penalty_pts == 0 {
        return MedalRank::Gold;
    }
    if score.total_score >= 1_500 {
        return MedalRank::Silver;
    }
    MedalRank::Bronze
}

/// Optional score-attack modifier applied in challenge runs (outside baseline clean-start).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ChallengeModifier {
    PureOpticsNoAssists,
    GaleForceWind,
    HighGravityDrop,
    StrictCapacitorPar,
}

/// Applies a challenge modifier cleanly to a copy of `(LevelManifest, PulsePhysicsConfig, ScopeSettings)`.
pub fn apply_challenge_modifier(
    level: &LevelManifest,
    cfg: &PulsePhysicsConfig,
    settings: &ScopeSettings,
    modifier: ChallengeModifier,
) -> (LevelManifest, PulsePhysicsConfig, ScopeSettings) {
    let mut lvl = level.clone();
    let mut c = cfg.clone();
    let mut s = settings.clone();
    match modifier {
        ChallengeModifier::PureOpticsNoAssists => {
            s.aim_assist_snap = false;
            s.extended_window_assist = false;
            s.reduced_shake = false;
        }
        ChallengeModifier::GaleForceWind => {
            lvl.weather.base_wind = lvl.weather.base_wind * 1.45 + pr_math::Vec3::new(2.0, 0.0, 0.0);
        }
        ChallengeModifier::HighGravityDrop => {
            c.pulse_gravity_u_per_t2 *= 1.35;
        }
        ChallengeModifier::StrictCapacitorPar => {
            lvl.difficulty.pulse_capacitor_limit = Some(lvl.difficulty.par_shots.max(1));
        }
    }
    (lvl, c, s)
}
