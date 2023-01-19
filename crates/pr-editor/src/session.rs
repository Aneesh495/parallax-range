use pr_campaign::{ReferenceSolutionPlan, synthesize_reference_inputs};
use pr_math::{Aabb, Quat, Vec3};
use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};
use pr_world::{
    CoverageLabel, LevelManifest, ObstacleBlock, PlatformBlock, ProtectiveScreen, RefractingField,
    TargetEntity, validate_level,
};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EditorError {
    #[error("nothing to undo")]
    NothingToUndo,
    #[error("nothing to redo")]
    NothingToRedo,
    #[error("target '{0}' not found in level")]
    TargetNotFound(String),
    #[error("platform '{0}' not found in level")]
    PlatformNotFound(String),
    #[error("obstacle '{0}' not found in level")]
    ObstacleNotFound(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EditorCommand {
    AddPlatform(PlatformBlock),
    MovePlatform { id: String, delta: Vec3 },
    AddObstacle(ObstacleBlock),
    RemoveObstacle(String),
    AddTarget(TargetEntity),
    MoveTarget { id: String, new_pos: Vec3 },
    RotateTarget { id: String, new_rot: Quat },
    RemoveTarget(String),
    AddScreen(ProtectiveScreen),
    AddRefractingField(RefractingField),
    SetCoverageLabels(Vec<CoverageLabel>),
    SetTitleAndNotes { title: String, notes: String },
    UpdateWind(Vec3),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayInPlaceReport {
    pub level_id: String,
    pub valid_geometry: bool,
    pub validation_error: Option<String>,
    pub completed: bool,
    pub shots_fired: u32,
    pub completion_tick: Option<u32>,
    pub noncontact_violated: bool,
    pub activated_targets: Vec<String>,
    pub coverage_labels: Vec<CoverageLabel>,
}

#[derive(Debug, Clone)]
struct EditorSnapshot {
    level: LevelManifest,
    plan: ReferenceSolutionPlan,
}

/// Interactive level editor session with bounded undo/redo history and play-in-place verification.
#[derive(Debug, Clone)]
pub struct EditorSession {
    pub level: LevelManifest,
    pub plan: ReferenceSolutionPlan,
    undo_stack: Vec<EditorSnapshot>,
    redo_stack: Vec<EditorSnapshot>,
    max_history: usize,
}

impl EditorSession {
    pub fn new(level: LevelManifest, plan: ReferenceSolutionPlan) -> Self {
        Self {
            level,
            plan,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            max_history: 128,
        }
    }

    pub fn undo_depth(&self) -> usize {
        self.undo_stack.len()
    }

    pub fn redo_depth(&self) -> usize {
        self.redo_stack.len()
    }

    fn push_undo(&mut self) {
        if self.undo_stack.len() >= self.max_history {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(EditorSnapshot {
            level: self.level.clone(),
            plan: self.plan.clone(),
        });
        self.redo_stack.clear();
    }

    pub fn apply(&mut self, cmd: EditorCommand) -> Result<(), EditorError> {
        self.push_undo();
        let res = match cmd {
            EditorCommand::AddPlatform(p) => {
                self.level.platforms.push(p);
                Ok(())
            }
            EditorCommand::MovePlatform { id, delta } => {
                if let Some(p) = self.level.platforms.iter_mut().find(|p| p.id == id) {
                    p.bounds = Aabb::new(p.bounds.min + delta, p.bounds.max + delta);
                    Ok(())
                } else {
                    Err(EditorError::PlatformNotFound(id))
                }
            }
            EditorCommand::AddObstacle(o) => {
                self.level.obstacles.push(o);
                Ok(())
            }
            EditorCommand::RemoveObstacle(id) => {
                let before = self.level.obstacles.len();
                self.level.obstacles.retain(|o| o.id != id);
                if self.level.obstacles.len() == before {
                    Err(EditorError::ObstacleNotFound(id))
                } else {
                    Ok(())
                }
            }
            EditorCommand::AddTarget(t) => {
                self.level.targets.push(t);
                Ok(())
            }
            EditorCommand::MoveTarget { id, new_pos } => {
                if let Some(t) = self.level.targets.iter_mut().find(|t| t.id == id) {
                    t.base_position = new_pos;
                    Ok(())
                } else {
                    Err(EditorError::TargetNotFound(id))
                }
            }
            EditorCommand::RotateTarget { id, new_rot } => {
                if let Some(t) = self.level.targets.iter_mut().find(|t| t.id == id) {
                    t.base_orientation = new_rot.normalized();
                    Ok(())
                } else {
                    Err(EditorError::TargetNotFound(id))
                }
            }
            EditorCommand::RemoveTarget(id) => {
                let before = self.level.targets.len();
                self.level.targets.retain(|t| t.id != id);
                if self.level.targets.len() == before {
                    Err(EditorError::TargetNotFound(id))
                } else {
                    Ok(())
                }
            }
            EditorCommand::AddScreen(s) => {
                self.level.screens.push(s);
                Ok(())
            }
            EditorCommand::AddRefractingField(f) => {
                self.level.refracting_fields.push(f);
                Ok(())
            }
            EditorCommand::SetCoverageLabels(labels) => {
                self.level.coverage_labels = labels;
                Ok(())
            }
            EditorCommand::SetTitleAndNotes { title, notes } => {
                self.level.title = title;
                self.level.author_notes = notes;
                Ok(())
            }
            EditorCommand::UpdateWind(w) => {
                self.level.weather.base_wind = w;
                Ok(())
            }
        };
        if res.is_err() {
            if let Some(prev) = self.undo_stack.pop() {
                self.level = prev.level;
                self.plan = prev.plan;
            }
        }
        res
    }

    pub fn undo(&mut self) -> Result<(), EditorError> {
        let snap = self.undo_stack.pop().ok_or(EditorError::NothingToUndo)?;
        self.redo_stack.push(EditorSnapshot {
            level: self.level.clone(),
            plan: self.plan.clone(),
        });
        self.level = snap.level;
        self.plan = snap.plan;
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), EditorError> {
        let snap = self.redo_stack.pop().ok_or(EditorError::NothingToRedo)?;
        self.undo_stack.push(EditorSnapshot {
            level: self.level.clone(),
            plan: self.plan.clone(),
        });
        self.level = snap.level;
        self.plan = snap.plan;
        Ok(())
    }

    /// Runs live geometry validation and play-in-place execution of the current reference solution.
    pub fn verify_play_in_place(&self) -> PlayInPlaceReport {
        if let Err(err) = validate_level(&self.level) {
            return PlayInPlaceReport {
                level_id: self.level.id.clone(),
                valid_geometry: false,
                validation_error: Some(err.to_string()),
                completed: false,
                shots_fired: 0,
                completion_tick: None,
                noncontact_violated: false,
                activated_targets: Vec::new(),
                coverage_labels: self.level.coverage_labels.clone(),
            };
        }

        let cfg = PulsePhysicsConfig::default();
        let settings = ScopeSettings::default();
        let inputs = synthesize_reference_inputs(&self.level, &self.plan, &cfg, &settings);
        let mut world = SimulationWorld::new(self.level.clone(), cfg, settings)
            .expect("validated level constructs");
        for f in &inputs {
            world.step_tick(f);
        }
        let mut activated: Vec<String> = world.activated_targets.iter().cloned().collect();
        activated.sort();
        PlayInPlaceReport {
            level_id: self.level.id.clone(),
            valid_geometry: true,
            validation_error: None,
            completed: world.completed,
            shots_fired: world.shots_fired,
            completion_tick: world.completion_tick,
            noncontact_violated: world.noncontact_violated,
            activated_targets: activated,
            coverage_labels: self.level.coverage_labels.clone(),
        }
    }
}
