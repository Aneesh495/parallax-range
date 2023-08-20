//! Independent RK4 segment oracle (G03), state compatibility & semantic negative controls (G05),
//! full clean-start-to-credits acceptance runner (G01-G06), and bundle verifier.

pub mod audit_matrix;
pub mod compat;
pub mod coverage_ledger;
pub mod evidence_report;
pub mod fuzz_invariants;
pub mod gates;
pub mod hash_audit;
pub mod oracle;
pub mod physics_benchmarks;
pub mod replay_matrix;
pub mod stat_tests;

pub use audit_matrix::{
    CampaignAuditMatrixReport, CampaignLevelMatrixRow, build_campaign_audit_matrix,
    format_audit_matrix_markdown,
};
pub use compat::{
    CompatSuiteReport, NegativeControlOutcome, NegativeControlSuiteReport,
    run_compatibility_suite, run_negative_controls,
};
pub use coverage_ledger::{
    GateTraceEntry, VerificationTraceLedger, build_verification_trace_ledger,
    format_trace_ledger_markdown,
};
pub use evidence_report::format_acceptance_markdown;
pub use fuzz_invariants::{FuzzInvariantReport, run_deterministic_fuzz_invariants};
pub use gates::{
    AcceptanceSummary, VerificationSummary, run_acceptance_campaign, verify_acceptance_bundle,
};
pub use hash_audit::{
    CrossModuleHashAuditReport, HashBoundaryCheck, run_cross_module_hash_audit,
};
pub use oracle::{OracleComparisonReport, OraclePropertyReport, run_oracle_property_suite};
pub use physics_benchmarks::{
    BvhThroughputBenchmark, IntegratorConvergenceRow, PhysicsBenchmarkReport,
    benchmark_bvh_vs_linear, benchmark_integrator_convergence, run_physics_benchmark_suite,
};
pub use replay_matrix::{ReplayInvarianceRow, ReplayMatrixAuditReport, run_replay_invariance_matrix};
pub use stat_tests::{
    BootstrapDifferenceCi, DescriptiveStats, MannWhitneyResult, WelchTTestResult,
    bootstrap_mean_difference_ci, mann_whitney_u_test, summarize_sample, welch_t_test,
};
