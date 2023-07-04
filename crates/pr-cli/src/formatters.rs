use pr_blindplay::{AccessibilityAssistReport, BlindPlaySuiteReport};
use pr_render::RenderBenchmarkReport;
use pr_verify::{AcceptanceSummary, CampaignAuditMatrixReport, VerificationSummary};

/// Renders an ASCII table summarizing hardware preset render scaling metrics (G06).
pub fn format_bench_ascii_table(report: &RenderBenchmarkReport) -> String {
    let mut out = String::new();
    out.push_str(&format!("Skyline Render Benchmark (scene={})\n", report.scene_id));
    out.push_str("+------------------+-----------+--------+--------+--------+--------+------------+\n");
    out.push_str("| Preset           | Frame     |  Spires| p50 ms | p95 ms | max ms | Avg Tris   |\n");
    out.push_str("+------------------+-----------+--------+--------+--------+--------+------------+\n");
    for p in &report.presets {
        let preset_name = format!("{:?}", p.preset);
        let res = format!("{}x{}", p.width, p.height);
        out.push_str(&format!(
            "| {:<16} | {:<9} | {:>6} | {:>6.2} | {:>6.2} | {:>6.2} | {:>10} |\n",
            preset_name, res, p.spire_count, p.p50_ms, p.p95_ms, p.max_ms, p.avg_triangles_per_frame
        ));
    }
    out.push_str("+------------------+-----------+--------+--------+--------+--------+------------+\n");
    out
}

/// Renders an ASCII table summarizing blind-play completions and onboarding issues (G04).
pub fn format_blindplay_ascii_table(
    suite: &BlindPlaySuiteReport,
    assists: &[AccessibilityAssistReport],
) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Blind-Play Summary: {}/{} passed ({} seeds/level)\n",
        suite.total_completions, suite.total_trials, suite.seeds_per_level
    ));
    out.push_str("+------------+---------+----------+-------------+--------------------+\n");
    out.push_str("| Level      | Ch      | Solved   | Med Ticks   | Dominant Error     |\n");
    out.push_str("+------------+---------+----------+-------------+--------------------+\n");
    for r in &suite.levels {
        let dom = r
            .error_counts
            .iter()
            .max_by_key(|(_, c)| *c)
            .map(|(k, c)| format!("{k:?}({c})"))
            .unwrap_or_else(|| "None".into());
        let solved = format!("{}/{}", r.completions, r.attempts);
        out.push_str(&format!(
            "| {:<10} | {:>7} | {:<8} | {:>11} | {:<18} |\n",
            r.level_id,
            r.chapter,
            solved,
            r.median_completion_ticks.unwrap_or(0),
            dom.chars().take(18).collect::<String>()
        ));
    }
    out.push_str("+------------+---------+----------+-------------+--------------------+\n");
    let assists_ok = assists
        .iter()
        .filter(|a| a.assisted_completions >= a.baseline_completions && a.reduced_shake_verified)
        .count();
    out.push_str(&format!(
        "Accessibility assist checks satisfied: {}/{}\n",
        assists_ok,
        assists.len()
    ));
    out
}

/// Renders a concise terminal verification report across Acceptance Gates G01-G06.
pub fn format_verification_summary(summary: &VerificationSummary) -> String {
    let mut out = String::new();
    out.push_str("Parallax Range Independent Verification Report\n");
    out.push_str("==============================================\n");
    out.push_str(&format!(
        "Bundle directory          : {}\n",
        summary.bundle_dir
    ));
    out.push_str(&format!(
        "SHA-256 manifest valid    : {}\n",
        summary.manifest_hashes_ok
    ));
    out.push_str(&format!(
        "Replays re-verified       : {}\n",
        summary.replays_reverified
    ));
    out.push_str(&format!(
        "Finale exact vs +1 tick   : {}\n",
        if summary.finale_exact_and_mistimed_ok {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "Semantic negative controls: {}\n",
        if summary.negative_controls_ok {
            "PASS"
        } else {
            "FAIL"
        }
    ));
    out.push_str(&format!(
        "All verification gates    : {}\n",
        if summary.all_verified { "PASS" } else { "FAIL" }
    ));
    out
}

/// Renders compact summary lines for acceptance run outputs.
pub fn format_acceptance_compact(acc: &AcceptanceSummary) -> String {
    format!(
        "Acceptance G01-G06: levels={}, oracle_dev={:.5}U, blind_completions={}/{}, compat={}, bench_presets={}, gates={}",
        acc.campaign_levels_verified,
        acc.oracle_report.max_endpoint_error_u,
        acc.blind_play_report.total_completions,
        acc.blind_play_report.total_trials,
        acc.compat_report.all_passed,
        acc.render_benchmark.presets.len(),
        if acc.all_gates_passed { "PASS" } else { "FAIL" }
    )
}

/// Renders campaign coverage and safety matrix as CSV text.
pub fn format_audit_matrix_csv(report: &CampaignAuditMatrixReport) -> String {
    let mut csv = String::from(
        "level_id,chapter,title,nominal_range_u,crosswind,par_shots,target_count,safe_walk_area_u2,exit_reachable,envelope_ok,has_optional_prism\n",
    );
    for r in &report.rows {
        let escaped_title = r.title.replace(',', " ");
        csv.push_str(&format!(
            "{},{},{},{:.2},{:.2},{},{},{:.2},{},{},{}\n",
            r.level_id,
            r.chapter,
            escaped_title,
            r.nominal_range_u,
            r.crosswind_magnitude,
            r.par_shots,
            r.target_count,
            r.safe_walk_area_u2,
            r.exit_reachable_safely,
            r.envelope_ok,
            r.has_optional_prism
        ));
    }
    csv
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_campaign::CampaignCatalog;
    use pr_render::run_skyline_render_benchmark;
    use pr_verify::build_campaign_audit_matrix;

    #[test]
    fn cli_formatters_render_tables_and_csv_cleanly() {
        let catalog = CampaignCatalog::load_default();
        let matrix = build_campaign_audit_matrix(&catalog);
        let csv = format_audit_matrix_csv(&matrix);
        assert!(csv.contains("ch01_01"));
        assert!(csv.contains("ch06_06"));

        let bench = run_skyline_render_benchmark(&catalog.stages[0].level, 2).expect("bench runs");
        let tbl = format_bench_ascii_table(&bench);
        assert!(tbl.contains("Preset"));
        assert!(tbl.contains("Compact480p"));
    }
}
