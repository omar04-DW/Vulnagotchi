// One picture for the whole window: the forest, the head, and the camera that goes from one to the
// other through the forehead of the panda.

import { clamp, ease } from "./forest/math.js";
import { Renderer } from "./forest/renderer.js";
import { Forest } from "./forest/scene.js";

const TRIP = 1.7;

export class World {
  /** Throws when the computer has no WebGL 2: the pages then work without the picture. */
  constructor(canvas) {
    this.canvas = canvas;
    this.renderer = new Renderer(canvas);
    this.forest = new Forest(canvas, this.renderer);
    /** Without a graphics card, or for who wants less motion: one picture for each change, then nothing. */
    this.still = this.forest.still;
    this.forest.siege.still = this.still;
    this.left = 0;
    this.wake();
    this.brain = null;
    /** 0 in the forest, 1 in the head. */
    this.where = 0;
    this.goal = 0;
    this.scale = this.renderer.software ? 0.5 : 1;
    this.slow = 0;
    this.last = 0;
    this.awake = 0;
    for (const name of ["pointermove", "hashchange", "wheel"]) addEventListener(name, () => { this.awake = performance.now() + 1200; }, { passive: true });
    this.shift = 0.34;
    this.shade = 1;
    /** Called after each picture, to move the words that follow the cells. */
    this.after = () => {};
    this.memories = 0;
    this.memoriesGoal = 0;
    const turn = (now) => { this.turn(now); requestAnimationFrame(turn); };
    requestAnimationFrame(turn);
  }

  /** The head is built when it is needed, or when nothing else is happening. If the program does not
      answer, the forest stays, and the head is asked again next time. */
  async open() {
    this.opening ??= import("./brain/scene.js").then(({ Brain }) => {
      this.brain = new Brain(this.renderer);
      this.tell?.(this.brain);
    }).catch((error) => { this.opening = null; console.warn(error.message); });
    return this.opening;
  }

  /** Something has changed. The last pictures only finish what follows its goal slowly. */
  wake() { this.left = 3; }

  async go(place) {
    this.wanted = place;
    if (place === "brain") await this.open();
    // Another page may have been chosen while the head was built.
    this.goal = this.wanted === "brain" && this.brain ? 1 : 0;
    if (this.still) this.where = this.goal;
    this.wake();
  }

  get inside() { return this.where > 0.5; }

  turn(now) {
    const gap = now - this.last;
    // Sixty pictures a second while something is being done, thirty for a panda that only breathes,
    // and fewer when another window is used.
    const busy = now < this.awake || this.where !== this.goal;
    const pace = !document.hasFocus() ? 64 : busy ? 15 : 31;
    if (gap < pace) return;
    this.last = now;
    if (this.still) {
      if (this.left > 0) { this.left -= 1; this.step(2); }
      return;
    }
    this.step(Math.min(0.1, gap / 1000));
    // A slow computer gets a smaller picture, not a slower one.
    this.slow = document.hasFocus() && gap > pace + 14 && gap < 400 ? this.slow + 1 : Math.max(0, this.slow - 0.5);
    if (this.slow > 30 && this.scale > 0.45) { this.scale *= 0.85; this.slow = 0; }
  }

  step(dt) {
    const [w, h] = [this.canvas.clientWidth, this.canvas.clientHeight];
    if (!w || !h) return;
    const size = Math.min(devicePixelRatio, Math.sqrt(1.1e6 / (w * h))) * this.scale;
    const [width, height] = [Math.round(w * size), Math.round(h * size)];
    this.where = this.goal > this.where ? Math.min(this.goal, this.where + dt / TRIP) : Math.max(this.goal, this.where - dt / TRIP);
    const { where } = this;
    // The two halves of the trip meet in the dark, just under the fur.
    const light = clamp(Math.abs(where - 0.5) / 0.13) ** 1.5;
    this.memories = ease(this.memories, this.memoriesGoal, 2, dt);
    this.wide = ease(this.wide ?? this.shift, this.shift, 4, dt);
    if (where <= 0.5 || !this.brain) {
      Object.assign(this.forest, { scale: size });
      if (!this.still) this.forest.time += dt;
      this.forest.frame(dt, { shift: this.wide, light, shadeLeft: this.shade * (1 - where), dive: where * 2 });
    } else {
      if (!this.still) this.brain.time += dt;
      this.renderer.resize(width, height);
      this.brain.frame(dt, { width, height, shift: this.wide, light, shadeLeft: this.shade, dive: (1 - where) * 2, memories: this.memories });
    }
    this.after();
  }
}
