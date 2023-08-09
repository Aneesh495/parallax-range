import type { LevelManifest, Vec3 } from "./types.js";

export interface SteppedSkylineBlock {
  center: Vec3;
  halfExtents: Vec3;
  color: [number, number, number, number];
}

/**
 * Generates multi-tier stepped tower silhouettes, rooftop beacons, and bridge pylons
 * for each `LevelManifest.skyline_props` spire without allocating new GPU VBOs.
 */
export function expandDistrictSkylineGeometry(level: LevelManifest): SteppedSkylineBlock[] {
  const blocks: SteppedSkylineBlock[] = [];
  const horizon = level.weather.sky_horizon_rgb;

  for (const prop of level.skyline_props) {
    const sx = prop.scale.x * 0.5;
    const sy = prop.scale.y * 0.5;
    const sz = prop.scale.z * 0.5;

    // 1. Primary shaft (82% height).
    blocks.push({
      center: {
        x: prop.position.x,
        y: prop.position.y - sy * 0.09,
        z: prop.position.z,
      },
      halfExtents: { x: sx, y: sy * 0.82, z: sz },
      color: [prop.color_rgb[0], prop.color_rgb[1], prop.color_rgb[2], 1.0],
    });

    // 2. Stepped upper crown if tall spire.
    if (prop.scale.y > 42) {
      blocks.push({
        center: {
          x: prop.position.x,
          y: prop.position.y + sy * 0.78,
          z: prop.position.z,
        },
        halfExtents: { x: sx * 0.64, y: sy * 0.18, z: sz * 0.64 },
        color: [
          Math.min(1, prop.color_rgb[0] * 0.85 + horizon[0] * 0.25),
          Math.min(1, prop.color_rgb[1] * 0.85 + horizon[1] * 0.25),
          Math.min(1, prop.color_rgb[2] * 0.85 + horizon[2] * 0.25),
          1.0,
        ],
      });

      // 3. Rooftop aviation/telemetry beacon antenna spire.
      blocks.push({
        center: {
          x: prop.position.x,
          y: prop.position.y + sy * 1.05,
          z: prop.position.z,
        },
        halfExtents: { x: Math.max(0.45, sx * 0.14), y: Math.max(3.5, sy * 0.12), z: Math.max(0.45, sz * 0.14) },
        color: [horizon[0], horizon[1], horizon[2], 0.95],
      });
    }
  }

  return blocks;
}
