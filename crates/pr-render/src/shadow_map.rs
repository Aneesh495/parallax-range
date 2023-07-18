use pr_gltf::{MeshPrimitiveData, build_box_mesh};
use pr_math::{Mat4, Quat, Vec3, Vec4};
use pr_world::LevelManifest;
use serde::{Deserialize, Serialize};

/// Orthographic directional sun shadow-map depth buffer.
#[derive(Debug, Clone)]
pub struct ShadowMapBuffer {
    pub width: usize,
    pub height: usize,
    pub depth: Vec<f32>,
    pub light_vp: Mat4,
    pub light_dir: Vec3,
}

/// Summary statistics recorded during directional shadow pass generation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShadowMapMetrics {
    pub resolution: usize,
    pub primitives_rasterized: usize,
    pub triangles_submitted: usize,
    pub texels_occluded: usize,
    pub coverage_ratio: f32,
}

fn ortho_rh(left: f64, right: f64, bottom: f64, top: f64, near: f64, far: f64) -> Mat4 {
    let rl = 1.0 / (right - left);
    let tb = 1.0 / (top - bottom);
    let nf = 1.0 / (near - far);
    Mat4 {
        cols: [
            [2.0 * rl, 0.0, 0.0, 0.0],
            [0.0, 2.0 * tb, 0.0, 0.0],
            [0.0, 0.0, 2.0 * nf, 0.0],
            [-(right + left) * rl, -(top + bottom) * tb, (far + near) * nf, 1.0],
        ],
    }
}

impl ShadowMapBuffer {
    pub fn new(size: usize, sun_dir: Vec3, focus_center: Vec3, half_extent_u: f64) -> Self {
        let dim = size.clamp(32, 1024);
        let dir = sun_dir.normalized();
        let eye = focus_center + dir * (half_extent_u * 1.8);
        let view = Mat4::look_at_rh(eye, focus_center, Vec3::UNIT_Y);
        let proj = ortho_rh(
            -half_extent_u,
            half_extent_u,
            -half_extent_u,
            half_extent_u,
            0.5,
            half_extent_u * 4.5,
        );
        Self {
            width: dim,
            height: dim,
            depth: vec![1.0_f32; dim * dim],
            light_vp: proj.mul_mat4(view),
            light_dir: dir,
        }
    }

    fn raster_shadow_mesh(
        &mut self,
        mesh: &MeshPrimitiveData,
        model: Mat4,
        tris_out: &mut usize,
    ) {
        let mvp = self.light_vp.mul_mat4(model);
        let wf = self.width as f32;
        let hf = self.height as f32;

        for tri in mesh.indices.chunks_exact(3) {
            *tris_out += 1;
            let p0 = mesh.positions[tri[0] as usize];
            let p1 = mesh.positions[tri[1] as usize];
            let p2 = mesh.positions[tri[2] as usize];

            let c0 = mvp.mul_vec4(Vec4::new(p0[0] as f64, p0[1] as f64, p0[2] as f64, 1.0));
            let c1 = mvp.mul_vec4(Vec4::new(p1[0] as f64, p1[1] as f64, p1[2] as f64, 1.0));
            let c2 = mvp.mul_vec4(Vec4::new(p2[0] as f64, p2[1] as f64, p2[2] as f64, 1.0));
            if c0.w.abs() < 1e-6 || c1.w.abs() < 1e-6 || c2.w.abs() < 1e-6 {
                continue;
            }

            let ndc0 = [c0.x / c0.w, c0.y / c0.w, c0.z / c0.w];
            let ndc1 = [c1.x / c1.w, c1.y / c1.w, c1.z / c1.w];
            let ndc2 = [c2.x / c2.w, c2.y / c2.w, c2.z / c2.w];

            let s0 = [((ndc0[0] * 0.5 + 0.5) as f32) * wf, ((0.5 - ndc0[1] * 0.5) as f32) * hf];
            let s1 = [((ndc1[0] * 0.5 + 0.5) as f32) * wf, ((0.5 - ndc1[1] * 0.5) as f32) * hf];
            let s2 = [((ndc2[0] * 0.5 + 0.5) as f32) * wf, ((0.5 - ndc2[1] * 0.5) as f32) * hf];

            let area = (s1[0] - s0[0]) * (s2[1] - s0[1]) - (s1[1] - s0[1]) * (s2[0] - s0[0]);
            if area.abs() < 0.05 {
                continue;
            }

            let min_x = s0[0].min(s1[0]).min(s2[0]).floor().max(0.0) as i32;
            let max_x = s0[0].max(s1[0]).max(s2[0]).ceil().min(wf - 1.0) as i32;
            let min_y = s0[1].min(s1[1]).min(s2[1]).floor().max(0.0) as i32;
            let max_y = s0[1].max(s1[1]).max(s2[1]).ceil().min(hf - 1.0) as i32;

            let z0 = (ndc0[2] * 0.5 + 0.5) as f32;
            let z1 = (ndc1[2] * 0.5 + 0.5) as f32;
            let z2 = (ndc2[2] * 0.5 + 0.5) as f32;

            for py in min_y..=max_y {
                for px in min_x..=max_x {
                    let fx = px as f32 + 0.5;
                    let fy = py as f32 + 0.5;
                    let w0 = ((s1[0] - fx) * (s2[1] - fy) - (s1[1] - fy) * (s2[0] - fx)) / area;
                    let w1 = ((s2[0] - fx) * (s0[1] - fy) - (s2[1] - fy) * (s0[0] - fx)) / area;
                    let w2 = 1.0 - w0 - w1;
                    if w0 >= -0.001 && w1 >= -0.001 && w2 >= -0.001 {
                        let d = w0 * z0 + w1 * z1 + w2 * z2;
                        if (0.0..=1.0).contains(&d) {
                            let idx = py as usize * self.width + px as usize;
                            if d < self.depth[idx] {
                                self.depth[idx] = d;
                            }
                        }
                    }
                }
            }
        }
    }

    /// Evaluates 3x3 Percentage Closer Filtering (PCF) lit factor in `[0.0..=1.0]`.
    pub fn sample_pcf_lit(&self, world_pos: Vec3, surface_normal: Vec3) -> f32 {
        let clip = self.light_vp.mul_vec4(Vec4::from_vec3(world_pos, 1.0));
        if clip.w.abs() < 1e-6 {
            return 1.0;
        }
        let u = (clip.x / clip.w) * 0.5 + 0.5;
        let v = 0.5 - (clip.y / clip.w) * 0.5;
        let z = ((clip.z / clip.w) * 0.5 + 0.5) as f32;
        if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) || z > 1.0 {
            return 1.0;
        }

        let cos_theta = surface_normal.normalized().dot(self.light_dir).abs().clamp(0.05, 1.0) as f32;
        let bias = (0.0035 * (1.0 - cos_theta).max(0.12)).clamp(0.0008, 0.012);
        let cx = (u * self.width as f64).floor() as i32;
        let cy = (v * self.height as f64).floor() as i32;

        let mut lit_sum = 0.0_f32;
        let mut count = 0;
        for oy in -1..=1 {
            for ox in -1..=1 {
                let sx = cx + ox;
                let sy = cy + oy;
                if sx >= 0 && sy >= 0 && (sx as usize) < self.width && (sy as usize) < self.height {
                    let stored = self.depth[sy as usize * self.width + sx as usize];
                    lit_sum += if z - bias <= stored { 1.0 } else { 0.0 };
                    count += 1;
                }
            }
        }
        if count > 0 {
            lit_sum / count as f32
        } else {
            1.0
        }
    }
}

/// Renders directional sun shadow depth map for `level`'s platforms, obstacles, and skyline spires.
pub fn build_level_shadow_map(
    level: &LevelManifest,
    size: usize,
    sun_dir: Vec3,
) -> (ShadowMapBuffer, ShadowMapMetrics) {
    let focus = Vec3::new(0.0, 4.0, -25.0);
    let mut map = ShadowMapBuffer::new(size, sun_dir, focus, 70.0);
    let unit_box = build_box_mesh(Vec3::new(0.5, 0.5, 0.5));
    let mut primitives = 0usize;
    let mut tris = 0usize;

    for p in &level.platforms {
        let model = Mat4::from_trs(p.bounds.center(), Quat::IDENTITY, p.bounds.max - p.bounds.min);
        map.raster_shadow_mesh(&unit_box, model, &mut tris);
        primitives += 1;
    }
    for o in &level.obstacles {
        let model = Mat4::from_trs(o.bounds.center(), Quat::IDENTITY, o.bounds.max - o.bounds.min);
        map.raster_shadow_mesh(&unit_box, model, &mut tris);
        primitives += 1;
    }
    for prop in &level.skyline_props {
        let model = Mat4::from_trs(prop.position, prop.rotation, prop.scale);
        map.raster_shadow_mesh(&unit_box, model, &mut tris);
        primitives += 1;
    }

    let occluded = map.depth.iter().filter(|&&d| d < 0.9999).count();
    let total = map.depth.len().max(1);
    let metrics = ShadowMapMetrics {
        resolution: map.width,
        primitives_rasterized: primitives,
        triangles_submitted: tris,
        texels_occluded: occluded,
        coverage_ratio: occluded as f32 / total as f32,
    };
    (map, metrics)
}

#[cfg(test)]
mod tests {
    use super::*;
    use pr_math::Aabb;
    use pr_world::*;

    #[test]
    fn orthographic_shadow_map_casts_pcf_umbra_under_gantry_beam() {
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "shadow_test".into(),
            title: "Shadow".into(),
            subtitle: "Shadow".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 25.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 120,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 120,
                spatial_turbulence: 0.0,
                mist_density: 0.004,
                fog_color_rgb: [0.5, 0.5, 0.5],
                sky_top_rgb: [0.1, 0.2, 0.3],
                sky_horizon_rgb: [0.6, 0.7, 0.8],
            },
            spawn: SpawnPose {
                position: Vec3::ZERO,
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -4.0),
                half_extents: Vec3::splat(1.5),
                label: "Exit".into(),
            },
            world_bounds: Aabb::new(Vec3::splat(-60.0), Vec3::splat(60.0)),
            platforms: vec![PlatformBlock {
                id: "floor".into(),
                bounds: Aabb::new(Vec3::new(-18.0, -1.0, -35.0), Vec3::new(18.0, 0.0, 5.0)),
                color_rgb: [0.3, 0.3, 0.35],
                restricted_contact: false,
            }],
            obstacles: vec![ObstacleBlock {
                id: "roof_beam".into(),
                kind: ObstacleKind::GantryBeam,
                bounds: Aabb::new(Vec3::new(-6.0, 6.0, -24.0), Vec3::new(6.0, 9.0, -16.0)),
                color_rgb: [0.4, 0.4, 0.45],
                decorative_skyline: false,
            }],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag { nodes: vec![] },
            camera_timeline: pr_math::CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![],
            author_notes: String::new(),
        };

        let sun = Vec3::new(0.25, 1.0, 0.15).normalized();
        let (map, metrics) = build_level_shadow_map(&level, 128, sun);
        assert!(metrics.texels_occluded > 50);

        let lit_open = map.sample_pcf_lit(Vec3::new(14.0, 0.05, -2.0), Vec3::UNIT_Y);
        let in_shadow = map.sample_pcf_lit(Vec3::new(-1.5, 0.05, -21.0), Vec3::UNIT_Y);
        assert!(lit_open > 0.7);
        assert!(in_shadow < 0.45);
    }
}
