use std::fs::File;
use std::io::BufWriter;
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum RenderError {
    #[error("invalid framebuffer dimensions {width}x{height}")]
    InvalidDimensions { width: usize, height: usize },
    #[error("I/O error writing '{path}': {message}")]
    Io { path: String, message: String },
    #[error("PNG encoding error: {0}")]
    Png(#[from] png::EncodingError),
}

/// CPU RGBA8 framebuffer with linear depth buffer in world units `U`.
#[derive(Debug, Clone)]
pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub color: Vec<[u8; 4]>,
    pub depth_u: Vec<f32>,
}

impl Framebuffer {
    pub fn new(width: usize, height: usize) -> Result<Self, RenderError> {
        if width == 0 || height == 0 || width > 4096 || height > 4096 {
            return Err(RenderError::InvalidDimensions { width, height });
        }
        let len = width * height;
        Ok(Self {
            width,
            height,
            color: vec![[0, 0, 0, 255]; len],
            depth_u: vec![f32::INFINITY; len],
        })
    }

    #[inline]
    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    #[inline]
    pub fn set_pixel_checked(&mut self, x: i32, y: i32, rgba: [u8; 4]) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            let i = self.idx(x as usize, y as usize);
            self.color[i] = rgba;
        }
    }

    #[inline]
    pub fn blend_pixel_checked(&mut self, x: i32, y: i32, rgba: [u8; 4], alpha: f32) {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            let i = self.idx(x as usize, y as usize);
            let dst = self.color[i];
            let a = alpha.clamp(0.0, 1.0);
            let inv = 1.0 - a;
            self.color[i] = [
                (dst[0] as f32 * inv + rgba[0] as f32 * a).clamp(0.0, 255.0) as u8,
                (dst[1] as f32 * inv + rgba[1] as f32 * a).clamp(0.0, 255.0) as u8,
                (dst[2] as f32 * inv + rgba[2] as f32 * a).clamp(0.0, 255.0) as u8,
                255,
            ];
        }
    }

    pub fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, rgba: [u8; 4], thickness: i32) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let mut cx = x0;
        let mut cy = y0;
        let r = (thickness - 1).max(0);
        for _ in 0..8192 {
            for ox in -r..=r {
                for oy in -r..=r {
                    self.set_pixel_checked(cx + ox, cy + oy, rgba);
                }
            }
            if cx == x1 && cy == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                cx += sx;
            }
            if e2 <= dx {
                err += dx;
                cy += sy;
            }
        }
    }

    pub fn draw_circle_outline(&mut self, cx: i32, cy: i32, radius: i32, rgba: [u8; 4]) {
        let steps = (radius.max(4) * 6).min(120);
        for i in 0..steps {
            let a0 = (i as f32 / steps as f32) * std::f32::consts::TAU;
            let a1 = ((i + 1) as f32 / steps as f32) * std::f32::consts::TAU;
            let px0 = cx + (a0.cos() * radius as f32).round() as i32;
            let py0 = cy + (a0.sin() * radius as f32).round() as i32;
            let px1 = cx + (a1.cos() * radius as f32).round() as i32;
            let py1 = cy + (a1.sin() * radius as f32).round() as i32;
            self.draw_line(px0, py0, px1, py1, rgba, 1);
        }
    }

    pub fn fill_rect(&mut self, x: i32, y: i32, w: i32, h: i32, rgba: [u8; 4], alpha: f32) {
        for py in y..y + h {
            for px in x..x + w {
                self.blend_pixel_checked(px, py, rgba, alpha);
            }
        }
    }

    /// Applies subtle depth-of-field circle-of-confusion blur driven by `focal_distance_u` and `aperture`.
    pub fn apply_depth_of_field(&mut self, focal_distance_u: f64, aperture: f64) {
        if aperture <= 0.02 {
            return;
        }
        let orig = self.color.clone();
        let w = self.width as i32;
        let h = self.height as i32;
        let f_dist = focal_distance_u.max(2.0) as f32;
        let ap = aperture.clamp(0.0, 1.0) as f32;

        for y in 1..h - 1 {
            for x in 1..w - 1 {
                let idx = self.idx(x as usize, y as usize);
                let d = self.depth_u[idx];
                let coc = if d.is_finite() {
                    ((d - f_dist).abs() / f_dist * ap * 2.4).clamp(0.0, 2.0)
                } else {
                    (ap * 1.4).clamp(0.0, 1.5)
                };
                if coc < 0.35 {
                    continue;
                }
                let weight = (coc * 0.45).clamp(0.0, 0.75);
                let mut sum = [0.0f32; 3];
                let offsets = [(-1, 0), (1, 0), (0, -1), (0, 1)];
                for (ox, oy) in offsets {
                    let n = orig[self.idx((x + ox) as usize, (y + oy) as usize)];
                    sum[0] += n[0] as f32 * 0.25;
                    sum[1] += n[1] as f32 * 0.25;
                    sum[2] += n[2] as f32 * 0.25;
                }
                let cur = orig[idx];
                self.color[idx] = [
                    (cur[0] as f32 * (1.0 - weight) + sum[0] * weight) as u8,
                    (cur[1] as f32 * (1.0 - weight) + sum[1] * weight) as u8,
                    (cur[2] as f32 * (1.0 - weight) + sum[2] * weight) as u8,
                    255,
                ];
            }
        }
    }

    pub fn write_png(&self, path: &Path) -> Result<(), RenderError> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| RenderError::Io {
                path: parent.display().to_string(),
                message: e.to_string(),
            })?;
        }
        let file = File::create(path).map_err(|e| RenderError::Io {
            path: path.display().to_string(),
            message: e.to_string(),
        })?;
        let w = BufWriter::new(file);
        let mut encoder = png::Encoder::new(w, self.width as u32, self.height as u32);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        let mut raw = Vec::with_capacity(self.color.len() * 4);
        for px in &self.color {
            raw.extend_from_slice(px);
        }
        writer.write_image_data(&raw)?;
        Ok(())
    }
}
