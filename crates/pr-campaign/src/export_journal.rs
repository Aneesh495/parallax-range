use crate::journal::CampaignPlayJournal;

/// Exports the 36-stage Play Journal as RFC-4180 compatible CSV for spreadsheet analysis.
pub fn export_journal_csv(journal: &CampaignPlayJournal) -> String {
    let mut out = String::from(
        "chapter,stage,level_id,title,par_shots,par_ticks,completed,score,shots_fired,elapsed_ticks,accuracy_pct,collectibles\n",
    );
    for e in &journal.entries {
        let (done, score, shots, ticks, acc, coll) = match &e.best_score {
            Some(b) => (
                b.completed,
                b.total_score,
                b.shots_fired,
                b.elapsed_ticks,
                b.accuracy_millipct as f64 / 1000.0,
                b.optional_collectibles,
            ),
            None => (false, 0, 0, 0, 0.0, 0),
        };
        let safe_title = e.title.replace('"', "\"\"");
        out.push_str(&format!(
            "{},{},{},\"{}\",{},{},{},{},{},{},{:.2},{}\n",
            e.chapter,
            e.index_in_chapter,
            e.level_id,
            safe_title,
            e.par_shots,
            e.par_ticks,
            done,
            score,
            shots,
            ticks,
            acc,
            coll
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::CampaignCatalog;
    use crate::challenge::{ChallengeModifier, MedalRank, apply_challenge_modifier, evaluate_medal_rank};
    use crate::persistence::CampaignSaveState;
    use crate::route_graph::summarize_chapter_routes;
    use crate::scoring::compute_level_score;
    use crate::story_notes::chapter_dossiers;
    use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};

    #[test]
    fn story_dossiers_challenges_route_graph_and_csv_export_work() {
        let dossiers = chapter_dossiers();
        assert_eq!(dossiers.len(), 6);

        let catalog = CampaignCatalog::load_default();
        let save = CampaignSaveState::new_clean_start("p", &catalog.ordered_ids());
        let journal = catalog.build_initial_journal();
        let routes = summarize_chapter_routes(&catalog, &save, &journal);
        assert_eq!(routes.len(), 6);
        assert_eq!(routes[0].unlocked_stages, 1);

        let csv = export_journal_csv(&journal);
        assert_eq!(csv.lines().count(), 37);

        let stage = catalog.find("ch01_01").unwrap();
        let (mod_lvl, mod_cfg, mod_set) = apply_challenge_modifier(
            &stage.level,
            &PulsePhysicsConfig::default(),
            &ScopeSettings::default(),
            ChallengeModifier::StrictCapacitorPar,
        );
        assert_eq!(mod_lvl.difficulty.pulse_capacitor_limit, Some(1));

        let inputs = catalog.synthesize_reference_trace("ch01_01", &mod_cfg, &mod_set).unwrap();
        let mut world = SimulationWorld::new(mod_lvl, mod_cfg, mod_set).unwrap();
        for f in &inputs {
            world.step_tick(f);
        }
        let sc = compute_level_score(&world, 0, world.state_hash());
        let medal = evaluate_medal_rank(&sc, 1, 160);
        assert!(matches!(medal, MedalRank::ZenithPar | MedalRank::Gold));
    }
}
