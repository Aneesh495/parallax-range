use crate::dag::{DagError, ObjectiveDag};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};

/// Structural analysis of an `ObjectiveDag` including topological order and critical path depth.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DagTopologyReport {
    pub topological_order: Vec<String>,
    pub longest_chain_len: usize,
    pub exit_node_ids: Vec<String>,
    pub noncontact_node_count: usize,
    pub root_node_ids: Vec<String>,
}

/// Computes Kahn topological ordering and longest dependency chain length for `dag`.
pub fn analyze_dag_topology(dag: &ObjectiveDag) -> Result<DagTopologyReport, DagError> {
    dag.validate()?;

    let mut in_deg: HashMap<&str, usize> = HashMap::new();
    let mut children: HashMap<&str, Vec<&str>> = HashMap::new();
    for n in &dag.nodes {
        in_deg.insert(n.id.as_str(), n.depends_on.len());
        children.entry(n.id.as_str()).or_default();
    }
    for n in &dag.nodes {
        for dep in &n.depends_on {
            children.entry(dep.as_str()).or_default().push(n.id.as_str());
        }
    }

    let mut queue: VecDeque<&str> = in_deg
        .iter()
        .filter_map(|(k, d)| if *d == 0 { Some(*k) } else { None })
        .collect();
    let mut root_node_ids: Vec<String> = queue.iter().map(|s| (*s).to_string()).collect();
    root_node_ids.sort();

    let mut depth: HashMap<&str, usize> = HashMap::new();
    for r in &root_node_ids {
        depth.insert(r.as_str(), 1);
    }

    let mut order = Vec::with_capacity(dag.nodes.len());
    while let Some(u) = queue.pop_front() {
        order.push(u.to_string());
        let du = *depth.get(u).unwrap_or(&1);
        if let Some(ch) = children.get(u) {
            for &v in ch {
                let entry = depth.entry(v).or_insert(1);
                *entry = (*entry).max(du + 1);
                let deg = in_deg.get_mut(v).unwrap();
                *deg -= 1;
                if *deg == 0 {
                    queue.push_back(v);
                }
            }
        }
    }

    let longest_chain_len = depth.values().copied().max().unwrap_or(0);
    let exit_node_ids = dag
        .nodes
        .iter()
        .filter(|n| n.unlocks_exit)
        .map(|n| n.id.clone())
        .collect();
    let noncontact_node_count = dag.nodes.iter().filter(|n| n.noncontact_required).count();

    Ok(DagTopologyReport {
        topological_order: order,
        longest_chain_len,
        exit_node_ids,
        noncontact_node_count,
        root_node_ids,
    })
}

/// Computes all transitive prerequisite node IDs for `target_node_id`.
pub fn collect_prerequisites(dag: &ObjectiveDag, target_node_id: &str) -> HashSet<String> {
    let by_id: HashMap<&str, &crate::dag::ObjectiveNode> =
        dag.nodes.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut out = HashSet::new();
    let mut stack = vec![target_node_id];
    while let Some(cur) = stack.pop() {
        if let Some(node) = by_id.get(cur) {
            for dep in &node.depends_on {
                if out.insert(dep.clone()) {
                    stack.push(dep.as_str());
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::architecture::{GantrySpanSpec, build_gantry_span};
    use crate::dag::ObjectiveNode;
    use crate::level::SkylineTheme;
    use crate::presets::{ScopeHardwarePreset, ScopeHardwareProfile};
    use crate::weather_field::{LayeredWeatherField, WeatherCell, WeatherCellKind};
    use pr_math::{Aabb, Vec3};

    #[test]
    fn world_architecture_weather_presets_and_dag_topology_work() {
        let (plats, obs, props) = build_gantry_span(&GantrySpanSpec {
            id_prefix: "span_a".into(),
            start: Vec3::new(0.0, 0.0, 0.0),
            end: Vec3::new(0.0, 0.0, -24.0),
            deck_width_u: 6.0,
            arch_height_u: 7.0,
            pylon_count: 3,
            theme: SkylineTheme::MistGantry,
        });
        assert_eq!(plats.len(), 1);
        assert_eq!(obs.len(), 9);
        assert_eq!(props.len(), 2);

        let wf = LayeredWeatherField {
            cells: vec![WeatherCell {
                id: "updraft_1".into(),
                kind: WeatherCellKind::ThermalUpdraft,
                bounds: Aabb::new(Vec3::new(-5.0, 0.0, -10.0), Vec3::new(5.0, 12.0, 0.0)),
                accel_u_per_t2: Vec3::new(0.0, 8.0, 0.0),
                gust_frequency_hz: 0.0,
                extra_mist_density: 0.03,
            }],
        };
        assert_eq!(wf.sample_accel(Vec3::new(0.0, 3.0, -5.0), 0.0).y, 8.0);
        assert!(wf.sample_mist(Vec3::new(0.0, 3.0, -5.0)) > 0.02);

        let prof = ScopeHardwareProfile::from_preset(ScopeHardwarePreset::LongSpanSurvey);
        assert_eq!(prof.shape_controller_axis(0.05, 0.12), 0.0);
        assert!(prof.shape_controller_axis(0.9, 0.12) > 0.7);

        let dag = ObjectiveDag {
            nodes: vec![
                ObjectiveNode {
                    id: "n1".into(),
                    label: "A".into(),
                    required_target_ids: vec![],
                    depends_on: vec![],
                    max_elapsed_ticks: None,
                    noncontact_required: false,
                    unlocks_exit: false,
                },
                ObjectiveNode {
                    id: "n2".into(),
                    label: "B".into(),
                    required_target_ids: vec![],
                    depends_on: vec!["n1".into()],
                    max_elapsed_ticks: None,
                    noncontact_required: true,
                    unlocks_exit: true,
                },
            ],
        };
        let rep = analyze_dag_topology(&dag).unwrap();
        assert_eq!(rep.longest_chain_len, 2);
        assert_eq!(rep.noncontact_node_count, 1);
        assert!(collect_prerequisites(&dag, "n2").contains("n1"));
    }
}
