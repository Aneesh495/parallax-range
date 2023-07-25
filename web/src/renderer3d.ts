import { drawTacticalBallisticOverlay } from "./ballistics_hud.js";
import { CameraFlythroughController } from "./camera_flythrough.js";
import { drawEditorSightlineGizmos } from "./editor_gizmos.js";
import {
  directionFromYawPitch,
  mat4FromTrs,
  mat4LookAt,
  mat4Mul,
  mat4Perspective,
  projectToScreen,
} from "./math3d.js";
import { createOctahedronMesh, createSphereMesh, type MeshBuffers } from "./meshes.js";
import { ParticlePool } from "./particles.js";
import { drawAtmosphericScopeHorizon } from "./skybox.js";
import type { LevelManifest, Vec3, WorldSnapshot, ZoomStep } from "./types.js";
import { SecondaryWebGlPasses } from "./webgl_passes.js";

const VERT_SRC = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec3 a_norm;
uniform mat4 u_vp;
uniform mat4 u_model;
out vec3 v_world_pos;
out vec3 v_norm;
void main() {
  vec4 wp = u_model * vec4(a_pos, 1.0);
  v_world_pos = wp.xyz;
  v_norm = mat3(u_model) * a_norm;
  gl_Position = u_vp * wp;
}`;

const FRAG_SRC = `#version 300 es
precision highp float;
in vec3 v_world_pos;
in vec3 v_norm;
uniform vec4 u_color;
uniform vec3 u_cam_pos;
uniform vec3 u_fog_color;
uniform float u_fog_density;
uniform float u_dof_focal;
uniform float u_dof_aperture;
out vec4 frag_color;
void main() {
  vec3 n = normalize(v_norm);
  vec3 sun = normalize(vec3(0.45, 0.82, 0.35));
  float diff = max(abs(dot(n, sun)), 0.18);
  vec3 lit = u_color.rgb * (0.34 + 0.66 * diff);
  float dist = length(v_world_pos - u_cam_pos);
  float fog = clamp(1.0 - exp(-dist * u_fog_density), 0.0, 0.88);
  // Subtle depth-of-field edge desaturation cue outside focal plane.
  float blur_cue = clamp(abs(dist - u_dof_focal) / max(u_dof_focal, 2.0) * u_dof_aperture * 0.28, 0.0, 0.25);
  vec3 mixed = mix(lit, u_fog_color, clamp(fog + blur_cue, 0.0, 0.92));
  frag_color = vec4(mixed, u_color.a);
}`;

function zoomFovDeg(z: ZoomStep): number {
  switch (z) {
    case "X1":
      return 68.0;
    case "X2_5":
      return 32.0;
    case "X6":
      return 14.0;
    case "X12":
      return 7.5;
  }
}

export class CityViewport3D {
  private gl: WebGL2RenderingContext;
  private hud: CanvasRenderingContext2D;
  private prog: WebGLProgram;
  private boxVao: WebGLVertexArrayObject;
  private boxCount = 36;
  private sphereMesh: MeshBuffers;
  private octMesh: MeshBuffers;
  public particles = new ParticlePool();
  public flythrough = new CameraFlythroughController();
  public showGizmos = false;
  private glPasses: SecondaryWebGlPasses;

  private uVp: WebGLUniformLocation;
  private uModel: WebGLUniformLocation;
  private uColor: WebGLUniformLocation;
  private uCamPos: WebGLUniformLocation;
  private uFogColor: WebGLUniformLocation;
  private uFogDensity: WebGLUniformLocation;
  private uDofFocal: WebGLUniformLocation;
  private uDofAperture: WebGLUniformLocation;

  constructor(private glCanvas: HTMLCanvasElement, private hudCanvas: HTMLCanvasElement) {
    const gl = glCanvas.getContext("webgl2", { antialias: true, alpha: false });
    if (!gl) {
      throw new Error("WebGL2 is unavailable in this browser");
    }
    const hud = hudCanvas.getContext("2d");
    if (!hud) {
      throw new Error("2D HUD canvas context unavailable");
    }
    this.gl = gl;
    this.hud = hud;
    this.prog = this.createProgram(VERT_SRC, FRAG_SRC);

    this.uVp = gl.getUniformLocation(this.prog, "u_vp")!;
    this.uModel = gl.getUniformLocation(this.prog, "u_model")!;
    this.uColor = gl.getUniformLocation(this.prog, "u_color")!;
    this.uCamPos = gl.getUniformLocation(this.prog, "u_cam_pos")!;
    this.uFogColor = gl.getUniformLocation(this.prog, "u_fog_color")!;
    this.uFogDensity = gl.getUniformLocation(this.prog, "u_fog_density")!;
    this.uDofFocal = gl.getUniformLocation(this.prog, "u_dof_focal")!;
    this.uDofAperture = gl.getUniformLocation(this.prog, "u_dof_aperture")!;

    this.boxVao = this.createUnitBoxVao();
    this.sphereMesh = createSphereMesh(gl, 8, 12);
    this.octMesh = createOctahedronMesh(gl);
    this.glPasses = new SecondaryWebGlPasses(gl);
  }

  private createProgram(vsSrc: string, fsSrc: string): WebGLProgram {
    const gl = this.gl;
    const vs = this.compileShader(gl.VERTEX_SHADER, vsSrc);
    const fs = this.compileShader(gl.FRAGMENT_SHADER, fsSrc);
    const prog = gl.createProgram()!;
    gl.attachShader(prog, vs);
    gl.attachShader(prog, fs);
    gl.linkProgram(prog);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
      throw new Error(gl.getProgramInfoLog(prog) ?? "shader link error");
    }
    return prog;
  }

  private compileShader(type: number, src: string): WebGLShader {
    const gl = this.gl;
    const sh = gl.createShader(type)!;
    gl.shaderSource(sh, src);
    gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) {
      throw new Error(gl.getShaderInfoLog(sh) ?? "shader compile error");
    }
    return sh;
  }

  private createUnitBoxVao(): WebGLVertexArrayObject {
    const gl = this.gl;
    // 6 faces * 4 vertices * (pos3 + norm3)
    const faces: [number[], number[][]][] = [
      [[0, 0, 1], [[-1, -1, 1], [1, -1, 1], [1, 1, 1], [-1, 1, 1]]],
      [[0, 0, -1], [[1, -1, -1], [-1, -1, -1], [-1, 1, -1], [1, 1, -1]]],
      [[1, 0, 0], [[1, -1, 1], [1, -1, -1], [1, 1, -1], [1, 1, 1]]],
      [[-1, 0, 0], [[-1, -1, -1], [-1, -1, 1], [-1, 1, 1], [-1, 1, -1]]],
      [[0, 1, 0], [[-1, 1, 1], [1, 1, 1], [1, 1, -1], [-1, 1, -1]]],
      [[0, -1, 0], [[-1, -1, -1], [1, -1, -1], [1, -1, 1], [-1, -1, 1]]],
    ];
    const verts: number[] = [];
    const idx: number[] = [];
    faces.forEach(([n, pts], fi) => {
      const base = fi * 4;
      for (const p of pts) {
        verts.push(p[0], p[1], p[2], n[0], n[1], n[2]);
      }
      idx.push(base, base + 1, base + 2, base, base + 2, base + 3);
    });

    const vao = gl.createVertexArray()!;
    gl.bindVertexArray(vao);

    const vbo = gl.createBuffer()!;
    gl.bindBuffer(gl.ARRAY_BUFFER, vbo);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(verts), gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, 12);

    const ebo = gl.createBuffer()!;
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ebo);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(idx), gl.STATIC_DRAW);

    gl.bindVertexArray(null);
    return vao;
  }

  public resize(width: number, height: number): void {
    this.glCanvas.width = width;
    this.glCanvas.height = height;
    this.hudCanvas.width = width;
    this.hudCanvas.height = height;
    this.gl.viewport(0, 0, width, height);
  }

  public render(level: LevelManifest, snap: WorldSnapshot, showReplayOverlay: boolean): void {
    const gl = this.gl;
    const w = this.glCanvas.width;
    const h = this.glCanvas.height;

    const sky = level.weather.sky_horizon_rgb;
    gl.clearColor(sky[0] * 0.72, sky[1] * 0.72, sky[2] * 0.80, 1.0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.enable(gl.DEPTH_TEST);
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.SRC_ALPHA, gl.ONE_MINUS_SRC_ALPHA);

    let eye: Vec3 = {
      x: snap.player_position.x,
      y: snap.player_position.y + 1.65,
      z: snap.player_position.z,
    };
    let effYaw = snap.player_yaw + snap.sway_offset[0];
    let effPitch = snap.player_pitch + snap.sway_offset[1];
    let fovDeg = zoomFovDeg(snap.settings.zoom);
    const orbitPose = this.flythrough.advance(1);
    if (orbitPose) {
      eye = orbitPose.position;
      effYaw = orbitPose.yawRad;
      effPitch = orbitPose.pitchRad;
      fovDeg = orbitPose.fovDeg;
    }
    const lookDir = directionFromYawPitch(effYaw, effPitch);
    const lookAt: Vec3 = {
      x: eye.x + lookDir.x * 20,
      y: eye.y + lookDir.y * 20,
      z: eye.z + lookDir.z * 20,
    };
    const fovRad = (fovDeg * Math.PI) / 180;
    const vp = mat4Mul(
      mat4Perspective(fovRad, w / Math.max(h, 1), 0.2, 420.0),
      mat4LookAt(eye, lookAt)
    );

    this.glPasses.renderSkyDome(level, effPitch);

    gl.useProgram(this.prog);
    gl.bindVertexArray(this.boxVao);
    gl.uniformMatrix4fv(this.uVp, false, vp);
    gl.uniform3f(this.uCamPos, eye.x, eye.y, eye.z);
    gl.uniform3f(
      this.uFogColor,
      level.weather.fog_color_rgb[0],
      level.weather.fog_color_rgb[1],
      level.weather.fog_color_rgb[2]
    );
    gl.uniform1f(this.uFogDensity, level.weather.mist_density);
    gl.uniform1f(this.uDofFocal, snap.settings.dof_focal_distance_u);
    gl.uniform1f(this.uDofAperture, snap.settings.dof_aperture);

    const idQ = { x: 0, y: 0, z: 0, w: 1 };
    const drawBox = (
      center: Vec3,
      rot: typeof idQ,
      half: Vec3,
      rgba: [number, number, number, number]
    ) => {
      const m = mat4FromTrs(center, rot, half);
      gl.uniformMatrix4fv(this.uModel, false, m);
      gl.uniform4f(this.uColor, rgba[0], rgba[1], rgba[2], rgba[3]);
      gl.drawElements(gl.TRIANGLES, this.boxCount, gl.UNSIGNED_SHORT, 0);
    };

    // Skyline props.
    for (const p of level.skyline_props) {
      drawBox(
        p.position,
        p.rotation,
        { x: p.scale.x * 0.5, y: p.scale.y * 0.5, z: p.scale.z * 0.5 },
        [p.color_rgb[0], p.color_rgb[1], p.color_rgb[2], 1.0]
      );
    }

    // Platforms.
    for (const plat of level.platforms) {
      const c = {
        x: (plat.bounds.min.x + plat.bounds.max.x) * 0.5,
        y: (plat.bounds.min.y + plat.bounds.max.y) * 0.5,
        z: (plat.bounds.min.z + plat.bounds.max.z) * 0.5,
      };
      const he = {
        x: (plat.bounds.max.x - plat.bounds.min.x) * 0.5,
        y: (plat.bounds.max.y - plat.bounds.min.y) * 0.5,
        z: (plat.bounds.max.z - plat.bounds.min.z) * 0.5,
      };
      drawBox(c, idQ, he, [plat.color_rgb[0], plat.color_rgb[1], plat.color_rgb[2], 1.0]);
    }

    // Obstacles.
    for (const obs of level.obstacles) {
      const c = {
        x: (obs.bounds.min.x + obs.bounds.max.x) * 0.5,
        y: (obs.bounds.min.y + obs.bounds.max.y) * 0.5,
        z: (obs.bounds.min.z + obs.bounds.max.z) * 0.5,
      };
      const he = {
        x: (obs.bounds.max.x - obs.bounds.min.x) * 0.5,
        y: (obs.bounds.max.y - obs.bounds.min.y) * 0.5,
        z: (obs.bounds.max.z - obs.bounds.min.z) * 0.5,
      };
      drawBox(c, idQ, he, [obs.color_rgb[0], obs.color_rgb[1], obs.color_rgb[2], 1.0]);
    }

    // Targets rendered with class-distinct 3D silhouettes.
    for (const t of snap.target_poses) {
      const def = level.targets.find((d) => d.id === t.id);
      const he = def?.pinned_geometry.wireframe_half_extents ?? { x: 0.9, y: 0.9, z: 0.9 };
      const col: [number, number, number, number] = t.activated
        ? [0.22, 0.95, 0.55, 1.0]
        : [t.accent_rgb[0], t.accent_rgb[1], t.accent_rgb[2], 1.0];
      if (t.class === "OptionalCollectible") {
        gl.bindVertexArray(this.octMesh.vao);
        gl.uniformMatrix4fv(this.uModel, false, mat4FromTrs(t.position, t.orientation, he));
        gl.uniform4f(this.uColor, col[0], col[1], col[2], col[3]);
        gl.drawElements(gl.TRIANGLES, this.octMesh.indexCount, gl.UNSIGNED_SHORT, 0);
        gl.bindVertexArray(this.boxVao);
      } else if (t.class === "Drone" || t.class === "Sensor" || t.class === "DelayedCausalTrigger") {
        gl.bindVertexArray(this.sphereMesh.vao);
        gl.uniformMatrix4fv(this.uModel, false, mat4FromTrs(t.position, t.orientation, he));
        gl.uniform4f(this.uColor, col[0], col[1], col[2], col[3]);
        gl.drawElements(gl.TRIANGLES, this.sphereMesh.indexCount, gl.UNSIGNED_SHORT, 0);
        gl.bindVertexArray(this.boxVao);
      } else {
        drawBox(t.position, t.orientation, he, col);
      }
    }

    // Active spectacle particles.
    if (snap.settings.spectacle_effects) {
      this.particles.step(1 / 60);
      for (const pt of this.particles.particles) {
        const a = Math.max(0.1, 1.0 - pt.life / pt.maxLife);
        drawBox(pt.pos, idQ, { x: 0.14, y: 0.14, z: 0.14 }, [pt.color[0], pt.color[1], pt.color[2], a]);
      }
    }

    // Active pulses in flight.
    for (const pulse of snap.active_pulses) {
      drawBox(pulse.position, idQ, { x: 0.25, y: 0.25, z: 0.25 }, [0.3, 0.98, 0.92, 1.0]);
    }

    // Exit zone beacon.
    const exitCol: [number, number, number, number] = snap.exit_unlocked
      ? [0.2, 0.96, 0.55, 0.65]
      : [0.55, 0.6, 0.68, 0.35];
    drawBox(level.exit.center, idQ, { x: 0.85, y: 1.4, z: 0.85 }, exitCol);

    // Translucent screens & refracting fields.
    gl.depthMask(false);
    for (const scr of level.screens) {
      const active = snap.screen_states[scr.id] ?? scr.initially_active;
      if (active) {
        drawBox(
          scr.obb.center,
          scr.obb.orientation,
          scr.obb.half_extents,
          [scr.color_rgb[0], scr.color_rgb[1], scr.color_rgb[2], 0.38]
        );
      }
    }
    for (const rf of level.refracting_fields) {
      const active = snap.field_states[rf.id] ?? rf.initially_active;
      if (active) {
        const c = {
          x: (rf.bounds.min.x + rf.bounds.max.x) * 0.5,
          y: (rf.bounds.min.y + rf.bounds.max.y) * 0.5,
          z: (rf.bounds.min.z + rf.bounds.max.z) * 0.5,
        };
        const he = {
          x: (rf.bounds.max.x - rf.bounds.min.x) * 0.5,
          y: (rf.bounds.max.y - rf.bounds.min.y) * 0.5,
          z: (rf.bounds.max.z - rf.bounds.min.z) * 0.5,
        };
        drawBox(c, idQ, he, [rf.color_rgb[0], rf.color_rgb[1], rf.color_rgb[2], 0.22]);
      }
    }
    gl.depthMask(true);
    this.glPasses.renderPulseAndWindLines3D(vp, level, snap.pulse_overlays, this.showGizmos);

    this.drawHudOverlay(level, snap, vp, eye, effYaw, effPitch, w, h, showReplayOverlay);
  }

  private drawHudOverlay(
    level: LevelManifest,
    snap: WorldSnapshot,
    vp: Float32Array,
    eye: Vec3,
    effYaw: number,
    effPitch: number,
    w: number,
    h: number,
    showReplayOverlay: boolean
  ): void {
    const ctx = this.hud;
    ctx.clearRect(0, 0, w, h);

    drawAtmosphericScopeHorizon(ctx, w, h, level, effYaw, effPitch, snap.tick);
    drawTacticalBallisticOverlay(ctx, w, h, level, snap);
    if (this.showGizmos) {
      drawEditorSightlineGizmos(ctx, vp, w, h, level, snap);
    }

    // Pinned target geometry brackets & rangefinder readouts.
    ctx.font = "600 11px ui-monospace, SFMono-Regular, monospace";
    for (const t of snap.target_poses) {
      const p = projectToScreen(vp, t.position, w, h);
      if (!p.visible) continue;
      const dist = Math.hypot(t.position.x - eye.x, t.position.y - eye.y, t.position.z - eye.z);
      const color = t.activated
        ? "#4ef58e"
        : snap.settings.high_contrast_reticle
        ? "#fff740"
        : "#68e8ff";
      ctx.strokeStyle = color;
      ctx.lineWidth = 1.5;
      const r = Math.max(8, Math.min(24, 240 / Math.max(dist, 6)));
      ctx.strokeRect(p.x - r, p.y - r, r * 2, r * 2);
      ctx.fillStyle = color;
      ctx.fillText(`${t.callout} ${dist.toFixed(1)}U`, p.x + r + 4, p.y - r + 10);
    }

    // Per-pulse replay trajectory overlay & bounce/occlusion markers.
    if (showReplayOverlay || snap.settings.spectacle_effects) {
      for (const tr of snap.pulse_overlays) {
        if (tr.polyline_world.length < 2) continue;
        ctx.strokeStyle = tr.is_delayed_emission ? "#df75ff" : "#44f2dc";
        ctx.lineWidth = 2.0;
        ctx.beginPath();
        let started = false;
        for (const pt of tr.polyline_world) {
          const sp = projectToScreen(vp, pt, w, h);
          if (!sp.visible) continue;
          if (!started) {
            ctx.moveTo(sp.x, sp.y);
            started = true;
          } else {
            ctx.lineTo(sp.x, sp.y);
          }
        }
        ctx.stroke();

        for (const bp of tr.bounce_points) {
          const sp = projectToScreen(vp, bp, w, h);
          if (!sp.visible) continue;
          ctx.strokeStyle = "#ffd94a";
          ctx.beginPath();
          ctx.arc(sp.x, sp.y, 7, 0, Math.PI * 2);
          ctx.stroke();
        }
        for (const op of tr.occlusion_points) {
          const sp = projectToScreen(vp, op, w, h);
          if (!sp.visible) continue;
          ctx.strokeStyle = "#ff5c5c";
          ctx.beginPath();
          ctx.moveTo(sp.x - 5, sp.y - 5);
          ctx.lineTo(sp.x + 5, sp.y + 5);
          ctx.moveTo(sp.x - 5, sp.y + 5);
          ctx.lineTo(sp.x + 5, sp.y - 5);
          ctx.stroke();
        }
      }
    }

    // Exit beacon indicator.
    const exitProj = projectToScreen(vp, level.exit.center, w, h);
    if (exitProj.visible) {
      ctx.fillStyle = snap.exit_unlocked ? "#4ef58e" : "#b8c4d8";
      ctx.fillText(
        snap.exit_unlocked ? `EXIT OPEN: ${level.exit.label}` : `EXIT LOCKED`,
        exitProj.x - 36,
        exitProj.y - 18
      );
    }

    // Parallax Pulse Scope reticle + zeroing bar.
    const cx = w * 0.5;
    const cy = h * 0.5;
    const reticleCol = snap.settings.high_contrast_reticle ? "#ffffff" : "#96f8ff";
    const ringR = Math.max(36, Math.min(120, h * 0.22));
    ctx.strokeStyle = reticleCol;
    ctx.lineWidth = snap.settings.high_contrast_reticle ? 2.2 : 1.4;
    ctx.beginPath();
    ctx.arc(cx, cy, ringR, 0, Math.PI * 2);
    ctx.moveTo(cx - ringR - 14, cy);
    ctx.lineTo(cx - 10, cy);
    ctx.moveTo(cx + 10, cy);
    ctx.lineTo(cx + ringR + 14, cy);
    ctx.moveTo(cx, cy - ringR - 14);
    ctx.lineTo(cx, cy - 10);
    ctx.moveTo(cx, cy + 10);
    ctx.lineTo(cx, cy + ringR + 14);
    ctx.stroke();

    // Zeroing elevation dial marker.
    const zeroPx = Math.max(-40, Math.min(50, snap.settings.zero_elevation_mrad * 1.1));
    ctx.strokeStyle = "#ffd14d";
    ctx.beginPath();
    ctx.moveTo(cx - 12, cy + zeroPx);
    ctx.lineTo(cx + 12, cy + zeroPx);
    ctx.stroke();

    // Clean numeric indicator corner readout.
    ctx.fillStyle = "rgba(10, 15, 24, 0.72)";
    ctx.fillRect(14, 14, 248, 86);
    ctx.fillStyle = "#e6f2ff";
    ctx.fillText(
      `${snap.level_id} | ZOOM ${snap.settings.zoom} | ZERO ${snap.settings.zero_elevation_mrad.toFixed(1)} mrad`,
      22,
      32
    );
    ctx.fillText(
      `DOF ${snap.settings.dof_focal_distance_u.toFixed(0)}U (f/${snap.settings.dof_aperture.toFixed(2)}) | WIND (${level.weather.base_wind.x.toFixed(1)}, ${level.weather.base_wind.z.toFixed(1)})`,
      22,
      50
    );
    ctx.fillText(
      `TICK ${snap.tick}T | SHOTS ${snap.shots_fired}${snap.remaining_capacitor !== null ? ` (CAP ${snap.remaining_capacitor})` : ""} | BREATH ${Math.round(snap.breath_stamina * 100)}%`,
      22,
      68
    );
    ctx.fillText(
      `SCORE ${snap.score.total_score} | ${snap.completed ? "COMPLETED" : snap.exit_unlocked ? "WALK TO EXIT" : "OBJECTIVES ACTIVE"}`,
      22,
      86
    );
  }
}
