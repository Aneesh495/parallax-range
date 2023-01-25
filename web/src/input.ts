import type { PlayerInputFrame, ScopeSettings } from "./types.js";

/**
 * Captures keyboard, PointerLock mouse deltas, wheel zoom, and Web Gamepad API axes/buttons
 * into canonical 60 Hz PlayerInputFrames.
 */
export class InputController {
  private keys = new Set<string>();
  private pendingYaw = 0;
  private pendingPitch = 0;
  private pendingFire = false;
  private pendingCycleZoom = false;
  private pendingZeroDelta = 0;
  private pendingFocalDelta = 0;
  private prevGamepadFire = false;
  private prevGamepadZoom = false;

  constructor(private viewportEl: HTMLElement) {
    window.addEventListener("keydown", (e) => {
      this.keys.add(e.code);
      if (e.code === "KeyQ") this.pendingCycleZoom = true;
      if (e.code === "BracketLeft") this.pendingZeroDelta -= 1.0;
      if (e.code === "BracketRight") this.pendingZeroDelta += 1.0;
      if (e.code === "Minus") this.pendingFocalDelta -= 2.0;
      if (e.code === "Equal") this.pendingFocalDelta += 2.0;
    });
    window.addEventListener("keyup", (e) => {
      this.keys.delete(e.code);
    });

    viewportEl.addEventListener("click", () => {
      if (document.pointerLockElement !== viewportEl) {
        viewportEl.requestPointerLock?.();
      } else {
        this.pendingFire = true;
      }
    });

    viewportEl.addEventListener("mousedown", (e) => {
      if (e.button === 0 && document.pointerLockElement === viewportEl) {
        this.pendingFire = true;
      }
    });

    window.addEventListener("mousemove", (e) => {
      if (document.pointerLockElement === this.viewportEl) {
        this.pendingYaw += e.movementX * 0.0022;
        this.pendingPitch -= e.movementY * 0.0022;
      }
    });

    viewportEl.addEventListener(
      "wheel",
      (e) => {
        if (document.pointerLockElement === this.viewportEl) {
          e.preventDefault();
          this.pendingCycleZoom = true;
        }
      },
      { passive: false }
    );
  }

  public triggerFire(): void {
    this.pendingFire = true;
  }

  public pollFrame(tick: number, settings: ScopeSettings): PlayerInputFrame {
    let move_forward = (this.keys.has("KeyW") ? 1 : 0) - (this.keys.has("KeyS") ? 1 : 0);
    let move_right = (this.keys.has("KeyD") ? 1 : 0) - (this.keys.has("KeyA") ? 1 : 0);
    let jump = this.keys.has("Space");
    let sprint = this.keys.has("ShiftLeft");
    let hold_breath = this.keys.has("KeyE") || this.keys.has("ShiftRight");
    let yaw_delta = this.pendingYaw;
    let pitch_delta = this.pendingPitch;
    let fire_pulse = this.pendingFire;
    let cycle_zoom = this.pendingCycleZoom;

    // Arrow key fallback aim for keyboard-only play.
    if (this.keys.has("ArrowLeft")) yaw_delta -= 0.025;
    if (this.keys.has("ArrowRight")) yaw_delta += 0.025;
    if (this.keys.has("ArrowUp")) pitch_delta += 0.02;
    if (this.keys.has("ArrowDown")) pitch_delta -= 0.02;
    if (this.keys.has("KeyF")) fire_pulse = true;

    // Poll Web Gamepad API if connected.
    const pads = navigator.getGamepads ? navigator.getGamepads() : [];
    for (const pad of pads) {
      if (!pad || !pad.connected) continue;
      const dz = settings.controller_deadzone;
      const applyDz = (v: number) => (Math.abs(v) < dz ? 0 : (v - Math.sign(v) * dz) / (1 - dz));
      const lx = applyDz(pad.axes[0] ?? 0);
      const ly = applyDz(pad.axes[1] ?? 0);
      const rx = applyDz(pad.axes[2] ?? 0);
      const ry = applyDz(pad.axes[3] ?? 0);
      move_right = Math.max(-1, Math.min(1, move_right + lx));
      move_forward = Math.max(-1, Math.min(1, move_forward - ly));
      yaw_delta += rx * 0.032 * settings.controller_sensitivity;
      pitch_delta -= ry * 0.028 * settings.controller_sensitivity;

      if (pad.buttons[0]?.pressed) jump = true;
      if (pad.buttons[4]?.pressed || pad.buttons[6]?.pressed) hold_breath = true;
      if (pad.buttons[10]?.pressed) sprint = true;

      const gpFire = Boolean(pad.buttons[7]?.pressed || pad.buttons[2]?.pressed);
      if (gpFire && !this.prevGamepadFire) fire_pulse = true;
      this.prevGamepadFire = gpFire;

      const gpZoom = Boolean(pad.buttons[5]?.pressed || pad.buttons[3]?.pressed);
      if (gpZoom && !this.prevGamepadZoom) cycle_zoom = true;
      this.prevGamepadZoom = gpZoom;
      break;
    }

    const frame: PlayerInputFrame = {
      tick,
      move_forward,
      move_right,
      jump,
      sprint,
      hold_breath,
      yaw_delta,
      pitch_delta,
      fire_pulse,
      cycle_zoom,
      zero_delta_mrad: this.pendingZeroDelta,
      focal_delta_u: this.pendingFocalDelta,
    };

    this.pendingYaw = 0;
    this.pendingPitch = 0;
    this.pendingFire = false;
    this.pendingCycleZoom = false;
    this.pendingZeroDelta = 0;
    this.pendingFocalDelta = 0;
    return frame;
  }
}
