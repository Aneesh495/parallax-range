use crate::report::BlindPlaySuiteReport;
use pr_campaign::CampaignCatalog;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterDifficultySummary {
    pub chapter: u8,
    pub mean_range_u: f64,
    pub mean_crosswind: f64,
    pub blind_completion_rate: f64,
    pub onboarding_flag_count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CurriculumCurveReport {
    pub chapters: Vec<ChapterDifficultySummary>,
    pub range_non_decreasing_from_ch1_to_ch6: bool,
}

/// Audits difficulty driver progression and blind-play completion curves across chapters 1 to 6.
pub fn analyze_curriculum_curve(
    catalog: &CampaignCatalog,
    suite: &BlindPlaySuiteReport,
) -> CurriculumCurveReport {
    let mut chapters = Vec::new();
    for ch in 1..=6u8 {
        let stages: Vec<_> = catalog
            .stages
            .iter()
            .filter(|s| s.level.difficulty.chapter == ch)
            .collect();
        let n = stages.len().max(1) as f64;
        let mean_range_u = stages
            .iter()
            .map(|s| s.level.difficulty.nominal_range_u)
            .sum::<f64>()
            / n;
        let mean_crosswind = stages
            .iter()
            .map(|s| s.level.difficulty.crosswind_magnitude)
            .sum::<f64>()
            / n;

        let bp_levels: Vec<_> = suite.levels.iter().filter(|l| l.chapter == ch).collect();
        let attempts: usize = bp_levels.iter().map(|l| l.attempts).sum();
        let comps: usize = bp_levels.iter().map(|l| l.completions).sum();
        let rate = if attempts == 0 {
            0.0
        } else {
            comps as f64 / attempts as f64
        };
        let onboarding_flag_count: usize = bp_levels.iter().map(|l| l.onboarding_issues.len()).sum();

        chapters.push(ChapterDifficultySummary {
            chapter: ch,
            mean_range_u,
            mean_crosswind,
            blind_completion_rate: rate,
            onboarding_flag_count,
        });
    }

    let range_non_decreasing_from_ch1_to_ch6 =
        chapters.last().map(|c| c.mean_range_u).unwrap_or(0.0)
            > chapters.first().map(|c| c.mean_range_u).unwrap_or(0.0);

    CurriculumCurveReport {
        chapters,
        range_non_decreasing_from_ch1_to_ch6,
    }
}
