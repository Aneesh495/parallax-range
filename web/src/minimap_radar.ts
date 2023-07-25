import type { LevelManifest, WorldSnapshot } from "./types.js";

/**
 * Renders a top-down tactical city deck radar showing safe platforms, restricted-contact pads,
 * targets, player cone of sight, and active pulse footprints.
 */
export function drawCityDeckRadar(
  canvas: HTMLCanvasElement,
  level: LevelManifest,
  snap: WorldSnapshot
): void {
  const ctx = canvas.getContext("2d");
  if (!ctx) return;
  const w = canvas.width;
  const h = canvas.height;
  ctx.clearRect(0, 0, w, h);

  ctx.fillStyle = "#0a1019";
  ctx.fillRect(0, 0, w, h);

  let minX = -22;
  let maxX = 22;
  let minZ = -60;
  let maxZ = 16;
  for (const p of level.platforms) {
    if (p.bounds.min.x < minX) minX = p.bounds.min.x - 4;
    if (p.bounds.max.x > maxX) maxX = p.bounds.max.x + 4;
    if (p.bounds.min.z < minZ) minZ = p.bounds.min.z - 6;
    if (p.bounds.max.z > maxZ) maxZ = p.bounds.max.z + 4;
  }
  for (const t of snap.target_poses) {
    if (t.position.x < minX) minX = t.position.x - 5;
    if (t.position.x > maxX) maxX = t.position.x + 5;
    if (t.position.z < minZ) minZ = t.position.z - 5;
    if (t.position.z > maxZ) maxZ = t.position.z + 5;
  }

  const spanX = Math.max(10, maxX - minX);
  const spanZ = Math.max(10, maxZ - minZ);
  const scale = Math.min((w - 16) / spanX, (h - 16) / spanZ);
  const offX = (w - spanX * scale) * 0.5;
  const offY = (h - spanZ * scale) * 0.5;

  const mapX = (x: number) => offX + (x - minX) * scale;
  const mapY = (z: number) => offY + (z - minZ) * scale;

  // 1. Walkable decks vs crimson restricted pads.
  for (const p of level.platforms) {
    const rx = mapX(p.bounds.min.x);
    const ry = mapY(p.bounds.min.z);
    const rw = (p.bounds.max.x - p.bounds.min.x) * scale;
    const rh = (p.bounds.max.z - p.bounds.min.z) * scale;
    ctx.fillStyle = p.restricted_contact ? "rgba(218, 56, 56, 0.65)" : "rgba(56, 86, 122, 0.55)";
    ctx.strokeStyle = p.restricted_contact ? "#ff6868" : "#6ea2d8";
    ctx.lineWidth = 1;
    ctx.fillRect(rx, ry, rw, rh);
    ctx.strokeRect(rx, ry, rw, rh);
  }

  // 2. Non-decorative obstacles.
  ctx.fillStyle = "rgba(180, 170, 150, 0.45)";
  for (const o of level.obstacles) {
    if (o.decorative_skyline) continue;
    const rx = mapX(o.bounds.min.x);
    const ry = mapY(o.bounds.min.z);
    const rw = Math.max(2, (o.bounds.max.x - o.bounds.min.x) * scale);
    const rh = Math.max(2, (o.bounds.max.z - o.bounds.min.z) * scale);
    ctx.fillRect(rx, ry, rw, rh);
  }

  // 3. Exit marker.
  const ex = mapX(level.exit.center.x);
  const ey = mapY(level.exit.center.z);
  ctx.strokeStyle = snap.exit_unlocked ? "#4ef58e" : "#f4b740";
  ctx.lineWidth = 1.6;
  ctx.strokeRect(ex - 4, ey - 4, 8, 8);

  // 4. Pulse traces.
  for (const tr of snap.pulse_overlays) {
    ctx.strokeStyle = tr.is_delayed_emission ? "#d973ff" : "#4cf5db";
    ctx.lineWidth = 1.25;
    ctx.beginPath();
    tr.polyline_world.forEach((pt, idx) => {
      const px = mapX(pt.x);
      const py = mapY(pt.z);
      if (idx === 0) ctx.moveTo(px, py);
      else ctx.lineTo(px, py);
    });
    ctx.stroke();
  }

  // 5. Targets.
  for (const t of snap.target_poses) {
    const tx = mapX(t.position.x);
    const ty = mapY(t.position.z);
    ctx.fillStyle = t.activated ? "#55f591" : t.optional ? "#ffd850" : "#56e0ff";
    ctx.beginPath();
    ctx.arc(tx, ty, 3.2, 0, Math.PI * 2);
    ctx.fill();
  }

  // 6. Player arrow.
  const px = mapX(snap.player_position.x);
  const py = mapY(snap.player_position.z);
  const fx = Math.sin(snap.player_yaw);
  const fz = -Math.cos(snap.player_yaw);
  ctx.strokeStyle = "#ffffff";
  ctx.lineWidth = 2;
  ctx.beginPath();
  ctx.moveTo(px, py);
  ctx.lineTo(px + fx * 10, py + fz * 10);
  ctx.stroke();
  ctx.fillStyle = "#ffffff";
  ctx.beginPath();
  ctx.arc(px, py, 3.5, 0, Math.PI * 2);
  ctx.fill();
}
