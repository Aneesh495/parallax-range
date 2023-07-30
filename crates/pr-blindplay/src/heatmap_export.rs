use crate::agent::BlindPlayErrorKind;
use crate::report::BlindPlaySuiteReport;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Chapter-level aggregated error taxonomy & completion efficiency metrics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChapterHeatmapRow {
    pub chapter: u8,
    pub level_count: usize,
    pub total_attempts: usize,
    pub total_completions: usize,
    pub completion_rate: f64,
    pub mean_shots_per_trial: f64,
    pub median_tick_avg: f64,
    pub error_counts: BTreeMap<String, u32>,
}

/// Complete cross-chapter heatmap report derived from multi-seed `BlindPlaySuiteReport`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlindPlayChapterHeatmap {
    pub seeds_per_level: usize,
    pub chapters: Vec<ChapterHeatmapRow>,
    pub hardest_chapter: u8,
    pub total_error_events: u32,
}

fn error_label(k: BlindPlayErrorKind) -> &'static str {
    match k {
        BlindPlayErrorKind::SwayJitterMiss => "SwayJitter",
        BlindPlayErrorKind::WindUndercompensation => "WindDrift",
        BlindPlayErrorKind::OccludedByCoverOrScreen => "Occluded",
        BlindPlayErrorKind::GateTimingMiss => "GateTiming",
        BlindPlayErrorKind::InsufficientBounce => "BounceChain",
        BlindPlayErrorKind::NavigationTimeout => "Timeout",
    }
}

/// Aggregates a `BlindPlaySuiteReport` into ordered Chapter 1..=6 diagnostic rows.
pub fn build_chapter_error_heatmap(suite: &BlindPlaySuiteReport) -> BlindPlayChapterHeatmap {
    let mut grouped: BTreeMap<u8, Vec<&crate::report::BlindPlayLevelReport>> = BTreeMap::new();
    for lvl in &suite.levels {
        grouped.entry(lvl.chapter).or_default().push(lvl);
    }

    let mut chapters = Vec::new();
    let mut hardest_chapter = 1u8;
    let mut lowest_rate = 2.0_f64;
    let mut total_error_events = 0u32;

    for (ch, list) in grouped {
        let mut attempts = 0usize;
        let mut completions = 0usize;
        let mut shots_sum = 0.0_f64;
        let mut tick_sum = 0.0_f64;
        let mut tick_n = 0usize;
        let mut errors: BTreeMap<String, u32> = BTreeMap::new();

        for r in &list {
            attempts += r.attempts;
            completions += r.completions;
            shots_sum += r.mean_shots_fired;
            if let Some(m) = r.median_completion_ticks {
                tick_sum += m as f64;
                tick_n += 1;
            }
            for (k, &v) in &r.error_counts {
                *errors.entry(error_label(*k).to_string()).or_insert(0) += v;
                total_error_events += v;
            }
        }

        let rate = completions as f64 / attempts.max(1) as f64;
        if rate < lowest_rate {
            lowest_rate = rate;
            hardest_chapter = ch;
        }

        chapters.push(ChapterHeatmapRow {
            chapter: ch,
            level_count: list.len(),
            total_attempts: attempts,
            total_completions: completions,
            completion_rate: rate,
            mean_shots_per_trial: shots_sum / list.len().max(1) as f64,
            median_tick_avg: if tick_n > 0 { tick_sum / tick_n as f64 } else { 0.0 },
            error_counts: errors,
        });
    }

    BlindPlayChapterHeatmap {
        seeds_per_level: suite.seeds_per_level,
        chapters,
        hardest_chapter,
        total_error_events,
    }
}

/// Renders a crisp color-coded SVG heatmap matrix (`chapter x error_category`).
pub fn render_blindplay_heatmap_svg(map: &BlindPlayChapterHeatmap) -> String {
    let cols = [
        "SwayJitter",
        "WindDrift",
        "Occluded",
        "GateTiming",
        "BounceChain",
        "Timeout",
    ];
    let left = 110;
    let top = 48;
    let cw = 74;
    let ch_h = 34;
    let width = left + cols.len() * cw + 24;
    let height = top + map.chapters.len().max(1) * ch_h + 34;

    let max_val = map
        .chapters
        .iter()
        .flat_map(|r| r.error_counts.values().copied())
        .max()
        .unwrap_or(1)
        .max(1) as f64;

    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n"
    );
    svg.push_str("<rect width=\"100%\" height=\"100%\" fill=\"#0d131f\"/>\n");
    svg.push_str("<text x=\"16\" y=\"24\" fill=\"#e6f0ff\" font-family=\"monospace\" font-size=\"13\">Parallax Range Blind-Play Error Heatmap</text>\n");

    for (ci, name) in cols.iter().enumerate() {
        let x = left + ci * cw + 4;
        svg.push_str(&format!(
            "<text x=\"{x}\" y=\"{}\" fill=\"#9ab2d1\" font-family=\"monospace\" font-size=\"10\">{name}</text>\n",
            top - 8
        ));
    }

    for (ri, row) in map.chapters.iter().enumerate() {
        let y = top + ri * ch_h;
        svg.push_str(&format!(
            "<text x=\"14\" y=\"{}\" fill=\"#d8e6f8\" font-family=\"monospace\" font-size=\"11\">Ch {} ({:.0}%)</text>\n",
            y + 21,
            row.chapter,
            row.completion_rate * 100.0
        ));
        for (ci, key) in cols.iter().enumerate() {
            let v = row.error_counts.get(*key).copied().unwrap_or(0);
            let t = (v as f64 / max_val).clamp(0.0, 1.0);
            let r_col = (24.0 + 215.0 * t).round() as u8;
            let g_col = (34.0 + 85.0 * (1.0 - t * 0.5)).round() as u8;
            let b_col = (52.0 + 30.0 * (1.0 - t)).round() as u8;
            let x = left + ci * cw;
            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"3\" fill=\"#{:02x}{:02x}{:02x}\" stroke=\"#1f2c40\"/>\n",
                x + 2,
                y + 2,
                cw - 4,
                ch_h - 4,
                r_col,
                g_col,
                b_col
            ));
            svg.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" fill=\"#ffffff\" font-family=\"monospace\" font-size=\"11\" text-anchor=\"middle\">{v}</text>\n",
                x + cw / 2,
                y + 21
            ));
        }
    }

    svg.push_str("</svg>\n");
    svg
}

/// Formats a Markdown table of blind-play chapter pass rates and errors.
pub fn format_heatmap_markdown(map: &BlindPlayChapterHeatmap) -> String {
    let mut md = String::new();
    md.push_str("## Blind-Play Chapter Error Distribution\n\n");
    md.push_str("| Chapter | Levels | Solved | Completion | Mean Shots | Avg Med Ticks |\n");
    md.push_str("| ---: | ---: | ---: | ---: | ---: | ---: |\n");
    for r in &map.chapters {
        md.push_str(&format!(
            "| {} | {} | {}/{} | {:.1}% | {:.2} | {:.1} |\n",
            r.chapter,
            r.level_count,
            r.total_completions,
            r.total_attempts,
            r.completion_rate * 100.0,
            r.mean_shots_per_trial,
            r.median_tick_avg
        ));
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::report::run_blind_play_suite;
    use pr_campaign::CampaignCatalog;

    #[test]
    fn heatmap_export_generates_valid_svg_and_markdown() {
        let catalog = CampaignCatalog::load_default();
        let suite = run_blind_play_suite(&catalog, 2, Some(6));
        let map = build_chapter_error_heatmap(&suite);
        assert!(!map.chapters.is_empty());
        let svg = render_blindplay_heatmap_svg(&map);
        assert!(svg.contains("<svg") && svg.contains("</svg>"));
        let md = format_heatmap_markdown(&map);
        assert!(md.contains("Blind-Play Chapter Error Distribution"));
    }
}
