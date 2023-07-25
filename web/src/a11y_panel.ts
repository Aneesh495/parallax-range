import type { LevelManifest, ScopeSettings } from "./types.js";

function srgbToLinear(c: number): number {
  const x = Math.max(0, Math.min(1, c));
  return x <= 0.04045 ? x / 12.92 : Math.pow((x + 0.055) / 1.055, 2.4);
}

function relativeLuminance(rgb: [number, number, number]): number {
  return (
    0.2126 * srgbToLinear(rgb[0]) +
    0.7152 * srgbToLinear(rgb[1]) +
    0.0722 * srgbToLinear(rgb[2])
  );
}

/** Computes WCAG 2.1 contrast ratio `[1..21]` between reticle foreground and chapter horizon sky. */
export function computeReticleHorizonContrast(
  level: LevelManifest,
  settings: ScopeSettings
): { contrastRatio: number; wcagAaPass: boolean; summaryText: string } {
  const fg: [number, number, number] = settings.high_contrast_reticle
    ? [1.0, 1.0, 1.0]
    : [0.59, 0.97, 1.0];
  const bg = level.weather.sky_horizon_rgb;
  const l1 = relativeLuminance(fg);
  const l2 = relativeLuminance(bg);
  const hi = Math.max(l1, l2);
  const lo = Math.min(l1, l2);
  const ratio = (hi + 0.05) / (lo + 0.05);

  const flags: string[] = [];
  if (settings.reduced_shake) flags.push("ReducedShake");
  if (settings.high_contrast_reticle) flags.push("HighContrast");
  if (settings.aim_assist_snap) flags.push("AimAssist(Flagged)");
  if (settings.extended_window_assist) flags.push("ExtWindow+12T(Flagged)");

  const summaryText = `Contrast vs ${level.theme} horizon: ${ratio.toFixed(2)}:1 (${
    ratio >= 3.0 ? "UI Pass" : "Enable High-Contrast"
  }) | Active: ${flags.join(", ") || "Standard Optics"}`;

  return {
    contrastRatio: ratio,
    wcagAaPass: ratio >= 3.0,
    summaryText,
  };
}
