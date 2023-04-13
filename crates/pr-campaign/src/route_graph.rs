use crate::catalog::CampaignCatalog;
use crate::challenge::{MedalRank, evaluate_medal_rank};
use crate::journal::CampaignPlayJournal;
use crate::persistence::CampaignSaveState;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChapterRouteProgress {
    pub chapter: u8,
    pub total_stages: usize,
    pub unlocked_stages: usize,
    pub completed_stages: usize,
    pub best_total_score: u64,
    pub zenith_par_medals: usize,
}

/// Summarizes campaign progression per chapter from a `CampaignSaveState` and `CampaignPlayJournal`.
pub fn summarize_chapter_routes(
    catalog: &CampaignCatalog,
    save: &CampaignSaveState,
    journal: &CampaignPlayJournal,
) -> Vec<ChapterRouteProgress> {
    (1..=6u8)
        .map(|ch| {
            let stages: Vec<_> = catalog
                .stages
                .iter()
                .filter(|s| s.level.difficulty.chapter == ch)
                .collect();
            let mut unlocked = 0usize;
            let mut completed = 0usize;
            let mut score_sum = 0u64;
            let mut zenith_medals = 0usize;
            for s in &stages {
                if let Some(rec) = save.progress.get(&s.level.id) {
                    if rec.unlocked || save.chapter_select_unlocked {
                        unlocked += 1;
                    }
                    if rec.completed {
                        completed += 1;
                    }
                    if let Some(tk) = &rec.best_tie_key {
                        score_sum += tk.total_score;
                    }
                }
                if let Some(je) = journal.entries.iter().find(|e| e.level_id == s.level.id) {
                    if let Some(best) = &je.best_score {
                        if evaluate_medal_rank(best, s.level.difficulty.par_shots, s.level.difficulty.par_ticks)
                            == MedalRank::ZenithPar
                        {
                            zenith_medals += 1;
                        }
                    }
                }
            }
            ChapterRouteProgress {
                chapter: ch,
                total_stages: stages.len(),
                unlocked_stages: unlocked,
                completed_stages: completed,
                best_total_score: score_sum,
                zenith_par_medals: zenith_medals,
            }
        })
        .collect()
}
