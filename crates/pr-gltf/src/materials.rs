use pr_world::{ObstacleKind, SkylineTheme, TargetClass};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Physically motivated glTF 2.0 metallic-roughness PBR material descriptor.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GltfPbrMaterialSpec {
    pub name: String,
    pub base_color_factor: [f32; 4],
    pub metallic_factor: f32,
    pub roughness_factor: f32,
    pub emissive_factor: [f32; 3],
    pub alpha_mode: String,
    pub double_sided: bool,
}

impl GltfPbrMaterialSpec {
    pub fn to_gltf_json(&self) -> Value {
        let mut obj = json!({
            "name": self.name,
            "pbrMetallicRoughness": {
                "baseColorFactor": self.base_color_factor,
                "metallicFactor": self.metallic_factor.clamp(0.0, 1.0),
                "roughnessFactor": self.roughness_factor.clamp(0.04, 1.0),
            },
            "emissiveFactor": self.emissive_factor,
            "alphaMode": self.alpha_mode,
            "doubleSided": self.double_sided,
        });
        if self.alpha_mode == "MASK" {
            obj["alphaCutoff"] = json!(0.5);
        }
        obj
    }
}

/// Complete palette of named PBR materials bound during glTF/GLB city exports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CityMaterialPalette {
    pub theme: SkylineTheme,
    pub specs: Vec<GltfPbrMaterialSpec>,
}

/// Builds the full named PBR material palette for a district theme.
pub fn build_city_material_palette(theme: SkylineTheme) -> CityMaterialPalette {
    let deck_rgb = match theme {
        SkylineTheme::DawnViaduct => [0.27, 0.31, 0.38],
        SkylineTheme::MistGantry => [0.25, 0.32, 0.37],
        SkylineTheme::AmberFoundry => [0.32, 0.25, 0.23],
        SkylineTheme::GlassRefractor => [0.22, 0.33, 0.40],
        SkylineTheme::SodiumOverpass => [0.26, 0.23, 0.22],
        SkylineTheme::ZenithDusk => [0.20, 0.20, 0.31],
    };

    let specs = vec![
        GltfPbrMaterialSpec {
            name: "walkable_deck_concrete".into(),
            base_color_factor: [deck_rgb[0], deck_rgb[1], deck_rgb[2], 1.0],
            metallic_factor: 0.08,
            roughness_factor: 0.84,
            emissive_factor: [0.0, 0.0, 0.0],
            alpha_mode: "OPAQUE".into(),
            double_sided: false,
        },
        GltfPbrMaterialSpec {
            name: "restricted_contact_trim".into(),
            base_color_factor: [0.80, 0.20, 0.22, 1.0],
            metallic_factor: 0.15,
            roughness_factor: 0.45,
            emissive_factor: [0.22, 0.03, 0.03],
            alpha_mode: "OPAQUE".into(),
            double_sided: false,
        },
        GltfPbrMaterialSpec {
            name: "structural_parapet_steel".into(),
            base_color_factor: [0.34, 0.37, 0.43, 1.0],
            metallic_factor: 0.65,
            roughness_factor: 0.48,
            emissive_factor: [0.0, 0.0, 0.0],
            alpha_mode: "OPAQUE".into(),
            double_sided: false,
        },
        GltfPbrMaterialSpec {
            name: "thin_louver_brass".into(),
            base_color_factor: [0.52, 0.46, 0.36, 1.0],
            metallic_factor: 0.82,
            roughness_factor: 0.32,
            emissive_factor: [0.0, 0.0, 0.0],
            alpha_mode: "OPAQUE".into(),
            double_sided: true,
        },
        GltfPbrMaterialSpec {
            name: "protective_barrier_glass".into(),
            base_color_factor: [0.24, 0.78, 0.96, 0.42],
            metallic_factor: 0.10,
            roughness_factor: 0.12,
            emissive_factor: [0.04, 0.22, 0.32],
            alpha_mode: "BLEND".into(),
            double_sided: true,
        },
        GltfPbrMaterialSpec {
            name: "survey_reflector_mirror".into(),
            base_color_factor: [0.96, 0.86, 0.42, 1.0],
            metallic_factor: 0.96,
            roughness_factor: 0.08,
            emissive_factor: [0.08, 0.06, 0.01],
            alpha_mode: "OPAQUE".into(),
            double_sided: true,
        },
        GltfPbrMaterialSpec {
            name: "sensor_dish_ceramic".into(),
            base_color_factor: [0.22, 0.90, 0.84, 1.0],
            metallic_factor: 0.28,
            roughness_factor: 0.26,
            emissive_factor: [0.04, 0.24, 0.22],
            alpha_mode: "OPAQUE".into(),
            double_sided: false,
        },
        GltfPbrMaterialSpec {
            name: "resonator_violet_core".into(),
            base_color_factor: [0.85, 0.40, 0.96, 1.0],
            metallic_factor: 0.45,
            roughness_factor: 0.22,
            emissive_factor: [0.28, 0.08, 0.36],
            alpha_mode: "OPAQUE".into(),
            double_sided: false,
        },
        GltfPbrMaterialSpec {
            name: "refracting_field_prism".into(),
            base_color_factor: [0.30, 0.76, 0.95, 0.24],
            metallic_factor: 0.0,
            roughness_factor: 0.06,
            emissive_factor: [0.05, 0.16, 0.26],
            alpha_mode: "BLEND".into(),
            double_sided: true,
        },
    ];

    CityMaterialPalette { theme, specs }
}

/// Maps `ObstacleKind` to its canonical index inside `CityMaterialPalette.specs`.
pub fn material_index_for_obstacle(kind: ObstacleKind) -> usize {
    match kind {
        ObstacleKind::Parapet | ObstacleKind::GantryBeam => 2,
        ObstacleKind::ThinLouver => 3,
        ObstacleKind::TowerPillar | ObstacleKind::SkylineSpire => 0,
        ObstacleKind::BlockedEasyShutter => 2,
    }
}

/// Maps `TargetClass` to its canonical index inside `CityMaterialPalette.specs`.
pub fn material_index_for_target(class: TargetClass) -> usize {
    match class {
        TargetClass::SurveyReflector => 5,
        TargetClass::DelayedCausalTrigger => 7,
        TargetClass::OptionalCollectible => 5,
        TargetClass::PowerSwitch | TargetClass::MechanicalPlate => 3,
        TargetClass::Sensor | TargetClass::Drone | TargetClass::Banner => 6,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn city_material_palette_validates_all_pbr_factors_in_unit_bounds() {
        let pal = build_city_material_palette(SkylineTheme::ZenithDusk);
        assert!(pal.specs.len() >= 8);
        for spec in &pal.specs {
            assert!((0.0..=1.0).contains(&spec.metallic_factor));
            assert!((0.0..=1.0).contains(&spec.roughness_factor));
            let val = spec.to_gltf_json();
            assert_eq!(val["name"].as_str(), Some(spec.name.as_str()));
        }
        assert_eq!(material_index_for_target(TargetClass::SurveyReflector), 5);
    }
}
