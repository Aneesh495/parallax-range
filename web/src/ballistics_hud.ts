import type { LevelManifest, Vec3, WorldSnapshot, ZoomStep } from "./types.js";

export interface BallisticSolutionQuery {
  range_u: number;
  crosswind_x: number;
  flight_ticks: number;
  gravity_drop_u: number;
  wind_deflection_u: number;
  elevation_hold_mrad: number;
  windage_hold_mrad: number;
  recommended_zero_mrad: number;
  range_card_text: string;
}

function zoomMag(z: ZoomStep): number {
  switch (z) {
    case "X1":
      return 1.0;
    case "X2_5":
      return 2.5;
    case "X6":
      return 6.0;
    case "X12":
      return 12.0;
  }
}

/**
 * Estimates optical slant distance along current aim ray against level targets or terrain,
 * then computes analytic ballistic gravity & crosswind mil-dot holdover indicators.
 */
export function estimateAimBallisticOverlay(
  level: LevelManifest,
  snap: WorldSnapshot
): {
  nearestTargetId: string | null;
  slantRangeU: number;
  predictedDropMrad: number;
  windageHoldMrad: number;
  localCrosswindX: number;
} {
  const eye: Vec3 = {
    x: snap.player_position.x,
    y: snap.player_position.y + 1.65,
    z: snap.player_position.z,
  };
  const yaw = snap.player_yaw + snap.sway_offset[0];
  const pitch = snap.player_pitch + snap.sway_offset[1] + snap.settings.zero_elevation_mrad * 0.001;
  const dir: Vec3 = {
    x: Math.sin(yaw) * Math.cos(pitch),
    y: Math.sin(pitch),
    z: -Math.cos(yaw) * Math.cos(pitch),
  };

  let bestTargetId: string | null = null;
  let bestCos = Math.cos((6.0 * Math.PI) / 180);
  let bestDist = 36.0;

  for (const t of snap.target_poses) {
    const dx = t.position.x - eye.x;
    const dy = t.position.y - eye.y;
    const dz = t.position.z - eye.z;
    const d = Math.hypot(dx, dy, dz);
    if (d < 1.0) continue;
    const dot = (dx * dir.x + dy * dir.y + dz * dir.z) / d;
    if (dot > bestCos) {
      bestCos = dot;
      bestTargetId = t.id;
      bestDist = d;
    }
  }

  const speed = 110.0;
  const grav = 14.0;
  const tFlight = bestDist / speed;
  const dropU = 0.5 * grav * tFlight * tFlight;
  const predictedDropMrad = Math.atan2(dropU, Math.max(1.0, bestDist)) * 1000.0;

  const cosY = Math.cos(snap.player_yaw);
  const sinY = Math.sin(snap.player_yaw);
  const localCrosswindX =
    level.weather.base_wind.x * cosY - level.weather.base_wind.z * sinY;
  const windDeflectU = 0.5 * (localCrosswindX * 0.65) * tFlight * tFlight;
  const windageHoldMrad = -Math.atan2(windDeflectU, Math.max(1.0, bestDist)) * 1000.0;

  return {
    nearestTargetId: bestTargetId,
    slantRangeU: bestDist,
    predictedDropMrad,
    windageHoldMrad,
    localCrosswindX,
  };
}

/**
 * Draws the calibrated mil-dot reticle stadia, wind compass vector, zero-hold diamond,
 * and breath-stabilization gauge over the WebGL2 viewport HUD canvas.
 */
export function drawTacticalBallisticOverlay(
  ctx: CanvasRenderingContext2D,
  width: number,
  height: number,
  level: LevelManifest,
  snap: WorldSnapshot
): void {
  const cx = width * 0.5;
  const cy = height * 0.5;
  const zoom = zoomMag(snap.settings.zoom);
  const overlay = estimateAimBallisticOverlay(level, snap);

  const primary = snap.settings.high_contrast_reticle ? "#fff85a" : "#78f0ff";
  const amber = "#ffcb52";
  const radius = Math.max(38, Math.round(height * 0.27));
  const pxPerMrad = Math.min(9.0, Math.max(2.4, 2.8 * Math.sqrt(zoom)));

  ctx.save();
  ctx.strokeStyle = primary;
  ctx.fillStyle = primary;
  ctx.lineWidth = 1.25;

  // Calibrated 1..4 mrad horizontal & vertical stadia hash marks.
  for (let mil = 1; mil <= 4; mil++) {
    const off = mil * pxPerMrad;
    if (off >= radius - 6) break;
    const h = mil % 2 === 0 ? 6 : 3.5;
    ctx.beginPath();
    ctx.moveTo(cx - off, cy - h);
    ctx.lineTo(cx - off, cy + h);
    ctx.moveTo(cx + off, cy - h);
    ctx.lineTo(cx + off, cy + h);
    ctx.moveTo(cx - h, cy + off);
    ctx.lineTo(cx + h, cy + off);
    ctx.moveTo(cx - h, cy - off);
    ctx.lineTo(cx + h, cy - off);
    ctx.stroke();
  }

  // Analytic ballistic drop + windage hold diamond when locked near a target.
  if (overlay.nearestTargetId) {
    const mradDeltaY = Math.max(-18, overlay.predictedDropMrad - snap.settings.zero_elevation_mrad);
    const holdX = cx + overlay.windageHoldMrad * pxPerMrad;
    const holdY = cy + mradDeltaY * pxPerMrad;
    ctx.strokeStyle = amber;
    ctx.beginPath();
    ctx.moveTo(holdX, holdY - 6);
    ctx.lineTo(holdX + 6, holdY);
    ctx.lineTo(holdX, holdY + 6);
    ctx.lineTo(holdX - 6, holdY);
    ctx.closePath();
    ctx.stroke();

    ctx.fillStyle = amber;
    ctx.font = "11px ui-monospace, SFMono-Regular, monospace";
    ctx.fillText(
      `LOCK ${overlay.nearestTargetId} ${overlay.slantRangeU.toFixed(1)}U (ZERO ${overlay.predictedDropMrad.toFixed(1)} MR)`,
      cx + 18,
      cy - 18
    );
  }

  // Top-right wind vector dial.
  const dialX = width - 54;
  const dialY = 54;
  const dialR = 24;
  ctx.fillStyle = "rgba(10, 15, 24, 0.72)";
  ctx.beginPath();
  ctx.arc(dialX, dialY, dialR + 6, 0, Math.PI * 2);
  ctx.fill();

  ctx.strokeStyle = "rgba(120, 240, 255, 0.55)";
  ctx.beginPath();
  ctx.arc(dialX, dialY, dialR, 0, Math.PI * 2);
  ctx.stroke();

  const cosY = Math.cos(snap.player_yaw);
  const sinY = Math.sin(snap.player_yaw);
  const wx = level.weather.base_wind.x * cosY - level.weather.base_wind.z * sinY;
  const wz = level.weather.base_wind.x * sinY + level.weather.base_wind.z * cosY;
  const wMag = Math.hypot(wx, wz);
  if (wMag > 0.1) {
    const scale = Math.min(dialR - 3, Math.max(7, wMag * 2.1)) / wMag;
    ctx.strokeStyle = amber;
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(dialX, dialY);
    ctx.lineTo(dialX + wx * scale, dialY + wz * scale);
    ctx.stroke();
  }
  ctx.fillStyle = primary;
  ctx.font = "10px ui-monospace, SFMono-Regular, monospace";
  ctx.fillText(`WIND ${wMag.toFixed(1)}`, dialX - 24, dialY + dialR + 14);
  ctx.restore();
}
