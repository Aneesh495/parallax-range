use crate::bundle::ReplayBundle;
use pr_pulse::{SimulationError, SimulationWorld};
use serde::{Deserialize, Serialize};

/// Checkpoint snapshot captured at periodic tick intervals for fast replay rewind.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplaySnapshot {
    pub tick: u32,
    pub state_sha256: String,
    pub world: SimulationWorld,
}

/// Interactive replay scrubber supporting forward step and arbitrary-tick rewind.
#[derive(Debug, Clone)]
pub struct ReplayPlayer {
    pub bundle: ReplayBundle,
    pub current: SimulationWorld,
    snapshots: Vec<ReplaySnapshot>,
    snapshot_stride: u32,
}

impl ReplayPlayer {
    pub fn new(bundle: ReplayBundle, snapshot_stride: u32) -> Result<Self, SimulationError> {
        let initial = SimulationWorld::new(
            bundle.level.clone(),
            bundle.physics_config.clone(),
            bundle.settings.clone(),
        )?;
        let snap0 = ReplaySnapshot {
            tick: 0,
            state_sha256: initial.state_hash(),
            world: initial.clone(),
        };
        Ok(Self {
            bundle,
            current: initial,
            snapshots: vec![snap0],
            snapshot_stride: snapshot_stride.max(1),
        })
    }

    pub fn total_ticks(&self) -> u32 {
        self.bundle.inputs.len() as u32
    }

    /// Steps forward up to `target_tick`, recording periodic rewind checkpoints.
    pub fn seek_to_tick(&mut self, target_tick: u32) {
        let clamped = target_tick.min(self.total_ticks());
        if clamped < self.current.tick {
            // Rewind to nearest preceding snapshot <= clamped.
            let mut best_idx = 0usize;
            for (i, s) in self.snapshots.iter().enumerate() {
                if s.tick <= clamped {
                    best_idx = i;
                } else {
                    break;
                }
            }
            self.current = self.snapshots[best_idx].world.clone();
        }
        while self.current.tick < clamped {
            let idx = self.current.tick as usize;
            if let Some(frame) = self.bundle.inputs.get(idx) {
                self.current.step_tick(frame);
                if self.current.tick % self.snapshot_stride == 0
                    && self.snapshots.last().map(|s| s.tick) != Some(self.current.tick)
                {
                    self.snapshots.push(ReplaySnapshot {
                        tick: self.current.tick,
                        state_sha256: self.current.state_hash(),
                        world: self.current.clone(),
                    });
                }
            } else {
                break;
            }
        }
    }
}
