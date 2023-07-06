import type { PulseOverlayFrame, WorldSnapshot } from "./types.js";

export interface ReplayDeltaSummary {
  totalTraces: number;
  delayedEmissions: number;
  totalBounces: number;
  totalOcclusions: number;
  activatedTargets: string[];
  outcomeLine: string;
}

/** Summarizes recorded pulses, bounce hops, occlusions, and delayed causal emissions. */
export function summarizeReplayTraces(snap: WorldSnapshot): ReplayDeltaSummary {
  const traces: PulseOverlayFrame[] = snap.pulse_overlays;
  let delayed = 0;
  let bounces = 0;
  let occlusions = 0;
  for (const t of traces) {
    if (t.is_delayed_emission) delayed++;
    bounces += t.bounce_points.length;
    occlusions += t.occlusion_points.length;
  }
  const activated = snap.target_poses.filter((t) => t.activated).map((t) => t.id);
  const status = snap.completed
    ? `COMPLETED @ tick ${snap.completion_tick ?? snap.tick}`
    : snap.failed_reason
      ? `FAILED: ${snap.failed_reason}`
      : `IN PROGRESS @ tick ${snap.tick}`;

  return {
    totalTraces: traces.length,
    delayedEmissions: delayed,
    totalBounces: bounces,
    totalOcclusions: occlusions,
    activatedTargets: activated,
    outcomeLine: status,
  };
}

/** Formats multi-line replay inspector metrics for the UI witness box. */
export function formatReplaySummaryText(
  snap: WorldSnapshot,
  mistimedActive: boolean
): string {
  const s = summarizeReplayTraces(snap);
  const mode = mistimedActive ? "+1 Tick Mistimed Variant" : "Exact Reference Trace";
  const cap =
    snap.remaining_capacitor !== null ? `Capacitor left: ${snap.remaining_capacitor}` : "Unlimited cap";
  return [
    `Mode: ${mode}`,
    `Outcome: ${s.outcomeLine}`,
    `Pulses: ${s.totalTraces} (Delayed: ${s.delayedEmissions}, Bounces: ${s.totalBounces}, Occlusions: ${s.totalOcclusions})`,
    `Activated targets (${s.activatedTargets.length}): ${s.activatedTargets.join(", ") || "none"}`,
    `Shots: ${snap.shots_fired} fired / ${snap.shots_hit} hit | ${cap}`,
    `SHA-256: ${snap.state_sha256.slice(0, 16)}...`,
  ].join("\n");
}
