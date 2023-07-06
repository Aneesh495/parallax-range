import { projectToScreen } from "./math3d.js";
import type { LevelManifest, Vec3, WorldSnapshot } from "./types.js";

/**
 * Renders non-intrusive 3D editor & sightline inspection gizmos onto the HUD canvas
 * when authoring or inspecting stage targets (walkway bounds + exit zone anchor).
 */
export function drawEditorSightlineGizmos(
  ctx: CanvasRenderingContext2D,
  vp: Float32Array,
  width: number,
  height: number,
  level: LevelManifest,
  snap: WorldSnapshot
): void {
  const eye: Vec3 = {
    x: snap.player_position.x,
    y: snap.player_position.y + 1.65,
    z: snap.player_position.z,
  };

  ctx.save();
  ctx.font = "10px ui-monospace, SFMono-Regular, monospace";

  // Exit zone vertical beacon ring.
  const exitProj = projectToScreen(vp, level.exit.center, width, height);
  if (exitProj.visible) {
    ctx.strokeStyle = snap.exit_unlocked ? "#55f591" : "#f4b740";
    ctx.lineWidth = 1.6;
    ctx.beginPath();
    ctx.arc(exitProj.x, exitProj.y, 13, 0, Math.PI * 2);
    ctx.stroke();
    ctx.fillStyle = snap.exit_unlocked ? "#55f591" : "#f4b740";
    ctx.fillText(snap.exit_unlocked ? "EXIT UNLOCKED" : "EXIT LOCKED", exitProj.x + 16, exitProj.y + 4);
  }

  // Sightline rays to active/locked targets for layout readability.
  const eyeProj = projectToScreen(vp, { x: eye.x, y: eye.y - 0.15, z: eye.z - 0.6 }, width, height);
  for (const t of snap.target_poses) {
    const p = projectToScreen(vp, t.position, width, height);
    if (!p.visible) continue;
    ctx.strokeStyle = t.activated
      ? "rgba(85, 245, 145, 0.32)"
      : "rgba(110, 235, 255, 0.25)";
    ctx.setLineDash([4, 4]);
    if (eyeProj.visible) {
      ctx.beginPath();
      ctx.moveTo(eyeProj.x, eyeProj.y);
      ctx.lineTo(p.x, p.y);
      ctx.stroke();
    }
    ctx.setLineDash([]);
    ctx.fillStyle = t.activated ? "#55f591" : "#a8d8ff";
    const dist = Math.hypot(t.position.x - eye.x, t.position.y - eye.y, t.position.z - eye.z);
    ctx.fillText(`${t.callout} (${dist.toFixed(0)}U)`, p.x + 12, p.y + 12);
  }

  ctx.restore();
}
