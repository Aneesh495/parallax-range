use crate::vec::Vec3;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;

/// Streaming SHA-256 canonical hasher using explicit little-endian primitives.
#[derive(Debug, Default, Clone)]
pub struct CanonicalHasher {
    hasher: Sha256,
}

impl CanonicalHasher {
    pub fn new() -> Self {
        Self {
            hasher: Sha256::new(),
        }
    }

    pub fn update_str(&mut self, s: &str) {
        self.hasher.update(&(s.len() as u64).to_le_bytes());
        self.hasher.update(s.as_bytes());
    }

    pub fn update_u32(&mut self, v: u32) {
        self.hasher.update(v.to_le_bytes());
    }

    pub fn update_u64(&mut self, v: u64) {
        self.hasher.update(v.to_le_bytes());
    }

    pub fn update_i64(&mut self, v: i64) {
        self.hasher.update(v.to_le_bytes());
    }

    pub fn update_bool(&mut self, v: bool) {
        self.hasher.update([u8::from(v)]);
    }

    pub fn update_f64_quantized(&mut self, v: f64) {
        let q = (v * 1_000_000.0).round() as i64;
        self.update_i64(q);
    }

    pub fn update_vec3(&mut self, v: Vec3) {
        for q in v.quantize_micro() {
            self.update_i64(q);
        }
    }

    pub fn update_bytes(&mut self, bytes: &[u8]) {
        self.hasher.update(&(bytes.len() as u64).to_le_bytes());
        self.hasher.update(bytes);
    }

    pub fn finish_hex(self) -> String {
        let digest = self.hasher.finalize();
        let mut out = String::with_capacity(digest.len() * 2);
        for b in digest {
            use std::fmt::Write;
            let _ = write!(&mut out, "{b:02x}");
        }
        out
    }
}

/// Canonical scoring and tie-break comparison tuple specified by the campaign scoring contract.
///
/// Precedence order (best/highest rank first):
/// 1. Higher `total_score` wins.
/// 2. Higher `optional_collectibles` wins.
/// 3. Fewer `shots_fired` wins (elegance / pulse efficiency).
/// 4. Higher `accuracy_millipct` (0..=100_000) wins.
/// 5. Fewer `elapsed_ticks` wins.
/// 6. Fewer `restarts` wins.
/// 7. Lexicographically smaller `trace_sha256` breaks exact deterministic ties.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScoreTieKey {
    pub total_score: u64,
    pub optional_collectibles: u32,
    pub shots_fired: u32,
    pub accuracy_millipct: u32,
    pub elapsed_ticks: u32,
    pub restarts: u32,
    pub trace_sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TieBreakReason {
    HigherTotalScore,
    MoreCollectibles,
    FewerShotsFired,
    HigherAccuracy,
    FasterCompletionTicks,
    FewerRestarts,
    CanonicalTraceHashOrder,
    Identical,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TieBreakDecision {
    pub ordering: i8,
    pub reason: TieBreakReason,
}

/// Compares `a` vs `b`: `Ordering::Greater` means `a` ranks strictly ahead of `b`.
pub fn compare_score_tie_keys(a: &ScoreTieKey, b: &ScoreTieKey) -> (Ordering, TieBreakReason) {
    if a.total_score != b.total_score {
        return (a.total_score.cmp(&b.total_score), TieBreakReason::HigherTotalScore);
    }
    if a.optional_collectibles != b.optional_collectibles {
        return (
            a.optional_collectibles.cmp(&b.optional_collectibles),
            TieBreakReason::MoreCollectibles,
        );
    }
    if a.shots_fired != b.shots_fired {
        return (
            b.shots_fired.cmp(&a.shots_fired),
            TieBreakReason::FewerShotsFired,
        );
    }
    if a.accuracy_millipct != b.accuracy_millipct {
        return (
            a.accuracy_millipct.cmp(&b.accuracy_millipct),
            TieBreakReason::HigherAccuracy,
        );
    }
    if a.elapsed_ticks != b.elapsed_ticks {
        return (
            b.elapsed_ticks.cmp(&a.elapsed_ticks),
            TieBreakReason::FasterCompletionTicks,
        );
    }
    if a.restarts != b.restarts {
        return (b.restarts.cmp(&a.restarts), TieBreakReason::FewerRestarts);
    }
    match b.trace_sha256.cmp(&a.trace_sha256) {
        Ordering::Equal => (Ordering::Equal, TieBreakReason::Identical),
        ord => (ord, TieBreakReason::CanonicalTraceHashOrder),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::*;

    #[test]
    fn swept_segment_hits_thin_plate_without_tunneling() {
        let thin_wall = Aabb::new(Vec3::new(-5.0, 0.0, -10.05), Vec3::new(5.0, 10.0, -9.95));
        let fast_shot = Segment::new(Vec3::new(0.0, 5.0, 0.0), Vec3::new(0.0, 5.0, -50.0));
        let hit = intersect_segment_aabb(fast_shot, thin_wall).expect("must catch thin obstacle");
        assert!((hit.point.z - (-9.95)).abs() < 1e-6);
        assert!((hit.normal.z - 1.0).abs() < 1e-6);
    }

    #[test]
    fn tie_break_respects_canonical_precedence() {
        let a = ScoreTieKey {
            total_score: 2500,
            optional_collectibles: 1,
            shots_fired: 3,
            accuracy_millipct: 92_000,
            elapsed_ticks: 420,
            restarts: 0,
            trace_sha256: "aaaa".into(),
        };
        let mut b = a.clone();
        b.shots_fired = 4;
        let (ord, reason) = compare_score_tie_keys(&a, &b);
        assert_eq!(ord, Ordering::Greater);
        assert_eq!(reason, TieBreakReason::FewerShotsFired);
    }
}
