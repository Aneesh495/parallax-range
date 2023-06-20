use pr_math::{Aabb, Quat, SplitMix64, Vec3};
use pr_world::{SkylineProp, SkylineTheme};
use serde::{Deserialize, Serialize};

/// Architectural skyline silhouette metadata for one elevated-city district.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DistrictArchProfile {
    pub theme: SkylineTheme,
    pub district_name: String,
    pub datum_elevation_u: f64,
    pub mean_tower_height_u: f64,
    pub primary_tint: [f32; 3],
    pub accent_tint: [f32; 3],
    pub crane_density: usize,
    pub pylon_pairs: usize,
}

/// Spatial and clearance audit for a generated elevated-city district skyline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DistrictSkylineAudit {
    pub theme: SkylineTheme,
    pub seed: u64,
    pub prop_count: usize,
    pub min_clearance_to_play_u: f64,
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
    pub footprint_volume_u3: f64,
}

/// Returns the canonical elevated-city architectural profile for a chapter `theme`.
pub fn district_arch_profile(theme: SkylineTheme) -> DistrictArchProfile {
    match theme {
        SkylineTheme::DawnViaduct => DistrictArchProfile {
            theme,
            district_name: "Viaduct Crest".into(),
            datum_elevation_u: -36.0,
            mean_tower_height_u: 68.0,
            primary_tint: [0.26, 0.30, 0.40],
            accent_tint: [0.84, 0.68, 0.54],
            crane_density: 2,
            pylon_pairs: 5,
        },
        SkylineTheme::MistGantry => DistrictArchProfile {
            theme,
            district_name: "High Mist Gantry".into(),
            datum_elevation_u: -42.0,
            mean_tower_height_u: 76.0,
            primary_tint: [0.24, 0.31, 0.37],
            accent_tint: [0.58, 0.72, 0.78],
            crane_density: 5,
            pylon_pairs: 4,
        },
        SkylineTheme::AmberFoundry => DistrictArchProfile {
            theme,
            district_name: "Foundry Stacks".into(),
            datum_elevation_u: -40.0,
            mean_tower_height_u: 72.0,
            primary_tint: [0.31, 0.24, 0.22],
            accent_tint: [0.88, 0.52, 0.28],
            crane_density: 4,
            pylon_pairs: 4,
        },
        SkylineTheme::GlassRefractor => DistrictArchProfile {
            theme,
            district_name: "Refractor Terraces".into(),
            datum_elevation_u: -38.0,
            mean_tower_height_u: 84.0,
            primary_tint: [0.22, 0.34, 0.42],
            accent_tint: [0.46, 0.84, 0.94],
            crane_density: 2,
            pylon_pairs: 6,
        },
        SkylineTheme::SodiumOverpass => DistrictArchProfile {
            theme,
            district_name: "Sodium Flyover".into(),
            datum_elevation_u: -44.0,
            mean_tower_height_u: 78.0,
            primary_tint: [0.25, 0.22, 0.21],
            accent_tint: [0.96, 0.70, 0.28],
            crane_density: 3,
            pylon_pairs: 6,
        },
        SkylineTheme::ZenithDusk => DistrictArchProfile {
            theme,
            district_name: "Zenith Antenna Ridge".into(),
            datum_elevation_u: -48.0,
            mean_tower_height_u: 98.0,
            primary_tint: [0.18, 0.19, 0.30],
            accent_tint: [0.76, 0.44, 0.68],
            crane_density: 3,
            pylon_pairs: 7,
        },
    }
}

fn push_cantilever_crane(
    props: &mut Vec<SkylineProp>,
    prefix: &str,
    base_pos: Vec3,
    mast_height: f64,
    jib_length: f64,
    yaw_rad: f64,
    primary: [f32; 3],
    accent: [f32; 3],
) {
    let rot = Quat::from_axis_angle(Vec3::UNIT_Y, yaw_rad);
    // Vertical lattice mast.
    props.push(SkylineProp {
        id: format!("{prefix}_mast"),
        position: base_pos + Vec3::new(0.0, mast_height * 0.5, 0.0),
        scale: Vec3::new(3.2, mast_height, 3.2),
        rotation: rot,
        color_rgb: primary,
    });
    // Horizontal rotating jib + counterweight arm.
    let forward = rot.rotate_vec3(Vec3::new(1.0, 0.0, 0.0));
    props.push(SkylineProp {
        id: format!("{prefix}_jib"),
        position: base_pos + Vec3::new(0.0, mast_height + 1.4, 0.0) + forward * (jib_length * 0.22),
        scale: Vec3::new(jib_length, 2.2, 2.6),
        rotation: rot,
        color_rgb: accent,
    });
    // Counterweight box.
    props.push(SkylineProp {
        id: format!("{prefix}_counter"),
        position: base_pos + Vec3::new(0.0, mast_height + 1.0, 0.0) - forward * (jib_length * 0.34),
        scale: Vec3::new(4.8, 3.4, 3.8),
        rotation: rot,
        color_rgb: primary,
    });
}

fn push_viaduct_pier_span(
    props: &mut Vec<SkylineProp>,
    prefix: &str,
    span_center: Vec3,
    span_width: f64,
    deck_elev: f64,
    floor_elev: f64,
    tint: [f32; 3],
    beam_tint: [f32; 3],
) {
    let leg_h = (deck_elev - floor_elev).max(8.0);
    let half_w = span_width * 0.5;
    for (tag, sign) in [("l", -1.0), ("r", 1.0)] {
        props.push(SkylineProp {
            id: format!("{prefix}_pier_{tag}"),
            position: Vec3::new(
                span_center.x + sign * half_w,
                floor_elev + leg_h * 0.5,
                span_center.z,
            ),
            scale: Vec3::new(4.2, leg_h, 4.8),
            rotation: Quat::IDENTITY,
            color_rgb: tint,
        });
    }
    props.push(SkylineProp {
        id: format!("{prefix}_deck"),
        position: Vec3::new(span_center.x, deck_elev + 1.6, span_center.z),
        scale: Vec3::new(span_width + 10.0, 3.2, 6.2),
        rotation: Quat::IDENTITY,
        color_rgb: beam_tint,
    });
}

fn push_stepped_spire(
    props: &mut Vec<SkylineProp>,
    prefix: &str,
    base_pos: Vec3,
    base_width: f64,
    total_height: f64,
    primary: [f32; 3],
    accent: [f32; 3],
) {
    let h1 = total_height * 0.52;
    let h2 = total_height * 0.30;
    let h3 = total_height * 0.18;

    props.push(SkylineProp {
        id: format!("{prefix}_base"),
        position: base_pos + Vec3::new(0.0, h1 * 0.5, 0.0),
        scale: Vec3::new(base_width, h1, base_width * 0.92),
        rotation: Quat::IDENTITY,
        color_rgb: primary,
    });
    props.push(SkylineProp {
        id: format!("{prefix}_mid"),
        position: base_pos + Vec3::new(0.0, h1 + h2 * 0.5, 0.0),
        scale: Vec3::new(base_width * 0.66, h2, base_width * 0.62),
        rotation: Quat::IDENTITY,
        color_rgb: tint_mix(primary, accent, 0.25),
    });
    props.push(SkylineProp {
        id: format!("{prefix}_crown"),
        position: base_pos + Vec3::new(0.0, h1 + h2 + h3 * 0.5, 0.0),
        scale: Vec3::new(base_width * 0.22, h3, base_width * 0.22),
        rotation: Quat::IDENTITY,
        color_rgb: accent,
    });
}

fn push_foundry_stack(
    props: &mut Vec<SkylineProp>,
    prefix: &str,
    base_pos: Vec3,
    height: f64,
    primary: [f32; 3],
    ember: [f32; 3],
) {
    let r = 5.4;
    props.push(SkylineProp {
        id: format!("{prefix}_plinth"),
        position: base_pos + Vec3::new(0.0, height * 0.22, 0.0),
        scale: Vec3::new(r * 2.4, height * 0.44, r * 2.4),
        rotation: Quat::IDENTITY,
        color_rgb: primary,
    });
    props.push(SkylineProp {
        id: format!("{prefix}_flue"),
        position: base_pos + Vec3::new(0.0, height * 0.68, 0.0),
        scale: Vec3::new(r * 1.4, height * 0.48, r * 1.4),
        rotation: Quat::IDENTITY,
        color_rgb: tint_mix(primary, ember, 0.35),
    });
    props.push(SkylineProp {
        id: format!("{prefix}_collar"),
        position: base_pos + Vec3::new(0.0, height * 0.94, 0.0),
        scale: Vec3::new(r * 1.7, 2.2, r * 1.7),
        rotation: Quat::IDENTITY,
        color_rgb: ember,
    });
}

fn push_refractor_fin_cluster(
    props: &mut Vec<SkylineProp>,
    prefix: &str,
    base_pos: Vec3,
    height: f64,
    yaw_rad: f64,
    glass_tint: [f32; 3],
    frame_tint: [f32; 3],
) {
    let rot = Quat::from_axis_angle(Vec3::UNIT_Y, yaw_rad);
    for (idx, offset) in [-5.0, 0.0, 5.0].into_iter().enumerate() {
        let local_h = height * if idx == 1 { 1.0 } else { 0.78 };
        let world_off = rot.rotate_vec3(Vec3::new(offset, local_h * 0.5, 0.0));
        props.push(SkylineProp {
            id: format!("{prefix}_fin_{idx}"),
            position: base_pos + world_off,
            scale: Vec3::new(2.2, local_h, 9.5),
            rotation: rot,
            color_rgb: if idx == 1 { glass_tint } else { frame_tint },
        });
    }
}

fn tint_mix(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    let k = t.clamp(0.0, 1.0);
    [
        a[0] + (b[0] - a[0]) * k,
        a[1] + (b[1] - a[1]) * k,
        a[2] + (b[2] - a[2]) * k,
    ]
}

fn prop_approx_aabb(prop: &SkylineProp) -> Aabb {
    let max_dim = prop.scale.x.abs().max(prop.scale.z.abs()) * 0.72;
    let hy = prop.scale.y.abs() * 0.5;
    Aabb::new(
        Vec3::new(
            prop.position.x - max_dim,
            prop.position.y - hy,
            prop.position.z - max_dim,
        ),
        Vec3::new(
            prop.position.x + max_dim,
            prop.position.y + hy,
            prop.position.z + max_dim,
        ),
    )
}

fn aabb_gap_distance(a: Aabb, b: Aabb) -> f64 {
    let dx = (b.min.x - a.max.x).max(a.min.x - b.max.x).max(0.0);
    let dy = (b.min.y - a.max.y).max(a.min.y - b.max.y).max(0.0);
    let dz = (b.min.z - a.max.z).max(a.min.z - b.max.z).max(0.0);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

/// Filters out any decorative skyline prop overlapping `play_bounds` expanded by `margin_u`.
pub fn filter_props_outside_play_corridor(
    props: Vec<SkylineProp>,
    play_bounds: Aabb,
    margin_u: f64,
) -> Vec<SkylineProp> {
    let guarded = Aabb::new(
        play_bounds.min - Vec3::splat(margin_u),
        play_bounds.max + Vec3::splat(margin_u),
    );
    props
        .into_iter()
        .filter(|p| !prop_approx_aabb(p).intersects_aabb(guarded))
        .collect()
}

/// Generates a rich district-specific skyline prop set guaranteed clear of `play_bounds`.
pub fn generate_district_skyline(
    seed: u64,
    theme: SkylineTheme,
    play_bounds: Aabb,
) -> (Vec<SkylineProp>, DistrictSkylineAudit) {
    let prof = district_arch_profile(theme);
    let mut rng = SplitMix64::new(seed ^ ((theme as u64 + 17).wrapping_mul(0xD6E8_FEB8_6659_FD93)));
    let mut raw = Vec::new();

    // 1. Flanking stepped architectural spires along both sides of the elevated canyon.
    for i in 0..10 {
        let side = if i % 2 == 0 { -1.0 } else { 1.0 };
        let x = side * rng.range_f64(74.0, 145.0);
        let z = rng.range_f64(-175.0, 48.0);
        let w = rng.range_f64(11.0, 20.0);
        let h = prof.mean_tower_height_u * rng.range_f64(0.75, 1.35);
        let base = Vec3::new(x, prof.datum_elevation_u, z);

        match theme {
            SkylineTheme::AmberFoundry => {
                push_foundry_stack(
                    &mut raw,
                    &format!("dist_stack_{i}"),
                    base,
                    h,
                    prof.primary_tint,
                    prof.accent_tint,
                );
            }
            SkylineTheme::GlassRefractor => {
                let yaw = rng.range_f64(-0.6, 0.6);
                push_refractor_fin_cluster(
                    &mut raw,
                    &format!("dist_prism_{i}"),
                    base,
                    h,
                    yaw,
                    prof.accent_tint,
                    prof.primary_tint,
                );
            }
            _ => {
                push_stepped_spire(
                    &mut raw,
                    &format!("dist_spire_{i}"),
                    base,
                    w,
                    h,
                    prof.primary_tint,
                    prof.accent_tint,
                );
            }
        }
    }

    // 2. Cantilever cranes perched along elevated construction ledges.
    for c in 0..prof.crane_density {
        let side = if c % 2 == 0 { 1.0 } else { -1.0 };
        let x = side * rng.range_f64(68.0, 108.0);
        let z = rng.range_f64(-135.0, 15.0);
        let mast_h = rng.range_f64(42.0, 66.0);
        let jib = rng.range_f64(24.0, 38.0);
        let yaw = rng.range_f64(-std::f64::consts::PI, std::f64::consts::PI);
        push_cantilever_crane(
            &mut raw,
            &format!("dist_crane_{c}"),
            Vec3::new(x, prof.datum_elevation_u, z),
            mast_h,
            jib,
            yaw,
            prof.primary_tint,
            prof.accent_tint,
        );
    }

    // 3. Viaduct or sodium flyover pier-and-deck spans framing deep background horizon.
    for p in 0..prof.pylon_pairs {
        let z = -125.0 - p as f64 * 16.0;
        let x_off = if p % 2 == 0 { 0.0 } else { rng.range_f64(-14.0, 14.0) };
        let deck_y = rng.range_f64(-12.0, -4.0);
        push_viaduct_pier_span(
            &mut raw,
            &format!("dist_viaduct_{p}"),
            Vec3::new(x_off, 0.0, z),
            44.0 + p as f64 * 6.0,
            deck_y,
            prof.datum_elevation_u - 12.0,
            prof.primary_tint,
            prof.accent_tint,
        );
    }

    // Enforce strict spatial separation from the active play bounds.
    let props = filter_props_outside_play_corridor(raw, play_bounds, 8.0);

    let mut min_pt = Vec3::splat(f64::INFINITY);
    let mut max_pt = Vec3::splat(f64::NEG_INFINITY);
    let mut min_gap = f64::INFINITY;

    for prop in &props {
        let box_p = prop_approx_aabb(prop);
        min_pt = min_pt.min(box_p.min);
        max_pt = max_pt.max(box_p.max);
        min_gap = min_gap.min(aabb_gap_distance(box_p, play_bounds));
    }

    if props.is_empty() {
        min_pt = Vec3::ZERO;
        max_pt = Vec3::ZERO;
        min_gap = 0.0;
    }

    let span = (max_pt - min_pt).max(Vec3::ZERO);
    let audit = DistrictSkylineAudit {
        theme,
        seed,
        prop_count: props.len(),
        min_clearance_to_play_u: min_gap,
        bounds_min: min_pt,
        bounds_max: max_pt,
        footprint_volume_u3: span.x * span.y * span.z,
    };

    (props, audit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_six_districts_generate_clear_non_overlapping_skylines() {
        let play_box = Aabb::new(Vec3::new(-45.0, -10.0, -95.0), Vec3::new(45.0, 40.0, 25.0));
        let themes = [
            SkylineTheme::DawnViaduct,
            SkylineTheme::MistGantry,
            SkylineTheme::AmberFoundry,
            SkylineTheme::GlassRefractor,
            SkylineTheme::SodiumOverpass,
            SkylineTheme::ZenithDusk,
        ];

        for theme in themes {
            let (props_a, audit_a) = generate_district_skyline(777, theme, play_box);
            let (props_b, audit_b) = generate_district_skyline(777, theme, play_box);
            assert_eq!(props_a, props_b, "skyline generator must be deterministic");
            assert_eq!(audit_a.prop_count, audit_b.prop_count);
            assert!(
                audit_a.prop_count >= 25,
                "district {:?} should have rich prop count, got {}",
                theme,
                audit_a.prop_count
            );
            assert!(
                audit_a.min_clearance_to_play_u >= 8.0,
                "district {:?} violated corridor clearance: {}",
                theme,
                audit_a.min_clearance_to_play_u
            );
        }
    }
}
