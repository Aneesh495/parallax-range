use crate::agent::BlindPlayErrorKind;
use crate::report::BlindPlaySuiteReport;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlindPlayErrorHistogram {
    pub total_errors: u32,
    pub by_kind: BTreeMap<BlindPlayErrorKind, u32>,
    pub dominant_error: Option<BlindPlayErrorKind>,
}

/// Aggregates all blind-play errors across chapters and identifies the dominant failure mode.
pub fn summarize_error_histogram(suite: &BlindPlaySuiteReport) -> BlindPlayErrorHistogram {
    let mut by_kind: BTreeMap<BlindPlayErrorKind, u32> = BTreeMap::new();
    let mut total_errors = 0u32;
    for lvl in &suite.levels {
        for (k, v) in &lvl.error_counts {
            *by_kind.entry(*k).or_default() += *v;
            total_errors += *v;
        }
    }
    let dominant_error = by_kind
        .iter()
        .max_by_key(|(_, c)| *c)
        .map(|(k, _)| *k);

    BlindPlayErrorHistogram {
        total_errors,
        by_kind,
        dominant_error,
    }
}
