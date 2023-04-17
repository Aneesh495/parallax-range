use crate::bundle::hash_inputs;
use pr_pulse::PlayerInputFrame;
use serde::{Deserialize, Serialize};

/// Run-length compacted input segment preserving bit-exact `PlayerInputFrame` playback.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompactInputRun {
    pub repeat_count: u32,
    pub frame_template: PlayerInputFrame,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompactInputStream {
    pub total_ticks: u32,
    pub original_inputs_sha256: String,
    pub runs: Vec<CompactInputRun>,
}

fn frames_equal_ignoring_tick(a: &PlayerInputFrame, b: &PlayerInputFrame) -> bool {
    a.move_forward.to_bits() == b.move_forward.to_bits()
        && a.move_right.to_bits() == b.move_right.to_bits()
        && a.jump == b.jump
        && a.sprint == b.sprint
        && a.hold_breath == b.hold_breath
        && a.yaw_delta.to_bits() == b.yaw_delta.to_bits()
        && a.pitch_delta.to_bits() == b.pitch_delta.to_bits()
        && a.fire_pulse == b.fire_pulse
        && a.cycle_zoom == b.cycle_zoom
        && a.zero_delta_mrad.to_bits() == b.zero_delta_mrad.to_bits()
        && a.focal_delta_u.to_bits() == b.focal_delta_u.to_bits()
        && a.absolute_yaw.map(f64::to_bits) == b.absolute_yaw.map(f64::to_bits)
        && a.absolute_pitch.map(f64::to_bits) == b.absolute_pitch.map(f64::to_bits)
}

pub fn compress_inputs(inputs: &[PlayerInputFrame]) -> CompactInputStream {
    let original_inputs_sha256 = hash_inputs(inputs);
    let mut runs: Vec<CompactInputRun> = Vec::new();
    for f in inputs {
        if let Some(last) = runs.last_mut() {
            if frames_equal_ignoring_tick(&last.frame_template, f) {
                last.repeat_count += 1;
                continue;
            }
        }
        runs.push(CompactInputRun {
            repeat_count: 1,
            frame_template: f.clone(),
        });
    }
    CompactInputStream {
        total_ticks: inputs.len() as u32,
        original_inputs_sha256,
        runs,
    }
}

pub fn decompress_inputs(stream: &CompactInputStream) -> Result<Vec<PlayerInputFrame>, String> {
    let mut out = Vec::with_capacity(stream.total_ticks as usize);
    let mut tick = 0u32;
    for run in &stream.runs {
        for _ in 0..run.repeat_count {
            let mut f = run.frame_template.clone();
            f.tick = tick;
            out.push(f);
            tick += 1;
        }
    }
    let recomputed = hash_inputs(&out);
    if recomputed != stream.original_inputs_sha256 {
        return Err(format!(
            "decompressed hash mismatch: expected {}, got {}",
            stream.original_inputs_sha256, recomputed
        ));
    }
    Ok(out)
}
