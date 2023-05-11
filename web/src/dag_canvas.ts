import type { LevelManifest, WorldSnapshot } from "./types.js";

/**
 * Renders the active level's Objective DAG onto an HTML5 2D Canvas with status-coded nodes
 * and dependency edges.
 */
export function drawObjectiveDagCanvas(
  canvas: HTMLCanvasElement,
  level: LevelManifest,
  snap: WorldSnapshot
): void {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const w = canvas.width;
  const h = canvas.height;
  ctx.clearRect(0, 0, w, h);

  const nodes = level.objective_dag.nodes;
  if (nodes.length === 0) return;

  const cols = new Map<string, number>();
  for (const n of nodes) {
    let depth = 0;
    for (const d of n.depends_on) {
      depth = Math.max(depth, (cols.get(d) ?? 0) + 1);
    }
    cols.set(n.id, depth);
  }
  const maxCol = Math.max(1, ...Array.from(cols.values()));
  const colCounts = new Map<number, number>();
  const coords = new Map<string, { x: number; y: number }>();

  for (const n of nodes) {
    const c = cols.get(n.id) ?? 0;
    const rowIdx = colCounts.get(c) ?? 0;
    colCounts.set(c, rowIdx + 1);
    const x = 24 + (c / Math.max(maxCol, 1)) * (w - 130);
    const y = 18 + rowIdx * 34;
    coords.set(n.id, { x, y });
  }

  ctx.strokeStyle = "#486185";
  ctx.lineWidth = 1.5;
  for (const n of nodes) {
    const dst = coords.get(n.id);
    if (!dst) continue;
    for (const dep of n.depends_on) {
      const src = coords.get(dep);
      if (!src) continue;
      ctx.beginPath();
      ctx.moveTo(src.x + 88, src.y + 11);
      ctx.lineTo(dst.x, dst.y + 11);
      ctx.stroke();
    }
  }

  ctx.font = "600 10px ui-monospace, SFMono-Regular, monospace";
  for (const n of nodes) {
    const p = coords.get(n.id);
    if (!p) continue;
    const st = snap.objective_statuses[n.id] ?? "Locked";
    ctx.fillStyle = st === "Completed" ? "#164e36" : st === "Available" ? "#163e52" : "#1a2232";
    ctx.strokeStyle = st === "Completed" ? "#4ef58e" : st === "Available" ? "#3be0d0" : "#44546d";
    ctx.fillRect(p.x, p.y, 88, 22);
    ctx.strokeRect(p.x, p.y, 88, 22);
    ctx.fillStyle = "#e6eef8";
    ctx.fillText(n.id.slice(0, 12), p.x + 6, p.y + 14);
  }
}
