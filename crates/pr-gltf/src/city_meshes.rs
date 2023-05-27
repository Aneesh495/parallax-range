use crate::mesh::{MeshPrimitiveData, build_box_mesh};
use crate::props::merge_primitives;
use pr_math::Vec3;

/// Builds a stepped elevated-city cooling tower / setback spire mesh with crown beacon pedestal.
pub fn build_setback_spire_mesh(base_width: f64, total_height: f64) -> MeshPrimitiveData {
    let w0 = base_width;
    let w1 = base_width * 0.72;
    let w2 = base_width * 0.44;
    let h0 = total_height * 0.50;
    let h1 = total_height * 0.32;
    let h2 = total_height * 0.18;

    let tier0 = build_box_mesh(Vec3::new(w0 * 0.5, h0 * 0.5, w0 * 0.5));
    let tier1 = build_box_mesh(Vec3::new(w1 * 0.5, h1 * 0.5, w1 * 0.5));
    let tier2 = build_box_mesh(Vec3::new(w2 * 0.5, h2 * 0.5, w2 * 0.5));
    let mast = build_box_mesh(Vec3::new(0.22, total_height * 0.14, 0.22));

    merge_primitives(&[
        (tier0, Vec3::new(0.0, h0 * 0.5, 0.0)),
        (tier1, Vec3::new(0.0, h0 + h1 * 0.5, 0.0)),
        (tier2, Vec3::new(0.0, h0 + h1 + h2 * 0.5, 0.0)),
        (mast, Vec3::new(0.0, total_height + total_height * 0.14, 0.0)),
    ])
}

/// Builds a suspension gantry tower frame with twin vertical legs and horizontal cross-struts.
pub fn build_suspension_pylon_mesh(span_width: f64, height: f64) -> MeshPrimitiveData {
    let leg_half = Vec3::new(0.42, height * 0.5, 0.42);
    let left_leg = build_box_mesh(leg_half);
    let right_leg = build_box_mesh(leg_half);
    let top_cap = build_box_mesh(Vec3::new(span_width * 0.5 + 0.5, 0.45, 0.55));
    let mid_brace = build_box_mesh(Vec3::new(span_width * 0.5, 0.30, 0.35));

    merge_primitives(&[
        (left_leg, Vec3::new(-span_width * 0.5, height * 0.5, 0.0)),
        (right_leg, Vec3::new(span_width * 0.5, height * 0.5, 0.0)),
        (top_cap, Vec3::new(0.0, height, 0.0)),
        (mid_brace, Vec3::new(0.0, height * 0.58, 0.0)),
    ])
}

/// Builds a rooftop anemometer & weather telemetry mast for wind-laden chapters.
pub fn build_anemometer_mast_mesh(height: f64) -> MeshPrimitiveData {
    let pole = build_box_mesh(Vec3::new(0.14, height * 0.5, 0.14));
    let arm_a = build_box_mesh(Vec3::new(1.1, 0.07, 0.07));
    let arm_b = build_box_mesh(Vec3::new(0.07, 0.07, 1.1));
    let cup = build_box_mesh(Vec3::new(0.18, 0.18, 0.18));

    merge_primitives(&[
        (pole, Vec3::new(0.0, height * 0.5, 0.0)),
        (arm_a, Vec3::new(0.0, height, 0.0)),
        (arm_b, Vec3::new(0.0, height, 0.0)),
        (cup.clone(), Vec3::new(1.1, height, 0.0)),
        (cup.clone(), Vec3::new(-1.1, height, 0.0)),
        (cup.clone(), Vec3::new(0.0, height, 1.1)),
        (cup, Vec3::new(0.0, height, -1.1)),
    ])
}

/// Builds a segmented parabolic arch bridge rib spanning `[-half_span, +half_span]`.
pub fn build_parabolic_arch_mesh(half_span: f64, rise: f64, segments: usize) -> MeshPrimitiveData {
    let segs = segments.max(4);
    let mut parts = Vec::with_capacity(segs);
    let seg_w = (half_span * 2.0) / segs as f64;
    for i in 0..segs {
        let u = ((i as f64 + 0.5) / segs as f64) * 2.0 - 1.0;
        let x = u * half_span;
        let y = rise * (1.0 - u * u);
        let rib = build_box_mesh(Vec3::new(seg_w * 0.55, 0.32, 0.45));
        parts.push((rib, Vec3::new(x, y, 0.0)));
    }
    merge_primitives(&parts)
}
