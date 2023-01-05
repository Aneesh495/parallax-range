use crate::scoring::LevelScoreBreakdown;
use pr_world::CoverageLabel;
use serde::{Deserialize, Serialize};

/// Summary of the player route across a single authored stage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RouteWaypointSummary {
    pub step_index: usize,
    pub action: String,
    pub target_or_zone: String,
}

/// Stage-by-stage journal entry recording performance, route, and observations for one level.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayJournalEntry {
    pub chapter: u8,
    pub index_in_chapter: u8,
    pub level_id: String,
    pub title: String,
    pub mechanics: Vec<CoverageLabel>,
    pub par_shots: u32,
    pub par_ticks: u32,
    pub best_score: Option<LevelScoreBreakdown>,
    pub route_summary: Vec<RouteWaypointSummary>,
    pub field_note: String,
}

/// Complete stage-by-stage play journal covering the 36-level campaign route.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignPlayJournal {
    pub campaign_name: String,
    pub entries: Vec<PlayJournalEntry>,
}

impl CampaignPlayJournal {
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("# {} | Stage-by-Stage Play Journal\n\n", self.campaign_name));
        out.push_str("Deterministic route and par record across all 36 authored campaign stages.\n\n");
        for e in &self.entries {
            out.push_str(&format!(
                "## Chapter {} - Stage {}: {} (`{}`)\n\n",
                e.chapter, e.index_in_chapter, e.title, e.level_id
            ));
            out.push_str(&format!("- Par: {} shots / {} ticks\n", e.par_shots, e.par_ticks));
            if let Some(best) = &e.best_score {
                out.push_str(&format!(
                    "- Verified run: score {}, {} shots, {} ticks, {:.1}% accuracy, {} optional collectibles\n",
                    best.total_score,
                    best.shots_fired,
                    best.elapsed_ticks,
                    best.accuracy_millipct as f64 / 1000.0,
                    best.optional_collectibles
                ));
            }
            out.push_str(&format!("- Field note: {}\n", e.field_note));
            if !e.route_summary.is_empty() {
                out.push_str("- Route:\n");
                for step in &e.route_summary {
                    out.push_str(&format!(
                        "  {}. {} -> `{}`\n",
                        step.step_index + 1,
                        step.action,
                        step.target_or_zone
                    ));
                }
            }
            out.push('\n');
        }
        out
    }
}
