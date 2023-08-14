use anyhow::{Context, Result, bail};
use clap::{Parser, Subcommand};

mod dossier_cmd;
mod formatters;
mod tui_summary;
use pr_blindplay::{run_accessibility_validation, run_blind_play_suite};
use pr_campaign::{CampaignCatalog, PracticeKind, generate_practice_lane, synthesize_reference_inputs};
use pr_editor::{EditorSession, audit_campaign_coverage, audit_layout_uniqueness};
use pr_gltf::{export_level_glb, export_level_gltf_json, validate_glb_bytes};
use pr_pulse::{PulsePhysicsConfig, ScopeSettings, SimulationWorld};
use pr_render::{render_world_frame, run_skyline_render_benchmark};
use pr_replay::{
    ReplayBundle, build_one_tick_mistimed_variant, compare_exact_and_mistimed,
    record_replay_bundle, verify_replay_bundle,
};
use pr_server::serve_app;
use pr_verify::{
    run_acceptance_campaign, run_negative_controls, run_oracle_property_suite,
    verify_acceptance_bundle,
};
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "parallax-range",
    version,
    about = "Parallax Range: Elevated City Precision Optics Campaign, Renderer, Editor & Verifier"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Check environment, level catalog, and workspace prerequisites.
    Bootstrap,
    /// Audit all 36 campaign levels, mechanics coverage, and glTF 2.0 exports.
    Doctor,
    /// Run the Finale ch06_06 exact vs +1 tick mistimed demonstration and chapter captures.
    Demo {
        #[arg(long, default_value = "runs/demo")]
        out: PathBuf,
    },
    /// Execute domain unit/oracle/replay verification checks.
    Test,
    /// Execute full G01-G06 acceptance campaign and write evidence bundle.
    Acceptance {
        #[arg(long, default_value = "runs/acceptance")]
        out: PathBuf,
    },
    /// Independently verify an acceptance bundle and optional semantic negative controls.
    Verify {
        #[arg(long, default_value = "runs/acceptance")]
        bundle: PathBuf,
        #[arg(long)]
        run_negative_controls: bool,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Run semantic negative controls against a replay bundle.
    NegControls {
        #[arg(long)]
        replay: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Render native 3D PNG captures for one level or all chapter openers.
    Render {
        #[arg(long)]
        level: Option<String>,
        #[arg(long)]
        all_chapters: bool,
        #[arg(long, default_value_t = 960)]
        width: usize,
        #[arg(long, default_value_t = 540)]
        height: usize,
        #[arg(long, default_value = "runs/captures")]
        out: PathBuf,
    },
    /// Export Khronos glTF 2.0 (.glb and .gltf) scenes and validate structure.
    ExportGltf {
        #[arg(long)]
        level: Option<String>,
        #[arg(long, default_value = "runs/gltf")]
        out: PathBuf,
    },
    /// Run multi-seed blind-play level variants and accessibility assist checks (G04).
    BlindPlay {
        #[arg(long, default_value_t = 5)]
        seeds: usize,
        #[arg(long, default_value = "runs/blind_play")]
        out: PathBuf,
    },
    /// Benchmark dense skyline rendering across predeclared hardware presets (G06).
    Bench {
        #[arg(long, default_value_t = 6)]
        frames: usize,
        #[arg(long, default_value = "runs/bench")]
        out: PathBuf,
    },
    /// Independently replay and verify a saved .replay.json artifact.
    Replay {
        #[arg(long)]
        bundle: PathBuf,
    },
    /// Verify play-in-place and reference solution for an authored level.
    EditVerify {
        #[arg(long, default_value = "ch01_01")]
        level: String,
    },
    /// Serve the interactive WebGL2 3D game, replay viewer, journal, and editor.
    Serve {
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
        #[arg(long, default_value_t = 8788)]
        port: u16,
        #[arg(long, default_value = "web")]
        web_root: PathBuf,
    },
    /// Run full release preparation (acceptance + verify + stage distributable journal & captures).
    Release {
        #[arg(long, default_value = "dist_pkg")]
        out: PathBuf,
    },
    /// Export optical field cards, A/B assist validation study, envelopes, and gauntlet contracts.
    Dossiers {
        #[arg(long, default_value = "runs/dossiers")]
        out: PathBuf,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let catalog = CampaignCatalog::load_default();
    let cfg = PulsePhysicsConfig::default();
    let settings = ScopeSettings::default();

    match cli.command {
        Commands::Bootstrap => {
            println!("Parallax Range bootstrap check:");
            println!("  Campaign levels authored: {}", catalog.stages.len());
            println!("  Physics config version:   {}", cfg.version);
            println!("  Web UI directory exists:  {}", PathBuf::from("web/index.html").exists());
            Ok(())
        }
        Commands::Doctor => {
            let covered = catalog.audit_catalog().map_err(|e| anyhow::anyhow!(e))?;
            let layout = audit_layout_uniqueness(&catalog);
            let cov = audit_campaign_coverage(&catalog);
            println!("Campaign levels: {}/36", catalog.stages.len());
            println!("Distinct mechanics covered: {} ({:?})", covered.len(), cov.mechanics.len());
            println!("Layout uniqueness: {} (min separation {:.2} U)", layout.all_unique, layout.minimum_centroid_separation_u);
            for s in &catalog.stages {
                let (glb, _) = export_level_glb(&s.level);
                validate_glb_bytes(&glb)?;
            }
            println!("All 36 Khronos .glb exports validated cleanly.");
            if let Ok(summary) = tui_summary::build_full_campaign_diagnostic_summary(&catalog) {
                println!("\n{summary}");
            }
            Ok(())
        }
        Commands::Demo { out } => {
            fs::create_dir_all(&out)?;
            let stage = catalog.find("ch06_06").context("missing ch06_06")?;
            let inputs = synthesize_reference_inputs(&stage.level, &stage.plan, &cfg, &settings);
            let exact = record_replay_bundle(stage.level.clone(), cfg.clone(), settings.clone(), inputs)?;
            let rep_exact = verify_replay_bundle(&exact)?;
            let (mistimed, et, mt) = build_one_tick_mistimed_variant(&exact, 2, 1)?;
            let _ = verify_replay_bundle(&mistimed)?;
            let cmp = compare_exact_and_mistimed(&exact, &mistimed, 2, et, mt);

            fs::write(out.join("finale_exact_replay.json"), serde_json::to_vec_pretty(&exact)?)?;
            fs::write(out.join("finale_mistimed_1tick_replay.json"), serde_json::to_vec_pretty(&mistimed)?)?;
            fs::write(out.join("finale_comparison.json"), serde_json::to_vec_pretty(&cmp)?)?;

            // Render exact and mistimed frames + practice lane sample.
            let mut w_exact = SimulationWorld::new(stage.level.clone(), cfg.clone(), settings.clone())?;
            for f in &exact.inputs {
                w_exact.step_tick(f);
            }
            let (fb_exact, _) = render_world_frame(&w_exact, 960, 540)?;
            fb_exact.write_png(&out.join("finale_exact.png"))?;

            let mut w_mis = SimulationWorld::new(stage.level.clone(), cfg.clone(), settings.clone())?;
            for f in &mistimed.inputs {
                w_mis.step_tick(f);
            }
            let (fb_mis, _) = render_world_frame(&w_mis, 960, 540)?;
            fb_mis.write_png(&out.join("finale_mistimed.png"))?;

            let prac = generate_practice_lane(20261221, PracticeKind::ReflectorBounceLane);
            fs::write(out.join("practice_sample.json"), serde_json::to_vec_pretty(&prac.level)?)?;

            println!(
                "Demo complete -> {}: ch06_06 exact completed={} (score {}, tick {:?}), +1T mistimed completed={} (distinct={})",
                out.display(),
                rep_exact.completed,
                rep_exact.total_score,
                rep_exact.completion_tick,
                mistimed.claimed_completed,
                cmp.valid_distinct_outcomes
            );
            Ok(())
        }
        Commands::Test => {
            catalog.audit_catalog().map_err(|e| anyhow::anyhow!(e))?;
            let oracle = run_oracle_property_suite(&catalog);
            if !oracle.all_passed {
                bail!("oracle property suite failed: {:?}", oracle);
            }
            println!("Oracle property suite passed ({} cases, max err {:.4} U)", oracle.cases_checked, oracle.max_endpoint_error_u);
            Ok(())
        }
        Commands::Acceptance { out } => {
            let summary = run_acceptance_campaign(&out).map_err(|e| anyhow::anyhow!(e))?;
            for g in &summary.gates {
                println!("[{}] {}: {}", if g.passed { "PASS" } else { "FAIL" }, g.gate_id, g.summary);
            }
            if !summary.all_gates_passed {
                bail!("one or more acceptance gates failed");
            }
            Ok(())
        }
        Commands::Verify {
            bundle,
            run_negative_controls: run_nc,
            out,
        } => {
            let rep = verify_acceptance_bundle(&bundle, run_nc).map_err(|e| anyhow::anyhow!(e))?;
            if let Some(out_path) = out {
                if let Some(p) = out_path.parent() {
                    fs::create_dir_all(p)?;
                }
                fs::write(&out_path, serde_json::to_vec_pretty(&rep)?)?;
            }
            println!(
                "Verified bundle '{}': hashes_ok={}, replays={}/36, finale_1tick_ok={}, neg_controls_ok={}, all_verified={}",
                rep.bundle_dir,
                rep.manifest_hashes_ok,
                rep.replays_reverified,
                rep.finale_exact_and_mistimed_ok,
                rep.negative_controls_ok,
                rep.all_verified
            );
            if !rep.all_verified {
                bail!("verification failed: {:?}", rep.errors);
            }
            Ok(())
        }
        Commands::NegControls { replay, out } => {
            let bytes = fs::read(&replay)?;
            let bundle: ReplayBundle = serde_json::from_slice(&bytes)?;
            let rep = run_negative_controls(&bundle);
            if let Some(p) = out {
                fs::write(p, serde_json::to_vec_pretty(&rep)?)?;
            }
            println!("Negative controls rejected: {}/{}", rep.controls.iter().filter(|c| c.rejected_as_expected).count(), rep.total_controls);
            if !rep.all_rejected {
                bail!("not all negative controls rejected");
            }
            Ok(())
        }
        Commands::Render {
            level,
            all_chapters,
            width,
            height,
            out,
        } => {
            fs::create_dir_all(&out)?;
            let targets: Vec<_> = if let Some(id) = level {
                vec![catalog.find(&id).context("unknown level")?.clone()]
            } else if all_chapters {
                catalog
                    .stages
                    .iter()
                    .filter(|s| s.level.difficulty.index_in_chapter == 1 || s.level.id == "ch06_06")
                    .cloned()
                    .collect()
            } else {
                vec![catalog.stages[0].clone()]
            };
            for s in targets {
                let inputs = synthesize_reference_inputs(&s.level, &s.plan, &cfg, &settings);
                let mut world = SimulationWorld::new(s.level.clone(), cfg.clone(), settings.clone())?;
                for f in &inputs {
                    world.step_tick(f);
                }
                let (fb, stats) = render_world_frame(&world, width, height)?;
                let png_path = out.join(format!("{}.png", s.level.id));
                fb.write_png(&png_path)?;
                println!("Rendered {} ({} tris, {} px)", png_path.display(), stats.triangles_submitted, stats.pixels_shaded);
            }
            Ok(())
        }
        Commands::ExportGltf { level, out } => {
            fs::create_dir_all(&out)?;
            let stages: Vec<_> = match level {
                Some(id) => vec![catalog.find(&id).context("unknown level")?.clone()],
                None => catalog.stages.clone(),
            };
            for s in stages {
                let (glb, stats) = export_level_glb(&s.level);
                validate_glb_bytes(&glb)?;
                fs::write(out.join(format!("{}.glb", s.level.id)), &glb)?;
                let json = export_level_gltf_json(&s.level);
                fs::write(out.join(format!("{}.gltf", s.level.id)), json)?;
                println!("Exported {}.glb ({} bytes, {} tris)", s.level.id, stats.glb_byte_len, stats.total_triangles);
            }
            Ok(())
        }
        Commands::BlindPlay { seeds, out } => {
            fs::create_dir_all(&out)?;
            let suite = run_blind_play_suite(&catalog, seeds, None);
            let a11y = run_accessibility_validation(&catalog);
            fs::write(out.join("blind_play_report.json"), serde_json::to_vec_pretty(&suite)?)?;
            fs::write(out.join("accessibility_report.json"), serde_json::to_vec_pretty(&a11y)?)?;
            print!("{}", formatters::format_blindplay_ascii_table(&suite, &a11y));
            Ok(())
        }
        Commands::Bench { frames, out } => {
            fs::create_dir_all(&out)?;
            let finale = &catalog.find("ch06_06").context("missing ch06_06")?.level;
            let report = run_skyline_render_benchmark(finale, frames)?;
            fs::write(out.join("render_benchmark.json"), serde_json::to_vec_pretty(&report)?)?;
            print!("{}", formatters::format_bench_ascii_table(&report));
            Ok(())
        }
        Commands::Replay { bundle } => {
            let bytes = fs::read(&bundle)?;
            let b: ReplayBundle = serde_json::from_slice(&bytes)?;
            let rep = verify_replay_bundle(&b)?;
            println!("{}", serde_json::to_string_pretty(&rep)?);
            Ok(())
        }
        Commands::EditVerify { level } => {
            let s = catalog.find(&level).context("unknown level")?.clone();
            let sess = EditorSession::new(s.level, s.plan);
            let rep = sess.verify_play_in_place();
            println!("{}", serde_json::to_string_pretty(&rep)?);
            if !rep.valid_geometry || !rep.completed {
                bail!("play-in-place verification failed");
            }
            Ok(())
        }
        Commands::Serve {
            host,
            port,
            web_root,
        } => {
            serve_app(&host, port, web_root)
                .await
                .map_err(|e| anyhow::anyhow!(e))?;
            Ok(())
        }
        Commands::Release { out } => {
            let acc_dir = out.join("acceptance");
            let summary = run_acceptance_campaign(&acc_dir).map_err(|e| anyhow::anyhow!(e))?;
            let ver = verify_acceptance_bundle(&acc_dir, true).map_err(|e| anyhow::anyhow!(e))?;
            fs::write(out.join("verification_summary.json"), serde_json::to_vec_pretty(&ver)?)?;
            println!("{}", formatters::format_acceptance_compact(&summary));
            println!("{}", formatters::format_verification_summary(&ver));
            if !summary.all_gates_passed || !ver.all_verified {
                bail!("release gate failed");
            }
            println!("Release bundle verified at {}", out.display());
            Ok(())
        }
        Commands::Dossiers { out } => {
            dossier_cmd::export_campaign_dossiers(&catalog, &out)?;
            println!("Exported tactical field cards and assist study dossiers to {}", out.display());
            Ok(())
        }
    }
}
