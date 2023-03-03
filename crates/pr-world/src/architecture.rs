use crate::level::{ObstacleBlock, ObstacleKind, PlatformBlock, SkylineProp, SkylineTheme};
use pr_math::{Aabb, Quat, Vec3};
use serde::{Deserialize, Serialize};

/// Parametric specification for an elevated city bridge gantry truss or tower span.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GantrySpanSpec {
    pub id_prefix: String,
    pub start: Vec3,
    pub end: Vec3,
    pub deck_width_u: f64,
    pub arch_height_u: f64,
    pub pylon_count: usize,
    pub theme: SkylineTheme,
}

/// Generates walkable deck segments, overhead arch beams, and structural pylons
/// for an elevated city bridge gantry.
pub fn build_gantry_span(spec: &GantrySpanSpec) -> (Vec<PlatformBlock>, Vec<ObstacleBlock>, Vec<SkylineProp>) {
    let mut platforms = Vec::new();
    let mut obstacles = Vec::new();
    let mut props = Vec::new();

    let (deck_rgb, steel_rgb) = match spec.theme {
        SkylineTheme::DawnViaduct => ([0.30, 0.34, 0.41], [0.44, 0.47, 0.54]),
        SkylineTheme::MistGantry => ([0.26, 0.33, 0.39], [0.38, 0.44, 0.49]),
        SkylineTheme::AmberFoundry => ([0.33, 0.28, 0.26], [0.48, 0.36, 0.30]),
        SkylineTheme::GlassRefractor => ([0.24, 0.34, 0.42], [0.36, 0.48, 0.56]),
        SkylineTheme::SodiumOverpass => ([0.30, 0.27, 0.24], [0.46, 0.38, 0.30]),
        SkylineTheme::ZenithDusk => ([0.22, 0.22, 0.30], [0.36, 0.34, 0.46]),
    };

    let min_x = spec.start.x.min(spec.end.x) - spec.deck_width_u * 0.5;
    let max_x = spec.start.x.max(spec.end.x) + spec.deck_width_u * 0.5;
    let min_z = spec.start.z.min(spec.end.z);
    let max_z = spec.start.z.max(spec.end.z);
    let deck_y = spec.start.y.min(spec.end.y);

    platforms.push(PlatformBlock {
        id: format!("{}_deck", spec.id_prefix),
        bounds: Aabb::new(
            Vec3::new(min_x, deck_y - 1.4, min_z),
            Vec3::new(max_x, deck_y, max_z),
        ),
        color_rgb: deck_rgb,
        restricted_contact: false,
    });

    let count = spec.pylon_count.max(2);
    for i in 0..count {
        let t = i as f64 / (count - 1) as f64;
        let center = spec.start.lerp(spec.end, t);
        let half_w = spec.deck_width_u * 0.5 + 0.45;
        for (side_name, sx) in [("l", -half_w), ("r", half_w)] {
            obstacles.push(ObstacleBlock {
                id: format!("{}_pylon_{}_{}", spec.id_prefix, i, side_name),
                kind: ObstacleKind::TowerPillar,
                bounds: Aabb::from_center_half(
                    Vec3::new(center.x + sx, deck_y + spec.arch_height_u * 0.5, center.z),
                    Vec3::new(0.35, spec.arch_height_u * 0.5, 0.35),
                ),
                color_rgb: steel_rgb,
                decorative_skyline: false,
            });
        }
        obstacles.push(ObstacleBlock {
            id: format!("{}_crossbeam_{}", spec.id_prefix, i),
            kind: ObstacleKind::GantryBeam,
            bounds: Aabb::from_center_half(
                Vec3::new(center.x, deck_y + spec.arch_height_u, center.z),
                Vec3::new(half_w + 0.35, 0.4, 0.4),
            ),
            color_rgb: steel_rgb,
            decorative_skyline: false,
        });
    }

    // Decorative suspension towers flanking the span.
    for (idx, side) in [-1.0_f64, 1.0].iter().enumerate() {
        props.push(SkylineProp {
            id: format!("{}_anchor_mast_{}", spec.id_prefix, idx),
            position: Vec3::new(
                spec.start.x + side * (spec.deck_width_u + 8.0),
                deck_y + spec.arch_height_u * 0.75,
                0.5 * (min_z + max_z),
            ),
            scale: Vec3::new(2.2, spec.arch_height_u * 2.4, 2.2),
            rotation: Quat::IDENTITY,
            color_rgb: steel_rgb,
        });
    }

    (platforms, obstacles, props)
}
