import { computeReticleHorizonContrast } from "./a11y_panel.js";
import { PulseAudioEngine } from "./audio.js";
import { drawObjectiveDagCanvas } from "./dag_canvas.js";
import { formatEditorLevelSummary } from "./editor_ui.js";
import { InputController } from "./input.js";
import { fetchStageInspectorReport, formatInspectorBundleText } from "./inspector_panel.js";
import { drawCityDeckRadar } from "./minimap_radar.js";
import { runPracticeDiagnosticCard } from "./practice_lab.js";
import { CityViewport3D } from "./renderer3d.js";
import { formatReplaySummaryText } from "./replay_inspector.js";
import { applyScopeHardwarePreset } from "./scope_presets.js";
import { TelemetrySparklineHistory, drawPulseElevationMiniPlot } from "./telemetry_charts.js";
import { drawCausalTimelineStrip } from "./timeline_editor.js";
import type {
  CampaignSummaryItem,
  LevelManifest,
  PlayJournalEntry,
  ScopeSettings,
  WorldSnapshot,
} from "./types.js";

async function apiJson<T>(url: string, init?: RequestInit): Promise<T> {
  const res = await fetch(url, {
    headers: { "Content-Type": "application/json" },
    ...init,
  });
  if (!res.ok) {
    throw new Error(`HTTP ${res.status}: ${await res.text()}`);
  }
  return (await res.json()) as T;
}

class ParallaxRangeApp {
  private viewport: CityViewport3D;
  private input: InputController;
  private audio = new PulseAudioEngine();
  private telemetry = new TelemetrySparklineHistory();

  private activeLevel: LevelManifest | null = null;
  private snapshot: WorldSnapshot | null = null;
  private replayMode = false;
  private replayMistimed = false;
  private showReplayOverlay = true;
  private prevPulseCount = 0;
  private prevHitCount = 0;

  private campaignListEl = document.getElementById("campaign-list")!;
  private dagListEl = document.getElementById("dag-list")!;
  private journalListEl = document.getElementById("journal-list")!;
  private replayInfoEl = document.getElementById("replay-info")!;
  private editorOutputEl = document.getElementById("editor-output")!;
  private replayScrubber = document.getElementById("replay-scrubber") as HTMLInputElement;

  constructor() {
    const glCanvas = document.getElementById("viewport-gl") as HTMLCanvasElement;
    const hudCanvas = document.getElementById("viewport-hud") as HTMLCanvasElement;
    const wrap = document.getElementById("viewport-wrap")!;

    this.viewport = new CityViewport3D(glCanvas, hudCanvas);
    this.input = new InputController(wrap);

    const resize = () => {
      const rect = wrap.getBoundingClientRect();
      this.viewport.resize(Math.max(320, Math.floor(rect.width)), Math.max(240, Math.floor(rect.height)));
    };
    window.addEventListener("resize", resize);
    resize();

    this.bindUi();
    void this.init();
  }

  private async init(): Promise<void> {
    await this.refreshCampaignAndJournal();
    await this.startLevel("ch01_01");
    this.loop();
  }

  private async refreshCampaignAndJournal(): Promise<void> {
    const items = await apiJson<CampaignSummaryItem[]>("/api/campaign");
    this.campaignListEl.innerHTML = "";
    for (const item of items) {
      const btn = document.createElement("button");
      btn.className = `stage-btn ${item.completed ? "done" : ""} ${item.unlocked ? "" : "locked"}`;
      btn.textContent = `C${item.chapter}.${item.index_in_chapter} ${item.title}${item.best_score ? ` [${item.best_score}]` : ""}`;
      btn.onclick = () => void this.startLevel(item.id);
      this.campaignListEl.appendChild(btn);
    }

    const journal = await apiJson<{ entries: PlayJournalEntry[] }>("/api/journal");
    this.journalListEl.innerHTML = journal.entries
      .slice(0, 36)
      .map(
        (e) =>
          `<div class="journal-card"><strong>${e.level_id}: ${e.title}</strong> (Par ${e.par_shots}s/${e.par_ticks}T)<br/><span>${e.field_note}</span></div>`
      )
      .join("");
  }

  public async startLevel(levelId: string): Promise<void> {
    this.replayMode = false;
    const resp = await apiJson<{ level: LevelManifest; snapshot: WorldSnapshot }>("/api/session/start", {
      method: "POST",
      body: JSON.stringify({ level_id: levelId }),
    });
    this.activeLevel = resp.level;
    this.snapshot = resp.snapshot;
    this.prevPulseCount = resp.snapshot.pulse_overlays.length;
    this.prevHitCount = resp.snapshot.shots_hit;
    this.telemetry.clear();
    this.telemetry.pushSnapshot(resp.snapshot);
    this.viewport.flythrough.configureDefaultOrbit(
      { x: 0, y: 3, z: -18 },
      46
    );
    this.syncSettingsControls(resp.snapshot.settings);
    this.renderDag();
  }

  public async startPractice(kind: string): Promise<void> {
    this.replayMode = false;
    const resp = await apiJson<{ level: LevelManifest; snapshot: WorldSnapshot }>("/api/session/start", {
      method: "POST",
      body: JSON.stringify({ practice_kind: kind, seed: Date.now() % 100000 }),
    });
    this.activeLevel = resp.level;
    this.snapshot = resp.snapshot;
    this.renderDag();
  }

  private renderDag(): void {
    if (!this.activeLevel || !this.snapshot) return;
    const dagCanvas = document.getElementById("dag-canvas") as HTMLCanvasElement | null;
    if (dagCanvas) {
      drawObjectiveDagCanvas(dagCanvas, this.activeLevel, this.snapshot);
    }
    this.dagListEl.innerHTML = this.activeLevel.objective_dag.nodes
      .map((n) => {
        const st = this.snapshot?.objective_statuses[n.id] ?? "Locked";
        return `<div class="dag-node dag-${st.toLowerCase()}"><strong>${n.id}</strong> [${st}] - ${n.label}</div>`;
      })
      .join("");
    const telCanvas = document.getElementById("telemetry-canvas") as HTMLCanvasElement | null;
    if (telCanvas) {
      this.telemetry.pushSnapshot(this.snapshot);
      this.telemetry.drawChart(telCanvas);
    }
    const replayPlot = document.getElementById("replay-plot-canvas") as HTMLCanvasElement | null;
    if (replayPlot) {
      drawPulseElevationMiniPlot(replayPlot, this.snapshot.pulse_overlays);
    }
    const causalCanvas = document.getElementById("replay-causal-canvas") as HTMLCanvasElement | null;
    if (causalCanvas) {
      drawCausalTimelineStrip(causalCanvas, this.snapshot, Number(this.replayScrubber.max) || 300);
    }
    const radarCanvas = document.getElementById("radar-canvas") as HTMLCanvasElement | null;
    if (radarCanvas) {
      drawCityDeckRadar(radarCanvas, this.activeLevel, this.snapshot);
    }
    const a11yEl = document.getElementById("a11y-contrast-info");
    if (a11yEl) {
      a11yEl.textContent = computeReticleHorizonContrast(this.activeLevel, this.snapshot.settings).summaryText;
    }
  }

  private syncSettingsControls(s: ScopeSettings): void {
    (document.getElementById("set-aim-sens") as HTMLInputElement).value = String(s.aim_sensitivity);
    (document.getElementById("set-pad-sens") as HTMLInputElement).value = String(s.controller_sensitivity);
    (document.getElementById("set-dof-focal") as HTMLInputElement).value = String(s.dof_focal_distance_u);
    (document.getElementById("set-dof-ap") as HTMLInputElement).value = String(s.dof_aperture);
    (document.getElementById("set-reduced-shake") as HTMLInputElement).checked = s.reduced_shake;
    (document.getElementById("set-spectacle") as HTMLInputElement).checked = s.spectacle_effects;
    (document.getElementById("set-hc-reticle") as HTMLInputElement).checked = s.high_contrast_reticle;
    (document.getElementById("set-aim-assist") as HTMLInputElement).checked = s.aim_assist_snap;
    (document.getElementById("set-ext-win") as HTMLInputElement).checked = s.extended_window_assist;
  }

  private async pushSettingsFromUi(): Promise<void> {
    if (!this.snapshot) return;
    const s: ScopeSettings = {
      ...this.snapshot.settings,
      aim_sensitivity: Number((document.getElementById("set-aim-sens") as HTMLInputElement).value),
      controller_sensitivity: Number((document.getElementById("set-pad-sens") as HTMLInputElement).value),
      dof_focal_distance_u: Number((document.getElementById("set-dof-focal") as HTMLInputElement).value),
      dof_aperture: Number((document.getElementById("set-dof-ap") as HTMLInputElement).value),
      reduced_shake: (document.getElementById("set-reduced-shake") as HTMLInputElement).checked,
      spectacle_effects: (document.getElementById("set-spectacle") as HTMLInputElement).checked,
      high_contrast_reticle: (document.getElementById("set-hc-reticle") as HTMLInputElement).checked,
      aim_assist_snap: (document.getElementById("set-aim-assist") as HTMLInputElement).checked,
      extended_window_assist: (document.getElementById("set-ext-win") as HTMLInputElement).checked,
    };
    this.snapshot = await apiJson<WorldSnapshot>("/api/session/settings", {
      method: "POST",
      body: JSON.stringify(s),
    });
  }

  private bindUi(): void {
    document.querySelectorAll<HTMLButtonElement>(".tab-btn").forEach((btn) => {
      btn.onclick = () => {
        document.querySelectorAll(".tab-btn").forEach((b) => b.classList.remove("active"));
        document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
        btn.classList.add("active");
        document.getElementById(btn.dataset.tab!)?.classList.add("active");
      };
    });

    for (const id of [
      "set-aim-sens",
      "set-pad-sens",
      "set-dof-focal",
      "set-dof-ap",
      "set-reduced-shake",
      "set-spectacle",
      "set-hc-reticle",
      "set-aim-assist",
      "set-ext-win",
    ]) {
      document.getElementById(id)?.addEventListener("change", () => void this.pushSettingsFromUi());
    }

    document.getElementById("btn-fire")!.onclick = () => this.input.triggerFire();
    document.getElementById("btn-mute")!.onclick = (e) => {
      this.audio.muted = !this.audio.muted;
      (e.target as HTMLButtonElement).textContent = this.audio.muted ? "Unmute Audio" : "Mute Audio";
    };

    document.getElementById("btn-practice-wind")!.onclick = () => void this.startPractice("WindDriftLane");
    document.getElementById("btn-practice-refl")!.onclick = () => void this.startPractice("ReflectorBounceLane");
    document.getElementById("btn-flythrough")!.onclick = (e) => {
      this.viewport.flythrough.active = !this.viewport.flythrough.active;
      (e.target as HTMLButtonElement).textContent = this.viewport.flythrough.active
        ? "Stop Orbit"
        : "Orbit Camera";
    };

    document.getElementById("btn-load-finale-replay")!.onclick = async () => {
      const resp = await apiJson<{
        level: LevelManifest;
        total_ticks: number;
        bundle_sha256: string;
        mistimed_comparison: {
          exact_completed: boolean;
          mistimed_completed: boolean;
          exact_fire_tick: number;
          mistimed_fire_tick: number;
          valid_distinct_outcomes: boolean;
        };
      }>("/api/replay/load", {
        method: "POST",
        body: JSON.stringify({ level_id: "ch06_06", with_mistimed: true }),
      });
      this.activeLevel = resp.level;
      this.replayMode = true;
      this.replayMistimed = false;
      this.replayScrubber.max = String(resp.total_ticks);
      this.replayScrubber.value = String(resp.total_ticks);
      const c = resp.mistimed_comparison;
      this.replayInfoEl.textContent = `Finale Replay Loaded (${resp.total_ticks} ticks). Exact @ tick ${c.exact_fire_tick}: completed=${c.exact_completed} | +1 Tick @ ${c.mistimed_fire_tick}: completed=${c.mistimed_completed} | Distinct=${c.valid_distinct_outcomes}`;
      this.snapshot = await apiJson<WorldSnapshot>("/api/replay/seek", {
        method: "POST",
        body: JSON.stringify({ tick: resp.total_ticks, use_mistimed: false }),
      });
      this.renderDag();
    };

    document.getElementById("btn-toggle-mistimed")!.onclick = async () => {
      this.replayMistimed = !this.replayMistimed;
      const tick = Number(this.replayScrubber.value);
      this.snapshot = await apiJson<WorldSnapshot>("/api/replay/seek", {
        method: "POST",
        body: JSON.stringify({ tick, use_mistimed: this.replayMistimed }),
      });
      if (this.snapshot) {
        this.replayInfoEl.textContent = formatReplaySummaryText(this.snapshot, this.replayMistimed);
      }
      this.renderDag();
    };

    this.replayScrubber.oninput = async () => {
      if (!this.replayMode) return;
      const tick = Number(this.replayScrubber.value);
      this.snapshot = await apiJson<WorldSnapshot>("/api/replay/seek", {
        method: "POST",
        body: JSON.stringify({ tick, use_mistimed: this.replayMistimed }),
      });
      this.renderDag();
    };

    document.getElementById("btn-editor-load")!.onclick = async () => {
      const id = this.activeLevel?.id ?? "ch01_01";
      const res = await apiJson<{ level: LevelManifest }>("/api/editor/load", {
        method: "POST",
        body: JSON.stringify({ level_id: id }),
      });
      this.editorOutputEl.textContent = formatEditorLevelSummary(res.level);
    };

    document.getElementById("btn-editor-verify")!.onclick = async () => {
      const rep = await apiJson<Record<string, unknown>>("/api/editor/verify", {
        method: "POST",
        body: "{}",
      });
      this.editorOutputEl.textContent = JSON.stringify(rep, null, 2);
    };

    document.getElementById("btn-editor-undo")!.onclick = async () => {
      await apiJson("/api/editor/undo", { method: "POST", body: "{}" });
      this.editorOutputEl.textContent = "Undid last editor mutation.";
    };

    document.getElementById("btn-editor-inspect")?.addEventListener("click", async () => {
      const id = this.activeLevel?.id ?? "ch01_01";
      const report = await fetchStageInspectorReport(id);
      this.editorOutputEl.textContent = formatInspectorBundleText(report);
    });

    document.getElementById("btn-practice-diag")?.addEventListener("click", async () => {
      this.editorOutputEl.textContent = await runPracticeDiagnosticCard("t2", 65, 6);
    });

    document.getElementById("btn-toggle-gizmos")?.addEventListener("click", () => {
      this.viewport.showGizmos = !this.viewport.showGizmos;
      this.editorOutputEl.textContent = `Sightline gizmos: ${this.viewport.showGizmos ? "ON" : "OFF"}`;
    });

    document.getElementById("btn-preset-accessible")?.addEventListener("click", async () => {
      if (!this.snapshot) return;
      const updated = applyScopeHardwarePreset(this.snapshot.settings, "accessible_clear");
      this.snapshot = await apiJson<WorldSnapshot>("/api/session/settings", {
        method: "POST",
        body: JSON.stringify(updated),
      });
      this.syncSettingsControls(this.snapshot.settings);
      this.renderDag();
    });

    document.getElementById("btn-export-journal-csv")?.addEventListener("click", () => {
      window.open("/api/inspector/journal.csv", "_blank");
    });

    document.getElementById("btn-export-glb")!.onclick = () => {
      const id = this.activeLevel?.id ?? "ch01_01";
      window.open(`/api/gltf/${encodeURIComponent(id)}`, "_blank");
    };
  }

  private async stepSimulationTick(): Promise<void> {
    if (!this.snapshot || !this.activeLevel || this.replayMode) return;
    const frame = this.input.pollFrame(this.snapshot.tick, this.snapshot.settings);
    if (frame.cycle_zoom) this.audio.playZoomClick();

    const next = await apiJson<WorldSnapshot>("/api/session/step", {
      method: "POST",
      body: JSON.stringify({ frames: [frame] }),
    });
    if (next.pulse_overlays.length > this.prevPulseCount) {
      this.audio.playFire();
    }
    if (next.shots_hit > this.prevHitCount) {
      this.audio.playTargetHit();
      const hitTarget = next.target_poses.find((t) => t.activated);
      if (hitTarget) {
        this.viewport.particles.spawnBurst(hitTarget.position, [0.25, 0.96, 0.56], 10, next.settings.reduced_shake);
      }
    }
    for (const ev of next.recent_events) {
      if (ev.tick === next.tick - 1) {
        if (ev.kind === "PulseReflected") this.audio.playReflect();
        if (ev.kind === "TargetRejected") this.audio.playReject();
      }
    }
    this.prevPulseCount = next.pulse_overlays.length;
    this.prevHitCount = next.shots_hit;
    this.snapshot = next;
    this.renderDag();
    if (next.completed) {
      void this.refreshCampaignAndJournal();
    }
  }

  private loop = (): void => {
    if (this.activeLevel && this.snapshot) {
      this.viewport.render(this.activeLevel, this.snapshot, this.showReplayOverlay || this.replayMode);
    }
    void this.stepSimulationTick().finally(() => {
      window.setTimeout(() => requestAnimationFrame(this.loop), 16);
    });
  };
}

new ParallaxRangeApp();
