use crate::gates::AcceptanceSummary;

/// Renders a structured Markdown acceptance & benchmark evidence report from `AcceptanceSummary`.
pub fn format_acceptance_markdown(summary: &AcceptanceSummary) -> String {
    let mut out = String::new();
    out.push_str("# Parallax Range Acceptance Evidence Summary\n\n");
    out.push_str(&format!(
        "- Campaign levels verified: `{}`\n",
        summary.campaign_levels_verified
    ));
    out.push_str(&format!(
        "- Practice lanes verified (excluded from campaign count): `{}`\n",
        summary.practice_lanes_verified
    ));
    out.push_str(&format!(
        "- Clean-start credits unlocked: `{}`\n",
        summary.clean_start_credits_unlocked
    ));
    out.push_str(&format!(
        "- Khronos glTF 2.0 (.glb) exports validated: `{}`\n",
        summary.gltf_exports_validated
    ));
    out.push_str(&format!(
        "- Native 3D PNG captures rendered: `{}`\n\n",
        summary.captures_rendered
    ));

    out.push_str("## Gate Status\n\n| Gate | Status | Summary |\n|---|---|---|\n");
    for g in &summary.gates {
        out.push_str(&format!(
            "| {} | {} | {} |\n",
            g.gate_id,
            if g.passed { "PASS" } else { "FAIL" },
            g.summary
        ));
    }

    out.push_str("\n## Finale Exact vs +1 Tick Mistimed Demonstration\n\n");
    let f = &summary.finale_demonstration;
    out.push_str(&format!(
        "- Level: `{}` | Exact shot tick `{}` completed=`{}` | +1 tick `{}` completed=`{}` | Distinct valid outcomes=`{}`\n",
        f.level_id,
        f.exact_fire_tick,
        f.exact_completed,
        f.mistimed_fire_tick,
        f.mistimed_completed,
        f.valid_distinct_outcomes
    ));

    out.push_str("\n## Hardware Preset Render Latency (G06)\n\n| Preset | Resolution | Spires | p50 (ms) | p95 (ms) | Max (ms) | Avg Tris |\n|---|---|---|---|---|---|---|\n");
    for p in &summary.render_benchmark.presets {
        out.push_str(&format!(
            "| {:?} | {}x{} | {} | {:.2} | {:.2} | {:.2} | {} |\n",
            p.preset, p.width, p.height, p.spire_count, p.p50_ms, p.p95_ms, p.max_ms, p.avg_triangles_per_frame
        ));
    }

    out.push_str("\n## Semantic Negative Controls (G05)\n\n| Control | Hashes Recomputed | Rejected |\n|---|---|---|\n");
    for nc in &summary.negative_controls.controls {
        out.push_str(&format!(
            "| {} | {} | {} |\n",
            nc.control_id, nc.hashes_recomputed, nc.rejected_as_expected
        ));
    }

    out
}
