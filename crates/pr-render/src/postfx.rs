use crate::framebuffer::Framebuffer;

/// Applies scope vignette edge darkening and optional subtle bloom accent for bright pixels.
pub fn apply_scope_vignette_and_bloom(
    fb: &mut Framebuffer,
    vignette_strength: f32,
    bloom_strength: f32,
) {
    let w = fb.width as f32;
    let h = fb.height as f32;
    let cx = w * 0.5;
    let cy = h * 0.5;
    let max_r = cx.hypot(cy).max(1.0);

    if bloom_strength > 0.01 {
        let orig = fb.color.clone();
        for y in 1..fb.height - 1 {
            for x in 1..fb.width - 1 {
                let idx = fb.idx(x, y);
                let mut hi = [0.0_f32; 3];
                for (ox, oy) in [(-1isize, 0), (1, 0), (0, -1), (0, 1)] {
                    let nb = orig[fb.idx((x as isize + ox) as usize, (y as isize + oy) as usize)];
                    let lum = (nb[0] as f32 + nb[1] as f32 + nb[2] as f32) / (3.0 * 255.0);
                    if lum > 0.78 {
                        hi[0] += nb[0] as f32 * 0.25;
                        hi[1] += nb[1] as f32 * 0.25;
                        hi[2] += nb[2] as f32 * 0.25;
                    }
                }
                let cur = orig[idx];
                let b = bloom_strength.clamp(0.0, 0.45);
                fb.color[idx] = [
                    (cur[0] as f32 + hi[0] * b).clamp(0.0, 255.0) as u8,
                    (cur[1] as f32 + hi[1] * b).clamp(0.0, 255.0) as u8,
                    (cur[2] as f32 + hi[2] * b).clamp(0.0, 255.0) as u8,
                    255,
                ];
            }
        }
    }

    if vignette_strength > 0.01 {
        let vs = vignette_strength.clamp(0.0, 0.85);
        for y in 0..fb.height {
            for x in 0..fb.width {
                let r = ((x as f32 - cx).hypot(y as f32 - cy) / max_r).clamp(0.0, 1.0);
                let atten = (1.0 - r * r * vs).clamp(0.18, 1.0);
                let idx = fb.idx(x, y);
                let px = fb.color[idx];
                fb.color[idx] = [
                    (px[0] as f32 * atten) as u8,
                    (px[1] as f32 * atten) as u8,
                    (px[2] as f32 * atten) as u8,
                    255,
                ];
            }
        }
    }
}

/// Fast ACES-like filmic tone-mapping curve for HDR channel triplets.
#[inline]
pub fn aces_tonemap_rgb(rgb: [f32; 3]) -> [u8; 3] {
    let curve = |x: f32| -> u8 {
        let v = x.max(0.0);
        let mapped = (v * (2.51 * v + 0.03)) / (v * (2.43 * v + 0.59) + 0.14);
        (mapped.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    [curve(rgb[0]), curve(rgb[1]), curve(rgb[2])]
}
