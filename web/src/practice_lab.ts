import { queryServerBallistics, runServerPracticeAudit } from "./inspector_panel.js";

/**
 * Formats an interactive practice suite self-verification report + ballistic range card
 * so operators can drill specific physics modes outside the 36-level campaign.
 */
export async function runPracticeDiagnosticCard(tier: string, rangeU = 60, windX = 6): Promise<string> {
  const [suite, card] = await Promise.all([
    runServerPracticeAudit(tier, 2026),
    queryServerBallistics(rangeU, windX),
  ]);

  const lines = [
    `Practice Drill Suite (${suite.tier}, seed=${suite.seed})`,
    `Passed scenarios: ${suite.passed_count}/${suite.scenario_count} | is_campaign=false: ${suite.campaign_flags_all_false}`,
    `Coverage tags touched: ${suite.covered_labels}/20`,
    `--- Range Card @ wind_x=${windX.toFixed(1)} U/T ---`,
    `Hold (${rangeU.toFixed(0)}U): Zero=${card.recommended_zero_mrad.toFixed(2)} mrad | Windage=${card.windage_hold_mrad.toFixed(2)} mrad | Flight=${card.flight_ticks.toFixed(1)} T`,
    card.range_card_text.trimEnd(),
  ];

  if (suite.diagnostics.length > 0) {
    lines.push("Diagnostics:");
    for (const d of suite.diagnostics) {
      lines.push(`  ${d}`);
    }
  }
  return lines.join("\n");
}
