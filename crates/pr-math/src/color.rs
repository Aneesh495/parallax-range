use serde::{Deserialize, Serialize};

/// Perceptual OKLab coordinates `(L, a, b)` for uniform color blending & contrast checking.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OkLab {
    pub l: f32,
    pub a: f32,
    pub b: f32,
}

#[inline]
pub fn srgb_to_linear(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.04045 {
        x / 12.92
    } else {
        ((x + 0.055) / 1.055).powf(2.4)
    }
}

#[inline]
pub fn linear_to_srgb(c: f32) -> f32 {
    let x = c.clamp(0.0, 1.0);
    if x <= 0.0031308 {
        x * 12.92
    } else {
        1.055 * x.powf(1.0 / 2.4) - 0.055
    }
}

pub fn srgb_rgb_to_linear(rgb: [f32; 3]) -> [f32; 3] {
    [
        srgb_to_linear(rgb[0]),
        srgb_to_linear(rgb[1]),
        srgb_to_linear(rgb[2]),
    ]
}

pub fn linear_rgb_to_srgb(rgb: [f32; 3]) -> [f32; 3] {
    [
        linear_to_srgb(rgb[0]),
        linear_to_srgb(rgb[1]),
        linear_to_srgb(rgb[2]),
    ]
}

/// Converts linear RGB into Bjorn Ottosson's OKLab perceptual space.
pub fn linear_rgb_to_oklab(rgb: [f32; 3]) -> OkLab {
    let r = rgb[0].max(0.0);
    let g = rgb[1].max(0.0);
    let b = rgb[2].max(0.0);

    let l = 0.41222147 * r + 0.53633255 * g + 0.05144599 * b;
    let m = 0.2119035 * r + 0.6806995 * g + 0.10739696 * b;
    let s = 0.08830246 * r + 0.28171884 * g + 0.6299787 * b;

    let l_ = l.cbrt();
    let m_ = m.cbrt();
    let s_ = s.cbrt();

    OkLab {
        l: 0.21045426 * l_ + 0.7936178 * m_ - 0.00407205 * s_,
        a: 1.9779985 * l_ - 2.4285922 * m_ + 0.4505937 * s_,
        b: 0.02590404 * l_ + 0.78277177 * m_ - 0.80867577 * s_,
    }
}

/// Converts OKLab back into clamped linear RGB.
pub fn oklab_to_linear_rgb(c: OkLab) -> [f32; 3] {
    let l_ = c.l + 0.39633778 * c.a + 0.21580376 * c.b;
    let m_ = c.l - 0.10556135 * c.a - 0.06385417 * c.b;
    let s_ = c.l - 0.08948418 * c.a - 1.2914855 * c.b;

    let l = l_ * l_ * l_;
    let m = m_ * m_ * m_;
    let s = s_ * s_ * s_;

    [
        (4.0767417 * l - 3.3077116 * m + 0.23096993 * s).clamp(0.0, 1.0),
        (-1.268438 * l + 2.6097574 * m - 0.3413194 * s).clamp(0.0, 1.0),
        (-0.00419609 * l - 0.7034186 * m + 1.7076147 * s).clamp(0.0, 1.0),
    ]
}

/// Perceptually smooth interpolation in OKLab between two sRGB colors.
pub fn lerp_srgb_oklab(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let k = t.clamp(0.0, 1.0);
    let la = linear_rgb_to_oklab(srgb_rgb_to_linear(a));
    let lb = linear_rgb_to_oklab(srgb_rgb_to_linear(b));
    let mid = OkLab {
        l: la.l + (lb.l - la.l) * k,
        a: la.a + (lb.a - la.a) * k,
        b: la.b + (lb.b - la.b) * k,
    };
    linear_rgb_to_srgb(oklab_to_linear_rgb(mid))
}

/// Computes WCAG 2.1 relative luminance for an sRGB `[0..=1]` triple.
pub fn relative_luminance_srgb(rgb: [f32; 3]) -> f64 {
    let lin = srgb_rgb_to_linear(rgb);
    0.2126 * lin[0] as f64 + 0.7152 * lin[1] as f64 + 0.0722 * lin[2] as f64
}

/// Computes WCAG 2.1 contrast ratio in `[1.0..=21.0]` between two sRGB colors.
pub fn wcag_contrast_ratio(fg_srgb: [f32; 3], bg_srgb: [f32; 3]) -> f64 {
    let l1 = relative_luminance_srgb(fg_srgb);
    let l2 = relative_luminance_srgb(bg_srgb);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Selects whichever high-contrast candidate yields greater WCAG contrast over `bg_srgb`.
pub fn pick_accessible_reticle_color(bg_srgb: [f32; 3]) -> ([f32; 3], f64) {
    let candidates = [
        [1.0, 1.0, 0.35],
        [1.0, 1.0, 1.0],
        [0.05, 0.07, 0.10],
        [0.25, 0.96, 1.0],
    ];
    let mut best = candidates[0];
    let mut best_cr = 0.0;
    for c in candidates {
        let cr = wcag_contrast_ratio(c, bg_srgb);
        if cr > best_cr {
            best_cr = cr;
            best = c;
        }
    }
    (best, best_cr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn oklab_roundtrip_and_wcag_contrast_are_accurate() {
        let sample = [0.22_f32, 0.68, 0.85];
        let lin = srgb_rgb_to_linear(sample);
        let lab = linear_rgb_to_oklab(lin);
        let back = linear_rgb_to_srgb(oklab_to_linear_rgb(lab));
        for k in 0..3 {
            assert!((sample[k] - back[k]).abs() < 1e-4);
        }

        let cr_bw = wcag_contrast_ratio([1.0, 1.0, 1.0], [0.0, 0.0, 0.0]);
        assert!((cr_bw - 21.0).abs() < 1e-6);

        let (_best, best_cr) = pick_accessible_reticle_color([0.75, 0.72, 0.68]);
        assert!(best_cr >= 4.5);
    }
}
