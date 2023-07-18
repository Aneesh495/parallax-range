use crate::framebuffer::Framebuffer;
use serde::{Deserialize, Serialize};

/// Configuration for post-rasterization DOF bokeh & separable bloom compositing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BloomDofConfig {
    pub bloom_threshold: f32,
    pub bloom_intensity: f32,
    pub focal_distance_u: f32,
    pub dof_aperture: f32,
    pub max_blur_radius_px: i32,
}

impl Default for BloomDofConfig {
    fn default() -> Self {
        Self {
            bloom_threshold: 0.76,
            bloom_intensity: 0.34,
            focal_distance_u: 32.0,
            dof_aperture: 0.25,
            max_blur_radius_px: 3,
        }
    }
}

/// Quantitative summary emitted by the bloom + DOF post-processing pipeline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PostPassReport {
    pub pixels_processed: usize,
    pub bright_pixels_extracted: usize,
    pub dof_blurred_pixels: usize,
    pub mean_coc_factor: f32,
}

const KERNEL_5: [f32; 5] = [0.06136, 0.24477, 0.38774, 0.24477, 0.06136];

/// Extracts pixels brighter than `threshold` in normalized luminance `[0..=1]`.
pub fn extract_bright_highlights(fb: &Framebuffer, threshold: f32) -> (Vec<[f32; 3]>, usize) {
    let mut out = vec![[0.0_f32; 3]; fb.color.len()];
    let mut count = 0usize;
    let inv255 = 1.0_f32 / 255.0;

    for (i, px) in fb.color.iter().enumerate() {
        let r = px[0] as f32 * inv255;
        let g = px[1] as f32 * inv255;
        let b = px[2] as f32 * inv255;
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        if lum > threshold {
            let excess = (lum - threshold) / (1.0 - threshold).max(0.05);
            out[i] = [r * excess, g * excess, b * excess];
            count += 1;
        }
    }
    (out, count)
}

/// Applies separable 5-tap Gaussian blur across `buf` of dimensions `width x height`.
pub fn separable_gaussian_blur(buf: &[[f32; 3]], width: usize, height: usize) -> Vec<[f32; 3]> {
    if width == 0 || height == 0 || buf.len() != width * height {
        return buf.to_vec();
    }
    let mut temp = vec![[0.0_f32; 3]; buf.len()];
    let mut out = vec![[0.0_f32; 3]; buf.len()];

    // Horizontal pass.
    for y in 0..height {
        let row = y * width;
        for x in 0..width {
            let mut acc = [0.0_f32; 3];
            for (k, &w) in KERNEL_5.iter().enumerate() {
                let sx = (x as isize + (k as isize - 2)).clamp(0, width as isize - 1) as usize;
                let s = buf[row + sx];
                acc[0] += s[0] * w;
                acc[1] += s[1] * w;
                acc[2] += s[2] * w;
            }
            temp[row + x] = acc;
        }
    }

    // Vertical pass.
    for y in 0..height {
        for x in 0..width {
            let mut acc = [0.0_f32; 3];
            for (k, &w) in KERNEL_5.iter().enumerate() {
                let sy = (y as isize + (k as isize - 2)).clamp(0, height as isize - 1) as usize;
                let s = temp[sy * width + x];
                acc[0] += s[0] * w;
                acc[1] += s[1] * w;
                acc[2] += s[2] * w;
            }
            out[y * width + x] = acc;
        }
    }
    out
}

/// Computes normalized Circle-of-Confusion radius factor `[0.0..=1.0]` at linear `depth_u`.
#[inline]
pub fn compute_coc_factor(depth_u: f32, focal_u: f32, aperture: f32) -> f32 {
    if !depth_u.is_finite() || aperture <= 1e-4 {
        return 0.0;
    }
    let dist_ratio = (depth_u - focal_u).abs() / focal_u.max(2.0);
    (dist_ratio * aperture * 0.85).clamp(0.0, 1.0)
}

/// Applies depth-of-field bokeh softening and separable bloom highlights to `fb`.
pub fn apply_bloom_and_dof_pass(fb: &mut Framebuffer, cfg: &BloomDofConfig) -> PostPassReport {
    let w = fb.width;
    let h = fb.height;
    let n = fb.color.len();
    if n == 0 {
        return PostPassReport {
            pixels_processed: 0,
            bright_pixels_extracted: 0,
            dof_blurred_pixels: 0,
            mean_coc_factor: 0.0,
        };
    }

    let (bright, bright_count) = extract_bright_highlights(fb, cfg.bloom_threshold);
    let bloom = separable_gaussian_blur(&bright, w, h);

    // Precompute separable blur of base color for smooth CoC interpolation.
    let orig_f32: Vec<[f32; 3]> = fb
        .color
        .iter()
        .map(|px| [px[0] as f32 / 255.0, px[1] as f32 / 255.0, px[2] as f32 / 255.0])
        .collect();
    let blurred = separable_gaussian_blur(&orig_f32, w, h);

    let mut dof_pixels = 0usize;
    let mut coc_sum = 0.0_f64;

    for i in 0..n {
        let coc = compute_coc_factor(fb.depth_u[i], cfg.focal_distance_u, cfg.dof_aperture);
        coc_sum += coc as f64;
        if coc > 0.04 {
            dof_pixels += 1;
        }
        let s = orig_f32[i];
        let b = blurred[i];
        let bl = bloom[i];

        let r = s[0] * (1.0 - coc) + b[0] * coc + bl[0] * cfg.bloom_intensity;
        let g = s[1] * (1.0 - coc) + b[1] * coc + bl[1] * cfg.bloom_intensity;
        let bb = s[2] * (1.0 - coc) + b[2] * coc + bl[2] * cfg.bloom_intensity;

        fb.color[i] = [
            (r.clamp(0.0, 1.0) * 255.0).round() as u8,
            (g.clamp(0.0, 1.0) * 255.0).round() as u8,
            (bb.clamp(0.0, 1.0) * 255.0).round() as u8,
            255,
        ];
    }

    PostPassReport {
        pixels_processed: n,
        bright_pixels_extracted: bright_count,
        dof_blurred_pixels: dof_pixels,
        mean_coc_factor: (coc_sum / n as f64) as f32,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloom_diffuses_highlights_and_dof_blurs_off_focal_plane() {
        let mut fb = Framebuffer::new(32, 32).expect("fb");
        for y in 0..32 {
            for x in 0..32 {
                let i = fb.idx(x, y);
                fb.depth_u[i] = if x < 16 { 30.0 } else { 95.0 };
                fb.color[i] = if x == 8 && y == 16 {
                    [255, 255, 255, 255]
                } else {
                    [30, 40, 55, 255]
                };
            }
        }
        let report = apply_bloom_and_dof_pass(&mut fb, &BloomDofConfig::default());
        assert_eq!(report.bright_pixels_extracted, 1);
        assert!(report.dof_blurred_pixels > 0);
        // Neighboring pixel next to bright spike gains bloom energy.
        let neighbor = fb.color[fb.idx(9, 16)];
        assert!(neighbor[0] > 32);
    }
}
