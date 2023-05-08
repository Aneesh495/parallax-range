import type { Vec3 } from "./types.js";

export interface SpectacleParticle {
  pos: Vec3;
  vel: Vec3;
  life: number;
  maxLife: number;
  color: [number, number, number];
}

/**
 * Lightweight particle and mist mote system for spectacle bursts (disabled cleanly when
 * `spectacle_effects` is turned off).
 */
export class ParticlePool {
  public particles: SpectacleParticle[] = [];

  public spawnBurst(origin: Vec3, color: [number, number, number], count: number, reducedShake: boolean): void {
    const n = reducedShake ? Math.min(count, 4) : count;
    for (let i = 0; i < n; i++) {
      const a = (i / Math.max(n, 1)) * Math.PI * 2;
      const lift = ((i % 3) - 1) * 1.4;
      this.particles.push({
        pos: { x: origin.x, y: origin.y, z: origin.z },
        vel: { x: Math.cos(a) * 2.8, y: lift, z: Math.sin(a) * 2.8 },
        life: 0,
        maxLife: 0.45,
        color,
      });
    }
    if (this.particles.length > 240) {
      this.particles.splice(0, this.particles.length - 240);
    }
  }

  public step(dt: number): void {
    for (let i = this.particles.length - 1; i >= 0; i--) {
      const p = this.particles[i];
      p.life += dt;
      if (p.life >= p.maxLife) {
        this.particles.splice(i, 1);
        continue;
      }
      p.pos.x += p.vel.x * dt;
      p.pos.y += p.vel.y * dt;
      p.pos.z += p.vel.z * dt;
    }
  }
}
