import type { LevelManifest, Vec3 } from "./types.js";

export interface SkyboxLayerConfig {
  showSunCorona: boolean;
  showHorizonSilhouettes: boolean;
  showWindStreaks: boolean;
  horizonBandPx: number;
}

const DEFAULT_SKY_CFG: SkyboxLayerConfig = {
  showSunCorona: true,
  showHorizonSilhouettes: true,
  showWindStreaks: true,
  horizonBandPx: 84,
};

function rgbCss(rgb: [number, number, number], alpha = 1.0): string {
  const r = Math.round(Math.min(1, Math.max(0, rgb[0])) * 255);
  const g = Math.round(Math.min(1, Math.max(0, rgb[1])) * 255);
  const b = Math.round(Math.min(1, Math.max(0, rgb[2])) * 255);
  return `rgba(${r}, ${g}, ${b}, ${alpha.toFixed(3)})`;
}

/**
 * Renders atmospheric sky horizon banding, sun corona glow, distant city spire silhouettes,
 * and crosswind mist streaks onto the HUD canvas overlay edge band without occluding center view.
 */
export function drawAtmosphericScopeHorizon(
  ctx: CanvasRenderingContext2D,
  width: number,
  height: number,
  level: LevelManifest,
  yawRad: number,
  pitchRad: number,
  tick: number,
  cfg: SkyboxLayerConfig = DEFAULT_SKY_CFG
): void {
  const horizonY = Math.round(height * 0.5 + Math.sin(pitchRad) * height * 0.58);

  if (cfg.showSunCorona) {
    const sunAz = -0.45 - yawRad;
    const wrapped = Math.atan2(Math.sin(sunAz), Math.cos(sunAz));
    if (Math.abs(wrapped) < 1.2) {
      const sunX = width * (0.5 + wrapped * 0.42);
      const sunY = horizonY - Math.round(height * 0.14);
      const grad = ctx.createRadialGradient(sunX, sunY, 4, sunX, sunY, 82);
      grad.addColorStop(0, "rgba(255, 240, 198, 0.28)");
      grad.addColorStop(0.45, rgbCss(level.weather.sky_horizon_rgb, 0.12));
      grad.addColorStop(1, "rgba(0, 0, 0, 0)");
      ctx.fillStyle = grad;
      ctx.fillRect(Math.max(0, sunX - 84), Math.max(0, sunY - 84), 168, 168);
    }
  }

  if (cfg.showHorizonSilhouettes) {
    ctx.save();
    ctx.strokeStyle = rgbCss(level.weather.fog_color_rgb, 0.28);
    ctx.lineWidth = 1;
    const bandY = Math.min(height - 32, Math.max(24, horizonY));
    ctx.beginPath();
    ctx.moveTo(14, bandY);
    ctx.lineTo(width - 14, bandY);
    ctx.stroke();

    // Draw subtle pitch ladder markers aligned to world horizon.
    const ladderColor = "rgba(155, 225, 255, 0.35)";
    ctx.strokeStyle = ladderColor;
    for (const step of [-10, -5, 5, 10]) {
      const dy = bandY - step * 4.5;
      if (dy > 20 && dy < height - 20) {
        const span = step % 10 === 0 ? 22 : 12;
        ctx.beginPath();
        ctx.moveTo(width * 0.5 - 64, dy);
        ctx.lineTo(width * 0.5 - 64 + span, dy);
        ctx.moveTo(width * 0.5 + 64 - span, dy);
        ctx.lineTo(width * 0.5 + 64, dy);
        ctx.stroke();
      }
    }
    ctx.restore();
  }

  if (cfg.showWindStreaks) {
    drawWindVectorStreaks(ctx, width, height, level.weather.base_wind, yawRad, tick);
  }
}

/** Draws subtle wind-sheared rain/mist streaks near screen periphery proportional to crosswind speed. */
export function drawWindVectorStreaks(
  ctx: CanvasRenderingContext2D,
  width: number,
  height: number,
  wind: Vec3,
  yawRad: number,
  tick: number
): void {
  const cosY = Math.cos(yawRad);
  const sinY = Math.sin(yawRad);
  const localWx = wind.x * cosY - wind.z * sinY;
  const speed = Math.hypot(wind.x, wind.z);
  if (speed < 1.2) return;

  const count = Math.min(28, Math.max(6, Math.round(speed * 2.4)));
  const dx = Math.max(-18, Math.min(18, localWx * 1.4));

  ctx.save();
  ctx.strokeStyle = "rgba(185, 225, 250, 0.22)";
  ctx.lineWidth = 1;
  for (let i = 0; i < count; i++) {
    const h1 = ((i * 73856093) ^ (tick * 19349663)) >>> 0;
    const h2 = ((i * 83492791) ^ (tick * 2971215073)) >>> 0;
    const px = h1 % Math.max(1, width);
    const py = h2 % Math.max(1, height);
    // Keep central scope circle clear.
    const distC = Math.hypot(px - width * 0.5, py - height * 0.5);
    if (distC < height * 0.24) continue;
    ctx.beginPath();
    ctx.moveTo(px, py);
    ctx.lineTo(px + dx, py + 15);
    ctx.stroke();
  }
  ctx.restore();
}
