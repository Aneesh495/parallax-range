import type { ScopeSettings } from "./types.js";

export interface ScopeHardwarePresetOption {
  id: string;
  label: string;
  description: string;
  patch: Partial<ScopeSettings>;
}

export const SCOPE_HARDWARE_PRESETS: ScopeHardwarePresetOption[] = [
  {
    id: "clean_optics",
    label: "Clean Standard Optics",
    description: "Unassisted baseline tournament optics profile with subtle depth-of-field cue.",
    patch: {
      aim_sensitivity: 1.0,
      dof_aperture: 0.25,
      reduced_shake: false,
      spectacle_effects: true,
      aim_assist_snap: false,
      extended_window_assist: false,
      high_contrast_reticle: false,
    },
  },
  {
    id: "accessible_clear",
    label: "Reduced Shake & High-Contrast",
    description: "Zero camera tremor with crisp white reticle framing (non-gameplay assist).",
    patch: {
      reduced_shake: true,
      high_contrast_reticle: true,
      dof_aperture: 0.1,
    },
  },
  {
    id: "long_range_precision",
    label: "Telephoto 6x Precision Setup",
    description: "Lowered sensitivity and narrowed aperture tuned for Chapter 4-6 multi-hop reflectors.",
    patch: {
      zoom: "X6",
      aim_sensitivity: 0.65,
      dof_focal_distance_u: 46,
      dof_aperture: 0.15,
    },
  },
];

export function applyScopeHardwarePreset(
  current: ScopeSettings,
  presetId: string
): ScopeSettings {
  const found = SCOPE_HARDWARE_PRESETS.find((p) => p.id === presetId);
  if (!found) return current;
  return { ...current, ...found.patch };
}
