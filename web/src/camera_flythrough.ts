import type { Vec3 } from "./types.js";

export interface FlythroughKeyframe {
  tick: number;
  position: Vec3;
  lookAt: Vec3;
  fovDeg: number;
}

export interface EvaluatedCameraPose {
  position: Vec3;
  lookAt: Vec3;
  yawRad: number;
  pitchRad: number;
  fovDeg: number;
}

function lerpScalar(a: number, b: number, t: number): number {
  return a + (b - a) * t;
}

function lerpVec3(a: Vec3, b: Vec3, t: number): Vec3 {
  return {
    x: lerpScalar(a.x, b.x, t),
    y: lerpScalar(a.y, b.y, t),
    z: lerpScalar(a.z, b.z, t),
  };
}

function smoothstep(t: number): number {
  const k = Math.max(0, Math.min(1, t));
  return k * k * (3 - 2 * k);
}

/** Evaluates Catmull-Rom / SmoothStep camera pose for orbital skyline preview flythroughs. */
export class CameraFlythroughController {
  private keyframes: FlythroughKeyframe[] = [];
  public active = false;
  private cursorTick = 0;

  public configureDefaultOrbit(center: Vec3, radiusU: number): void {
    const r = Math.max(18, radiusU);
    this.keyframes = [
      {
        tick: 0,
        position: { x: center.x - r * 0.75, y: center.y + 11, z: center.z + r * 0.85 },
        lookAt: center,
        fovDeg: 64,
      },
      {
        tick: 120,
        position: { x: center.x + r * 0.85, y: center.y + 14, z: center.z + r * 0.35 },
        lookAt: center,
        fovDeg: 58,
      },
      {
        tick: 240,
        position: { x: center.x + r * 0.65, y: center.y + 12, z: center.z - r * 0.75 },
        lookAt: center,
        fovDeg: 60,
      },
      {
        tick: 360,
        position: { x: center.x - r * 0.75, y: center.y + 11, z: center.z + r * 0.85 },
        lookAt: center,
        fovDeg: 64,
      },
    ];
    this.cursorTick = 0;
  }

  public advance(deltaTicks = 1): EvaluatedCameraPose | null {
    if (!this.active || this.keyframes.length < 2) return null;
    const maxT = this.keyframes[this.keyframes.length - 1].tick;
    this.cursorTick = (this.cursorTick + deltaTicks) % Math.max(1, maxT);
    return this.sampleAtTick(this.cursorTick);
  }

  public sampleAtTick(tick: number): EvaluatedCameraPose {
    const frames = this.keyframes;
    if (frames.length === 0) {
      return {
        position: { x: 0, y: 6, z: 10 },
        lookAt: { x: 0, y: 2, z: -20 },
        yawRad: 0,
        pitchRad: -0.1,
        fovDeg: 64,
      };
    }
    let idx = 0;
    while (idx + 1 < frames.length && frames[idx + 1].tick < tick) {
      idx++;
    }
    const a = frames[idx];
    const b = frames[Math.min(frames.length - 1, idx + 1)];
    const span = Math.max(1, b.tick - a.tick);
    const u = smoothstep((tick - a.tick) / span);
    const pos = lerpVec3(a.position, b.position, u);
    const look = lerpVec3(a.lookAt, b.lookAt, u);
    const dx = look.x - pos.x;
    const dy = look.y - pos.y;
    const dz = look.z - pos.z;
    const horiz = Math.max(1e-5, Math.hypot(dx, dz));
    const yawRad = Math.atan2(dx, -dz);
    const pitchRad = Math.atan2(dy, horiz);

    return {
      position: pos,
      lookAt: look,
      yawRad,
      pitchRad,
      fovDeg: lerpScalar(a.fovDeg, b.fovDeg, u),
    };
  }
}
