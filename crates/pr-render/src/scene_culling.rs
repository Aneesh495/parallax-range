use pr_math::{Aabb, Sphere, Vec3, ViewFrustum};
use pr_world::LevelManifest;

/// Result of view-frustum culling across static props, platforms, and obstacles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrustumCullReport {
    pub visible_skyline_indices: Vec<usize>,
    pub visible_platform_indices: Vec<usize>,
    pub visible_obstacle_indices: Vec<usize>,
    pub culled_skyline_count: usize,
}

/// Evaluates `ViewFrustum` visibility over `level` geometry to skip offscreen dense skyline towers.
pub fn cull_level_against_frustum(level: &LevelManifest, frustum: &ViewFrustum) -> FrustumCullReport {
    let mut visible_skyline_indices = Vec::new();
    let mut culled_skyline_count = 0usize;
    for (i, prop) in level.skyline_props.iter().enumerate() {
        let r = (prop.scale.x.max(prop.scale.y).max(prop.scale.z)) * 0.87;
        if frustum.intersects_sphere(Sphere::new(prop.position, r)) {
            visible_skyline_indices.push(i);
        } else {
            culled_skyline_count += 1;
        }
    }

    let visible_platform_indices = level
        .platforms
        .iter()
        .enumerate()
        .filter_map(|(i, p)| if frustum.intersects_aabb(p.bounds) { Some(i) } else { None })
        .collect();

    let visible_obstacle_indices = level
        .obstacles
        .iter()
        .enumerate()
        .filter_map(|(i, o)| if frustum.intersects_aabb(o.bounds) { Some(i) } else { None })
        .collect();

    FrustumCullReport {
        visible_skyline_indices,
        visible_platform_indices,
        visible_obstacle_indices,
        culled_skyline_count,
    }
}

/// Sorts translucent screen/field volumes strictly back-to-front relative to `cam_pos`.
pub fn sort_translucent_back_to_front(bounds: &[Aabb], cam_pos: Vec3) -> Vec<usize> {
    let mut order: Vec<(usize, f64)> = bounds
        .iter()
        .enumerate()
        .map(|(i, b)| (i, b.center().distance_sq(cam_pos)))
        .collect();
    order.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    order.into_iter().map(|x| x.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bitmap_font::draw_bitmap_text;
    use crate::framebuffer::Framebuffer;
    use crate::lighting::shade_surface_lit;
    use crate::postfx::{aces_tonemap_rgb, apply_scope_vignette_and_bloom};
    use crate::raster::RenderCamera;
    use crate::timeline_strip::compose_storyboard_grid;
    use pr_math::Quat;
    use pr_world::*;

    #[test]
    fn render_extras_font_lighting_postfx_culling_and_strip_work() {
        let mut fb = Framebuffer::new(160, 90).unwrap();
        draw_bitmap_text(&mut fb, 8, 8, "ZENITH 6X", [255, 255, 255, 255], 1);
        apply_scope_vignette_and_bloom(&mut fb, 0.3, 0.2);
        let mapped = aces_tonemap_rgb([1.2, 0.8, 0.4]);
        assert!(mapped[0] >= mapped[1]);

        let lit = shade_surface_lit(
            Vec3::ZERO,
            Vec3::UNIT_Y,
            Vec3::new(0.0, 2.0, 5.0),
            [0.5, 0.6, 0.7],
            0.3,
            0.4,
            Vec3::new(0.4, 0.8, 0.4),
            1.0,
        );
        assert!(lit[0] > 0.1);

        let strip = compose_storyboard_grid(&[("A", fb.clone()), ("B", fb)], 2).unwrap();
        assert_eq!(strip.width, 320);

        let cam = RenderCamera::from_yaw_pitch(Vec3::ZERO, 0.0, 0.0, 60.0, 25.0, 0.2);
        let fr = ViewFrustum::from_view_proj(cam.view_proj(16.0 / 9.0));
        let level = LevelManifest {
            schema_version: LEVEL_SCHEMA_VERSION,
            id: "cull_test".into(),
            title: "Cull".into(),
            subtitle: "".into(),
            is_campaign: false,
            theme: SkylineTheme::DawnViaduct,
            difficulty: DifficultyDrivers {
                chapter: 1,
                index_in_chapter: 1,
                nominal_range_u: 20.0,
                crosswind_magnitude: 0.0,
                timing_window_ticks: 0,
                reflector_hops: 0,
                par_shots: 1,
                par_ticks: 100,
                pulse_capacitor_limit: None,
            },
            coverage_labels: vec![CoverageLabel::BasicSightline],
            weather: WeatherProfile {
                base_wind: Vec3::ZERO,
                gust_amplitude: Vec3::ZERO,
                gust_period_ticks: 60,
                spatial_turbulence: 0.0,
                mist_density: 0.0,
                fog_color_rgb: [0.5, 0.5, 0.6],
                sky_top_rgb: [0.2, 0.3, 0.5],
                sky_horizon_rgb: [0.6, 0.6, 0.6],
            },
            spawn: SpawnPose {
                position: Vec3::ZERO,
                yaw_rad: 0.0,
                pitch_rad: 0.0,
            },
            exit: ExitZone {
                center: Vec3::new(0.0, 1.0, -4.0),
                half_extents: Vec3::splat(1.0),
                label: "E".into(),
            },
            world_bounds: Aabb::new(Vec3::new(-40.0, -10.0, -60.0), Vec3::new(40.0, 40.0, 40.0)),
            platforms: vec![],
            obstacles: vec![],
            screens: vec![],
            refracting_fields: vec![],
            targets: vec![],
            scripted_routes: vec![],
            objective_dag: ObjectiveDag {
                nodes: vec![ObjectiveNode {
                    id: "o".into(),
                    label: "o".into(),
                    required_target_ids: vec![],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: true,
                }],
            },
            camera_timeline: pr_math::CameraTimeline::new("c", false, vec![]),
            skyline_props: vec![
                SkylineProp {
                    id: "front".into(),
                    position: Vec3::new(0.0, 0.0, -30.0),
                    scale: Vec3::splat(4.0),
                    rotation: Quat::IDENTITY,
                    color_rgb: [0.3, 0.3, 0.3],
                },
                SkylineProp {
                    id: "behind".into(),
                    position: Vec3::new(0.0, 0.0, 30.0),
                    scale: Vec3::splat(4.0),
                    rotation: Quat::IDENTITY,
                    color_rgb: [0.3, 0.3, 0.3],
                },
            ],
            author_notes: "".into(),
        };
        let rep = cull_level_against_frustum(&level, &fr);
        assert_eq!(rep.visible_skyline_indices, vec![0]);
        assert_eq!(rep.culled_skyline_count, 1);

        let rt_fb = crate::raytracer::raytrace_level_scene(
            &level,
            &cam,
            0.0,
            &crate::raytracer::RaytracerConfig {
                width: 80,
                height: 45,
                max_reflection_depth: 2,
                supersample_2x2: false,
                enable_shadows: true,
            },
        )
        .unwrap();
        assert_eq!(rt_fb.width, 80);
    }
}
