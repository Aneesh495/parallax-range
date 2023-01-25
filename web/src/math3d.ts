import type { Quat, Vec3 } from "./types.js";

export function directionFromYawPitch(yaw: number, pitch: number): Vec3 {
  const cp = Math.cos(pitch);
  const x = Math.sin(yaw) * cp;
  const y = Math.sin(pitch);
  const z = -Math.cos(yaw) * cp;
  const len = Math.hypot(x, y, z) || 1;
  return { x: x / len, y: y / len, z: z / len };
}

export function mat4Identity(): Float32Array {
  const m = new Float32Array(16);
  m[0] = 1;
  m[5] = 1;
  m[10] = 1;
  m[15] = 1;
  return m;
}

export function mat4Mul(a: Float32Array, b: Float32Array): Float32Array {
  const out = new Float32Array(16);
  for (let c = 0; c < 4; c++) {
    for (let r = 0; r < 4; r++) {
      out[c * 4 + r] =
        a[0 * 4 + r] * b[c * 4 + 0] +
        a[1 * 4 + r] * b[c * 4 + 1] +
        a[2 * 4 + r] * b[c * 4 + 2] +
        a[3 * 4 + r] * b[c * 4 + 3];
    }
  }
  return out;
}

export function mat4Perspective(fovRad: number, aspect: number, near: number, far: number): Float32Array {
  const f = 1 / Math.tan(fovRad * 0.5);
  const nf = 1 / (near - far);
  const out = new Float32Array(16);
  out[0] = f / aspect;
  out[5] = f;
  out[10] = (far + near) * nf;
  out[11] = -1;
  out[14] = 2 * far * near * nf;
  return out;
}

export function mat4LookAt(eye: Vec3, target: Vec3): Float32Array {
  let fx = target.x - eye.x;
  let fy = target.y - eye.y;
  let fz = target.z - eye.z;
  const fl = Math.hypot(fx, fy, fz) || 1;
  fx /= fl;
  fy /= fl;
  fz /= fl;

  // s = normalize(f x up(0,1,0)) = (-fz, 0, fx)
  let sx = -fz;
  let sy = 0;
  let sz = fx;
  const sl = Math.hypot(sx, sy, sz) || 1;
  sx /= sl;
  sz /= sl;

  // u = s x f
  const ux = sy * fz - sz * fy;
  const uy = sz * fx - sx * fz;
  const uz = sx * fy - sy * fx;

  const out = new Float32Array(16);
  out[0] = sx;
  out[1] = ux;
  out[2] = -fx;
  out[4] = sy;
  out[5] = uy;
  out[6] = -fy;
  out[8] = sz;
  out[9] = uz;
  out[10] = -fz;
  out[12] = -(sx * eye.x + sy * eye.y + sz * eye.z);
  out[13] = -(ux * eye.x + uy * eye.y + uz * eye.z);
  out[14] = fx * eye.x + fy * eye.y + fz * eye.z;
  out[15] = 1;
  return out;
}

export function mat4FromTrs(t: Vec3, q: Quat, s: Vec3): Float32Array {
  const { x, y, z, w } = q;
  const xx = x * x;
  const yy = y * y;
  const zz = z * z;
  const xy = x * y;
  const xz = x * z;
  const yz = y * z;
  const wx = w * x;
  const wy = w * y;
  const wz = w * z;

  const out = new Float32Array(16);
  out[0] = (1 - 2 * (yy + zz)) * s.x;
  out[1] = 2 * (xy + wz) * s.x;
  out[2] = 2 * (xz - wy) * s.x;

  out[4] = 2 * (xy - wz) * s.y;
  out[5] = (1 - 2 * (xx + zz)) * s.y;
  out[6] = 2 * (yz + wx) * s.y;

  out[8] = 2 * (xz + wy) * s.z;
  out[9] = 2 * (yz - wx) * s.z;
  out[10] = (1 - 2 * (xx + yy)) * s.z;

  out[12] = t.x;
  out[13] = t.y;
  out[14] = t.z;
  out[15] = 1;
  return out;
}

export function projectToScreen(
  vp: Float32Array,
  p: Vec3,
  width: number,
  height: number
): { x: number; y: number; visible: boolean } {
  const x = vp[0] * p.x + vp[4] * p.y + vp[8] * p.z + vp[12];
  const y = vp[1] * p.x + vp[5] * p.y + vp[9] * p.z + vp[13];
  const w = vp[3] * p.x + vp[7] * p.y + vp[11] * p.z + vp[15];
  if (w <= 0.2) {
    return { x: 0, y: 0, visible: false };
  }
  const nx = x / w;
  const ny = y / w;
  return {
    x: (nx * 0.5 + 0.5) * width,
    y: (0.5 - ny * 0.5) * height,
    visible: nx >= -1.2 && nx <= 1.2 && ny >= -1.2 && ny <= 1.2,
  };
}
