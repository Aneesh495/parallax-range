use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use thiserror::Error;

/// Error returned when validating or advancing an objective DAG.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum DagError {
    #[error("duplicate objective node id: {0}")]
    DuplicateNode(String),
    #[error("objective node '{node}' depends on unknown node '{dep}'")]
    MissingDependency { node: String, dep: String },
    #[error("objective DAG contains a cycle involving '{0}'")]
    CycleDetected(String),
    #[error("level has no required exit objective")]
    MissingExitObjective,
}

/// Runtime completion status for an objective node.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ObjectiveStatus {
    Locked,
    Available,
    Completed,
}

/// Single node inside a level's objective directed acyclic graph.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectiveNode {
    pub id: String,
    pub label: String,
    pub required_target_ids: Vec<String>,
    pub depends_on: Vec<String>,
    /// Optional tick window relative to level start or gate activation.
    pub max_elapsed_ticks: Option<u32>,
    /// If `true`, player must stay out of restricted contact zones until this node completes.
    pub noncontact_required: bool,
    /// Marks this node as unlocking or representing the playable level exit.
    pub unlocks_exit: bool,
}

/// Directed Acyclic Graph modeling multi-stage puzzle dependencies per level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObjectiveDag {
    pub nodes: Vec<ObjectiveNode>,
}

impl ObjectiveDag {
    pub fn validate(&self) -> Result<(), DagError> {
        let mut by_id: HashMap<&str, &ObjectiveNode> = HashMap::new();
        let mut has_exit = false;
        for n in &self.nodes {
            if by_id.insert(n.id.as_str(), n).is_some() {
                return Err(DagError::DuplicateNode(n.id.clone()));
            }
            if n.unlocks_exit {
                has_exit = true;
            }
        }
        if !has_exit {
            return Err(DagError::MissingExitObjective);
        }
        for n in &self.nodes {
            for dep in &n.depends_on {
                if !by_id.contains_key(dep.as_str()) {
                    return Err(DagError::MissingDependency {
                        node: n.id.clone(),
                        dep: dep.clone(),
                    });
                }
            }
        }
        // Kahn / DFS cycle detection.
        let mut state: HashMap<&str, u8> = HashMap::new();
        for n in &self.nodes {
            dfs_cycle(n.id.as_str(), &by_id, &mut state)?;
        }
        Ok(())
    }

    /// Evaluates current node statuses given the set of activated target IDs.
    pub fn evaluate_statuses(
        &self,
        activated_targets: &HashSet<String>,
        noncontact_violated: bool,
    ) -> HashMap<String, ObjectiveStatus> {
        let mut completed: HashSet<String> = HashSet::new();
        let mut statuses: HashMap<String, ObjectiveStatus> = HashMap::new();

        // Topological iterations until fixed point (DAG guarantees termination <= nodes.len()).
        for _ in 0..=self.nodes.len() {
            let mut changed = false;
            for node in &self.nodes {
                if completed.contains(&node.id) {
                    continue;
                }
                let deps_done = node.depends_on.iter().all(|d| completed.contains(d));
                let targets_done = node
                    .required_target_ids
                    .iter()
                    .all(|t| activated_targets.contains(t));
                let contact_ok = !node.noncontact_required || !noncontact_violated;
                if deps_done && targets_done && contact_ok {
                    completed.insert(node.id.clone());
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }

        for node in &self.nodes {
            if completed.contains(&node.id) {
                statuses.insert(node.id.clone(), ObjectiveStatus::Completed);
            } else if node.depends_on.iter().all(|d| completed.contains(d)) {
                statuses.insert(node.id.clone(), ObjectiveStatus::Available);
            } else {
                statuses.insert(node.id.clone(), ObjectiveStatus::Locked);
            }
        }
        statuses
    }

    /// Returns `true` when all exit-unlocking nodes are completed.
    pub fn is_exit_unlocked(
        &self,
        activated_targets: &HashSet<String>,
        noncontact_violated: bool,
    ) -> bool {
        let statuses = self.evaluate_statuses(activated_targets, noncontact_violated);
        self.nodes
            .iter()
            .filter(|n| n.unlocks_exit)
            .all(|n| statuses.get(&n.id) == Some(&ObjectiveStatus::Completed))
    }
}

fn dfs_cycle<'a>(
    id: &'a str,
    by_id: &HashMap<&'a str, &'a ObjectiveNode>,
    state: &mut HashMap<&'a str, u8>,
) -> Result<(), DagError> {
    match state.get(id).copied() {
        Some(2) => return Ok(()),
        Some(1) => return Err(DagError::CycleDetected(id.to_string())),
        _ => {}
    }
    state.insert(id, 1);
    if let Some(node) = by_id.get(id) {
        for dep in &node.depends_on {
            dfs_cycle(dep.as_str(), by_id, state)?;
        }
    }
    state.insert(id, 2);
    Ok(())
}
