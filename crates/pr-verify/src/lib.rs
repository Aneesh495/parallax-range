//! Independent RK4 segment oracle (G03), state compatibility & semantic negative controls (G05),
//! full clean-start-to-credits acceptance runner (G01-G06), and bundle verifier.

pub mod compat;
pub mod evidence_report;
pub mod fuzz_invariants;
pub mod gates;
pub mod oracle;

pub use compat::{
    CompatSuiteReport, NegativeControlOutcome, NegativeControlSuiteReport,
    run_compatibility_suite, run_negative_controls,
};
pub use evidence_report::format_acceptance_markdown;
pub use fuzz_invariants::{FuzzInvariantReport, run_deterministic_fuzz_invariants};
pub use gates::{
    AcceptanceSummary, VerificationSummary, run_acceptance_campaign, verify_acceptance_bundle,
};
pub use oracle::{OracleComparisonReport, OraclePropertyReport, run_oracle_property_suite};
