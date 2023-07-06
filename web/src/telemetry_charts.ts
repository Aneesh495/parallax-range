import type { PulseOverlayFrame, WorldSnapshot } from "./types.js";

export interface TelemetrySamplePoint {
  tick: number;
  breathStamina: number;
  swayMagnitudeMrad: number;
  activePulses: number;
  completedObjectives: number;
}

/** Rolling fixed-capacity time-series buffer driving live HUD telemetry sparklines. */
export class TelemetrySparklineHistory {
  private samples: TelemetrySamplePoint[] = [];
  constructor(private readonly maxLen = 180) {}

  public pushSnapshot(snap: WorldSnapshot): void {
    const last = this.samples[this.samples.length - 1];
    if (last && last.tick === snap.tick) return;
    if (last && snap.tick < last.tick) {
      this.samples = [];
    }
    const swayMrad = Math.hypot(snap.sway_offset[0], snap.sway_offset[1]) * 1000.0;
    const completedObj = Object.values(snap.objective_statuses).filter(
      (s) => s === "Completed"
    ).length;

    this.samples.push({
      tick: snap.tick,
      breathStamina: snap.breath_stamina,
      swayMagnitudeMrad: swayMrad,
      activePulses: snap.active_pulses.length,
      completedObjectives: completedObj,
    });
    if (this.samples.length > this.maxLen) {
      this.samples.shift();
    }
  }

  public clear(): void {
    this.samples = [];
  }

  public length(): number {
    return this.samples.length;
  }

  /** Renders live stamina & sway magnitude sparklines onto a small canvas panel. */
  public drawChart(canvas: HTMLCanvasElement): void {
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const w = canvas.width;
    const h = canvas.height;
    ctx.clearRect(0, 0, w, h);

    ctx.fillStyle = "#0c121e";
    ctx.fillRect(0, 0, w, h);

    ctx.strokeStyle = "rgba(120, 220, 255, 0.14)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(0, h * 0.5);
    ctx.lineTo(w, h * 0.5);
    ctx.stroke();

    if (this.samples.length < 2) {
      ctx.fillStyle = "#8aa0be";
      ctx.font = "11px ui-monospace, SFMono-Regular, monospace";
      ctx.fillText("Awaiting 60 Hz telemetry stream...", 10, Math.round(h * 0.55));
      return;
    }

    const n = this.samples.length;
    const stepX = w / Math.max(1, this.maxLen - 1);

    // 1. Breath stamina curve (cyan).
    ctx.strokeStyle = "#4be2ff";
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    for (let i = 0; i < n; i++) {
      const x = i * stepX;
      const y = h - 6 - this.samples[i].breathStamina * (h - 14);
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();

    // 2. Scope sway magnitude (amber, scaled to 6 mrad ceiling).
    ctx.strokeStyle = "#ffcb52";
    ctx.lineWidth = 1.3;
    ctx.beginPath();
    for (let i = 0; i < n; i++) {
      const x = i * stepX;
      const norm = Math.min(1.0, this.samples[i].swayMagnitudeMrad / 6.0);
      const y = h - 6 - norm * (h - 14);
      if (i === 0) ctx.moveTo(x, y);
      else ctx.lineTo(x, y);
    }
    ctx.stroke();

    const latest = this.samples[n - 1];
    ctx.fillStyle = "#d8e9ff";
    ctx.font = "10px ui-monospace, SFMono-Regular, monospace";
    ctx.fillText(
      `T=${latest.tick} | Stamina=${(latest.breathStamina * 100).toFixed(0)}% | Sway=${latest.swayMagnitudeMrad.toFixed(2)}mrad`,
      6,
      12
    );
  }
}

/**
 * Draws a clean XZ/XY dual-projection pulse flight preview inside the Replay inspector tab.
 */
export function drawPulseElevationMiniPlot(
  canvas: HTMLCanvasElement,
  traces: PulseOverlayFrame[]
): void {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const w = canvas.width;
  const h = canvas.height;
  ctx.clearRect(0, 0, w, h);
  ctx.fillStyle = "#0b111c";
  ctx.fillRect(0, 0, w, h);

  if (traces.length === 0) {
    ctx.fillStyle = "#8aa0be";
    ctx.font = "11px ui-monospace, SFMono-Regular, monospace";
    ctx.fillText("No recorded pulse trajectories yet.", 10, Math.round(h * 0.54));
    return;
  }

  let minZ = Infinity;
  let maxZ = -Infinity;
  let minY = Infinity;
  let maxY = -Infinity;
  for (const t of traces) {
    for (const p of t.polyline_world) {
      if (p.z < minZ) minZ = p.z;
      if (p.z > maxZ) maxZ = p.z;
      if (p.y < minY) minY = p.y;
      if (p.y > maxY) maxY = p.y;
    }
  }
  const spanZ = Math.max(10, maxZ - minZ);
  const spanY = Math.max(4, maxY - minY);

  const mapX = (z: number) => 12 + ((maxZ - z) / spanZ) * (w - 24);
  const mapY = (y: number) => h - 12 - ((y - minY) / spanY) * (h - 24);

  for (const tr of traces) {
    ctx.strokeStyle = tr.is_delayed_emission ? "#d973ff" : "#4cf5db";
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    tr.polyline_world.forEach((p, idx) => {
      const sx = mapX(p.z);
      const sy = mapY(p.y);
      if (idx === 0) ctx.moveTo(sx, sy);
      else ctx.lineTo(sx, sy);
    });
    ctx.stroke();

    ctx.fillStyle = "#ffdb57";
    for (const b of tr.bounce_points) {
      ctx.beginPath();
      ctx.arc(mapX(b.z), mapY(b.y), 3, 0, Math.PI * 2);
      ctx.fill();
    }
  }
}
