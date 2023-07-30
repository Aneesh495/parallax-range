use pr_campaign::{
    CampaignCatalog, CampaignParAuditReport, audit_campaign_par_calibration, chapter_dossiers,
};
use pr_world::{LevelAtmosphereReport, audit_campaign_microclimates};

/// Formats a compact chapter dossier & difficulty progression overview banner for CLI commands.
pub fn format_chapter_dossier_banner() -> String {
    let dossiers = chapter_dossiers();
    let mut out = String::new();
    out.push_str("Parallax Range Elevated City Districts (Chapters 1-6)\n");
    out.push_str("+----+-----------------------------+------------------------------------------+\n");
    out.push_str("| Ch | District / Theme            | Mechanics Focus                          |\n");
    out.push_str("+----+-----------------------------+------------------------------------------+\n");
    for d in &dossiers {
        let title_col: String = d.district_name.chars().take(27).collect();
        let mech_col: String = d.optics_focus.chars().take(40).collect();
        out.push_str(&format!(
            "| {:>2} | {:<27} | {:<40} |\n",
            d.chapter, title_col, mech_col
        ));
    }
    out.push_str("+----+-----------------------------+------------------------------------------+\n");
    out
}

/// Formats par vs actual runtime shot/tick margins for all 36 campaign levels.
pub fn format_par_audit_table(report: &CampaignParAuditReport) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "Par Calibration Audit: {}/{} calibrated (mean shots={:.2}, mean ticks={:.1})\n",
        report.stages_calibrated,
        report.stages_checked,
        report.mean_actual_shots,
        report.mean_actual_ticks
    ));
    out.push_str("+----------+----+------+--------+------+--------+------+\n");
    out.push_str("| Level    | Ch | ParS | ActS   | ParT | ActT   | Ok   |\n");
    out.push_str("+----------+----+------+--------+------+--------+------+\n");
    for r in &report.rows {
        out.push_str(&format!(
            "| {:<8} | {:>2} | {:>4} | {:>6} | {:>4} | {:>6} | {:<4} |\n",
            r.level_id,
            r.chapter,
            r.par_shots,
            r.actual_shots_fired,
            r.par_ticks,
            r.actual_completion_ticks,
            if r.calibrated_ok { "PASS" } else { "FAIL" }
        ));
    }
    out.push_str("+----------+----+------+--------+------+--------+------+\n");
    out
}

/// Formats atmospheric extinction, visibility, and wind peak bounds per level.
pub fn format_atmosphere_table(reports: &[LevelAtmosphereReport]) -> String {
    let mut out = String::new();
    out.push_str("Atmospheric Visibility & Shear Summary (Koschmieder / Beer-Lambert)\n");
    out.push_str("+----------+-------------------+--------+---------+--------+--------+\n");
    out.push_str("| Level    | Theme             | Vis(U) | Clarity | Shimmer| PeakW  |\n");
    out.push_str("+----------+-------------------+--------+---------+--------+--------+\n");
    for r in reports {
        let th = format!("{:?}", r.theme);
        out.push_str(&format!(
            "| {:<8} | {:<17} | {:>6.0} | {:>7.3} | {:>6.2} | {:>6.1} |\n",
            r.level_id,
            th.chars().take(17).collect::<String>(),
            r.column.koschmieder_visibility_u,
            r.effective_sightline_clarity,
            r.column.mirage_shimmer_mrad,
            r.wind_gust_peak_u_per_t
        ));
    }
    out.push_str("+----------+-------------------+--------+---------+--------+--------+\n");
    out
}

/// Runs quick CLI diagnostic bundle over dossiers, par calibration, and atmospheric microclimates.
pub fn build_full_campaign_diagnostic_summary(catalog: &CampaignCatalog) -> Result<String, String> {
    let par = audit_campaign_par_calibration(catalog)?;
    let lvls = catalog.levels();
    let atmo = audit_campaign_microclimates(&lvls);

    let mut combined = String::new();
    combined.push_str(&format_chapter_dossier_banner());
    combined.push('\n');
    combined.push_str(&format_par_audit_table(&par));
    combined.push('\n');
    combined.push_str(&format_atmosphere_table(&atmo));
    Ok(combined)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tui_summary_formats_full_36_level_diagnostic_bundle() {
        let catalog = CampaignCatalog::load_default();
        let text = build_full_campaign_diagnostic_summary(&catalog).expect("builds summary");
        assert!(text.contains("Parallax Range Elevated City Districts"));
        assert!(text.contains("Par Calibration Audit: 36/36"));
        assert!(text.contains("ch06_06"));
    }
}
