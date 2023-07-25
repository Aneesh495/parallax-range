import type { LevelManifest, PulseOverlayFrame, Vec3 } from "./types.js";

const LINE_VERT_SRC = `#version 300 es
precision highp float;
layout(location = 0) in vec3 a_pos;
layout(location = 1) in vec4 a_col;
uniform mat4 u_vp;
out vec4 v_col;
void main() {
  v_col = a_col;
  gl_Position = u_vp * vec4(a_pos, 1.0);
}`;

const LINE_FRAG_SRC = `#version 300 es
precision highp float;
in vec4 v_col;
out vec4 frag_color;
void main() {
  frag_color = v_col;
}`;

const DOME_VERT_SRC = `#version 300 es
precision highp float;
out vec2 v_uv;
void main() {
  vec2 pos = vec2((gl_VertexID == 1) ? 3.0 : -1.0, (gl_VertexID == 2) ? 3.0 : -1.0);
  v_uv = pos * 0.5 + 0.5;
  gl_Position = vec4(pos, 0.9999, 1.0);
}`;

const DOME_FRAG_SRC = `#version 300 es
precision highp float;
in vec2 v_uv;
uniform vec3 u_sky_top;
uniform vec3 u_sky_horizon;
uniform float u_pitch_shift;
out vec4 frag_color;
void main() {
  float h = clamp(v_uv.y + u_pitch_shift * 0.35, 0.0, 1.0);
  vec3 col = mix(u_sky_horizon, u_sky_top, pow(h, 0.72));
  frag_color = vec4(col, 1.0);
}`;

function compileShader(gl: WebGL2RenderingContext, type: number, src: string): WebGLShader {
  const s = gl.createShader(type);
  if (!s) throw new Error("Failed to allocate WebGL2 shader");
  gl.shaderSource(s, src);
  gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) {
    throw new Error(`WebGL2 shader compile error: ${gl.getShaderInfoLog(s)}`);
  }
  return s;
}

function linkProgram(gl: WebGL2RenderingContext, vsSrc: string, fsSrc: string): WebGLProgram {
  const p = gl.createProgram();
  if (!p) throw new Error("Failed to allocate WebGL2 program");
  gl.attachShader(p, compileShader(gl, gl.VERTEX_SHADER, vsSrc));
  gl.attachShader(p, compileShader(gl, gl.FRAGMENT_SHADER, fsSrc));
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) {
    throw new Error(`WebGL2 program link error: ${gl.getProgramInfoLog(p)}`);
  }
  return p;
}

/**
 * Secondary WebGL2 pipeline rendering the atmospheric sky gradient dome and 3D depth-tested
 * pulse trajectory polylines directly in GPU vertex buffers.
 */
export class SecondaryWebGlPasses {
  private domeProg: WebGLProgram;
  private domeVao: WebGLVertexArrayObject;
  private uSkyTop: WebGLUniformLocation;
  private uSkyHorizon: WebGLUniformLocation;
  private uPitchShift: WebGLUniformLocation;

  private lineProg: WebGLProgram;
  private lineVao: WebGLVertexArrayObject;
  private lineVbo: WebGLBuffer;
  private uLineVp: WebGLUniformLocation;
  private strideFloats = 7;

  constructor(private gl: WebGL2RenderingContext) {
    this.domeProg = linkProgram(gl, DOME_VERT_SRC, DOME_FRAG_SRC);
    this.domeVao = gl.createVertexArray()!;
    this.uSkyTop = gl.getUniformLocation(this.domeProg, "u_sky_top")!;
    this.uSkyHorizon = gl.getUniformLocation(this.domeProg, "u_sky_horizon")!;
    this.uPitchShift = gl.getUniformLocation(this.domeProg, "u_pitch_shift")!;

    this.lineProg = linkProgram(gl, LINE_VERT_SRC, LINE_FRAG_SRC);
    this.lineVao = gl.createVertexArray()!;
    this.lineVbo = gl.createBuffer()!;
    this.uLineVp = gl.getUniformLocation(this.lineProg, "u_vp")!;

    gl.bindVertexArray(this.lineVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.lineVbo);
    const bytesPerFloat = 4;
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, this.strideFloats * bytesPerFloat, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 4, gl.FLOAT, false, this.strideFloats * bytesPerFloat, 3 * bytesPerFloat);
    gl.bindVertexArray(null);
  }

  public renderSkyDome(level: LevelManifest, pitchRad: number): void {
    const gl = this.gl;
    gl.disable(gl.DEPTH_TEST);
    gl.depthMask(false);
    gl.useProgram(this.domeProg);
    gl.bindVertexArray(this.domeVao);
    gl.uniform3fv(this.uSkyTop, level.weather.sky_top_rgb);
    gl.uniform3fv(this.uSkyHorizon, level.weather.sky_horizon_rgb);
    gl.uniform1f(this.uPitchShift, Math.sin(pitchRad));
    gl.drawArrays(gl.TRIANGLES, 0, 3);
    gl.bindVertexArray(null);
    gl.depthMask(true);
    gl.enable(gl.DEPTH_TEST);
  }

  public renderPulseAndWindLines3D(
    vp: Float32Array,
    level: LevelManifest,
    traces: PulseOverlayFrame[],
    showWindGrid: boolean
  ): void {
    const verts: number[] = [];
    const pushVert = (p: Vec3, col: [number, number, number, number]) => {
      verts.push(p.x, p.y, p.z, col[0], col[1], col[2], col[3]);
    };

    for (const tr of traces) {
      const col: [number, number, number, number] = tr.is_delayed_emission
        ? [0.88, 0.45, 1.0, 0.92]
        : [0.28, 0.96, 0.88, 0.92];
      for (let i = 0; i + 1 < tr.polyline_world.length; i++) {
        pushVert(tr.polyline_world[i], col);
        pushVert(tr.polyline_world[i + 1], col);
      }
    }

    if (showWindGrid) {
      const w = level.weather.base_wind;
      const wLen = Math.hypot(w.x, w.z);
      if (wLen > 0.3) {
        const dx = (w.x / wLen) * 3.0;
        const dz = (w.z / wLen) * 3.0;
        const windCol: [number, number, number, number] = [0.96, 0.78, 0.28, 0.55];
        for (let z = -6; z >= -54; z -= 12) {
          for (let x = -12; x <= 12; x += 8) {
            const p0: Vec3 = { x, y: 5.5, z };
            const p1: Vec3 = { x: x + dx, y: 5.5, z: z + dz };
            pushVert(p0, windCol);
            pushVert(p1, windCol);
          }
        }
      }
    }

    if (verts.length === 0) return;

    const gl = this.gl;
    gl.useProgram(this.lineProg);
    gl.bindVertexArray(this.lineVao);
    gl.uniformMatrix4fv(this.uLineVp, false, vp);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.lineVbo);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(verts), gl.DYNAMIC_DRAW);
    gl.drawArrays(gl.LINES, 0, verts.length / this.strideFloats);
    gl.bindVertexArray(null);
  }
}
