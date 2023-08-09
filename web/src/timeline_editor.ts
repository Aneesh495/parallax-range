import type { WorldSnapshot } from "./types.js";

export interface EventTimelineMarker {
  tick: number;
  kind: string;
  detail: string;
  color: string;
}

/** Extracts categorized chronological causal markers for replay scrubbing and finale gate analysis. */
export function buildEventTimelineMarkers(snap: WorldSnapshot): EventTimelineMarker[] {
  return snap.recent_events.map((ev) => {
    let color = "#8fa3bf";
    if (ev.kind === "PulseFired") color = "#4be2ff";
    else if (ev.kind === "PulseReflected") color = "#ffcb52";
    else if (ev.kind === "TargetActivated") color = "#55f591";
    else if (ev.kind === "DelayedCausalEmission") color = "#d973ff";
    else if (ev.kind === "TargetRejected" || ev.kind === "NoncontactViolated") color = "#ff6868";
    return {
      tick: ev.tick,
      kind: ev.kind,
      detail: ev.detail,
      color,
    };
  });
}

/** Renders a clean multi-track tick timeline strip in a canvas highlighting fires, bounces, & delayed gate triggers. */
export function drawCausalTimelineStrip(
  canvas: HTMLCanvasElement,
  snap: WorldSnapshot,
  maxTick: number
): void {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const w = canvas.width;
  const h = canvas.height;
  ctx.clearRect(0, 0, w, h);
  ctx.fillStyle = "#0b111c";
  ctx.fillRect(0, 0, w, h);

  const span = Math.max(60, maxTick, snap.tick);
  ctx.strokeStyle = "#26344b";
  ctx.lineWidth = 1;
  ctx.beginPath();
  ctx.moveTo(10, h * 0.55);
  ctx.lineTo(w - 10, h * 0.55);
  ctx.stroke();

  const markers = buildEventTimelineMarkers(snap);
  for (const m of markers) {
    const x = 10 + (m.tick / span) * (w - 20);
    ctx.strokeStyle = m.color;
    ctx.beginPath();
    ctx.moveTo(x, 12);
    ctx.lineTo(x, h - 8);
    ctx.stroke();

    ctx.fillStyle = m.color;
    ctx.beginPath();
    ctx.arc(x, h * 0.55, 3, 0, Math.PI * 2);
    ctx.fill();
  }

  // Current playhead marker.
  const curX = 10 + (snap.tick / span) * (w - 20);
  ctx.strokeStyle = "#ffffff";
  ctx.lineWidth = 1.6;
  ctx.beginPath();
  ctx.moveTo(curX, 6);
  ctx.lineTo(curX, h - 4);
  ctx.stroke();

  ctx.fillStyle = "#cfe2ff";
  ctx.font = "10px ui-monospace, SFMono-Regular, monospace";
  ctx.fillText(`Causal Events (${markers.length}) @ Tick ${snap.tick}`, 8, 12);
}
