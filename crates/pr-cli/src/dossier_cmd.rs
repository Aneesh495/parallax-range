use anyhow::Result;
use pr_blindplay::{format_assist_ab_markdown, run_assist_ab_study};
use pr_campaign::{
    CampaignCatalog, build_all_campaign_field_cards, build_weekly_gauntlet,
    execute_challenge_contract, format_field_cards_markdown,
};
use pr_verify::build_campaign_audit_matrix;
use pr_world::{audit_campaign_microclimates, audit_level_envelope};
use std::fs;
use std::path::Path;

/// Exports comprehensive optical field cards, A/B assist validation results,
/// chapter envelopes, and weekly gauntlet contracts into `out_dir`.
pub fn export_campaign_dossiers(catalog: &CampaignCatalog, out_dir: &Path) -> Result<()> {
    fs::create_dir_all(out_dir)?;

    let matrix = build_campaign_audit_matrix(catalog);
    fs::write(
        out_dir.join("campaign_audit_matrix.csv"),
        crate::formatters::format_audit_matrix_csv(&matrix),
    )?;

    let cards = build_all_campaign_field_cards(catalog);
    let cards_md = format_field_cards_markdown(&cards);
    fs::write(out_dir.join("tactical_field_cards.md"), cards_md)?;
    fs::write(
        out_dir.join("tactical_field_cards.json"),
        serde_json::to_vec_pretty(&cards)?,
    )?;

    let assist_report = run_assist_ab_study(catalog, 2, None);
    let assist_md = format_assist_ab_markdown(&assist_report);
    fs::write(out_dir.join("assist_ab_study.md"), assist_md)?;
    fs::write(
        out_dir.join("assist_ab_study.json"),
        serde_json::to_vec_pretty(&assist_report)?,
    )?;

    let lvls = catalog.levels();
    let envelopes: Vec<_> = lvls.iter().map(|l| audit_level_envelope(l)).collect();
    fs::write(
        out_dir.join("chapter_envelopes.json"),
        serde_json::to_vec_pretty(&envelopes)?,
    )?;

    let atmo = audit_campaign_microclimates(&lvls);
    fs::write(
        out_dir.join("atmospheric_microclimates.json"),
        serde_json::to_vec_pretty(&atmo)?,
    )?;

    let gauntlet = build_weekly_gauntlet(catalog, "2026-W52");
    let mut gauntlet_outcomes = Vec::new();
    for c in &gauntlet {
        gauntlet_outcomes.push(execute_challenge_contract(catalog, c).map_err(anyhow::Error::msg)?);
    }
    fs::write(
        out_dir.join("weekly_gauntlet_2026_W52.json"),
        serde_json::to_vec_pretty(&gauntlet_outcomes)?,
    )?;

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dossier_export_writes_all_verification_artifacts() {
        let catalog = CampaignCatalog::load_default();
        let tmp = std::env::temp_dir().join("pr_dossier_unit_test");
        let _ = fs::remove_dir_all(&tmp);
        export_campaign_dossiers(&catalog, &tmp).expect("exports dossiers");
        assert!(tmp.join("tactical_field_cards.md").exists());
        assert!(tmp.join("assist_ab_study.md").exists());
        assert!(tmp.join("chapter_envelopes.json").exists());
        assert!(tmp.join("atmospheric_microclimates.json").exists());
        assert!(tmp.join("weekly_gauntlet_2026_W52.json").exists());
        let _ = fs::remove_dir_all(&tmp);
    }
}
