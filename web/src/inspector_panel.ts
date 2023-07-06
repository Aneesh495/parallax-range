import type { BallisticSolutionQuery } from "./ballistics_hud.js";

export interface StageInspectorBundle {
  level_id: string;
  route_report: {
    spawn_grounded: boolean;
    exit_reachable: boolean;
    safe_platform_count: number;
    shortest_safe_path_u: number | null;
    headroom_clearance_violations: string[];
  };
  skyline_audit: {
    prop_count: number;
    min_clearance_to_play_u: number;
  };
  lint_findings: {
    severity: string;
    code: string;
    message: string;
  }[];
}

export interface PracticeSuiteReport {
  seed: number;
  tier: string;
  scenario_count: number;
  passed_count: number;
  campaign_flags_all_false: boolean;
  covered_labels: number;
  diagnostics: string[];
}

export interface ReplayForensicReport {
  level_id: string;
  pulse_count: number;
  bounces_observed: number;
  occlusions_observed: number;
  energy_conserved: boolean;
  summary_note?: string;
}

/** Fetches stage route reachability, skyline clearance, and static editor lints. */
export async function fetchStageInspectorReport(levelId: string): Promise<StageInspectorBundle> {
  const res = await fetch(`/api/inspector/stage/${encodeURIComponent(levelId)}`);
  if (!res.ok) {
    throw new Error(`Stage inspector error (${res.status}): ${await res.text()}`);
  }
  return (await res.json()) as StageInspectorBundle;
}

/** Fetches live self-verification summary over the 8 parametric practice drill scenarios. */
export async function runServerPracticeAudit(tier: string, seed = 2026): Promise<PracticeSuiteReport> {
  const res = await fetch(
    `/api/inspector/practice/${encodeURIComponent(tier)}/${Math.trunc(seed)}`
  );
  if (!res.ok) {
    throw new Error(`Practice audit error (${res.status}): ${await res.text()}`);
  }
  return (await res.json()) as PracticeSuiteReport;
}

/** Fetches bilinear range card and holdover calculation from the physics solver. */
export async function queryServerBallistics(
  rangeU: number,
  windX: number
): Promise<BallisticSolutionQuery> {
  const res = await fetch(
    `/api/inspector/ballistics/${encodeURIComponent(rangeU.toFixed(1))}/${encodeURIComponent(windX.toFixed(1))}`
  );
  if (!res.ok) {
    throw new Error(`Ballistics query error (${res.status}): ${await res.text()}`);
  }
  return (await res.json()) as BallisticSolutionQuery;
}

/** Formats inspector diagnostics cleanly into a preformatted panel string. */
export function formatInspectorBundleText(bundle: StageInspectorBundle): string {
  const r = bundle.route_report;
  const lines = [
    `Stage: ${bundle.level_id}`,
    `Spawn grounded: ${r.spawn_grounded} | Safe exit reachable: ${r.exit_reachable}`,
    `Safe decks: ${r.safe_platform_count} | Shortest path: ${
      r.shortest_safe_path_u !== null ? `${r.shortest_safe_path_u.toFixed(1)} U` : "n/a"
    }`,
    `Skyline props: ${bundle.skyline_audit.prop_count} (min gap ${bundle.skyline_audit.min_clearance_to_play_u.toFixed(1)} U)`,
    `Headroom issues: ${r.headroom_clearance_violations.length} | Lint findings: ${bundle.lint_findings.length}`,
  ];
  for (const lf of bundle.lint_findings.slice(0, 4)) {
    lines.push(`  [${lf.severity}] ${lf.code}: ${lf.message}`);
  }
  return lines.join("\n");
}
