import type { LevelManifest } from "./types.js";

/**
 * Formats an authored level summary and target coordinate list for the Editor panel.
 */
export function formatEditorLevelSummary(level: LevelManifest): string {
  const lines = [
    `Level: ${level.id} (${level.title})`,
    `Platforms: ${level.platforms.length} | Obstacles: ${level.obstacles.length}`,
    `Screens: ${level.screens.length} | Refractors: ${level.refracting_fields.length}`,
    `Targets (${level.targets.length}):`,
  ];
  for (const t of level.targets) {
    lines.push(`  - ${t.id} [${t.class}] callout=${t.pinned_geometry.callout_label}`);
  }
  return lines.join("\n");
}
