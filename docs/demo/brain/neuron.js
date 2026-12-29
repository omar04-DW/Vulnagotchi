// Grows nerve cells: a soft body, arms that split into thinner and thinner twigs, and the
// long threads that carry a signal from one cell to another. Nothing is drawn by hand.

import { cross, normalize, mix } from "../forest/math.js";

/** The same seed always gives the same cell. */
export function dice(seed) {
  let state = (seed * 2654435761) >>> 0 || 1;
  return () => {
    state ^= state << 13;
    state ^= state >>> 17;
    state ^= state << 5;
    return (state >>> 0) / 4294967296;
  };
}

const plus = (a, b, size = 1) => a.map((value, axis) => value + b[axis] * size);

/** A place on a sphere: many of them never fall in the same spot. */
const ray = (index, count, roll) => {
  const y = 1 - (2 * index + 1) / count;
  const [a, r] = [index * 2.39996 + roll * 0.7, Math.sqrt(1 - y * y)];
  return [r * Math.cos(a), y, r * Math.sin(a)];
};

class Flesh {
  constructor() { Object.assign(this, { points: [], normals: [], info: [], index: [] }); }

  /**
   * A tube along points already known. Its frame is carried from one point to the next, so it never twists.
   * @param info (index) => [distance from the body, how thin, a number that makes it different]
   */
  tube(path, radius, info, sides = 7) {
    const first = this.points.length / 3;
    let side = null;
    path.forEach((point, row) => {
      const along = normalize(plus(path[Math.min(path.length - 1, row + 1)], path[Math.max(0, row - 1)], -1));
      const old = side ?? (Math.abs(along[1]) > 0.9 ? [1, 0, 0] : [0, 1, 0]);
      const up = normalize(cross(along, old));
      side = normalize(cross(up, along));
      const r = radius(row / (path.length - 1));
      for (let column = 0; column <= sides; column++) {
        const a = (column / sides) * Math.PI * 2;
        const out = side.map((value, axis) => value * Math.cos(a) + up[axis] * Math.sin(a));
        this.points.push(...plus(point, out, r));
        this.normals.push(...out);
        this.info.push(...info(row / (path.length - 1)));
        if (row && column) { const at = first + row * (sides + 1) + column; this.index.push(at - sides - 2, at - 1, at - sides - 1, at - sides - 1, at - 1, at); }
      }
    });
  }

  ball(size, rough, roll, detail = 40) {
    const first = this.points.length / 3;
    const rows = Math.round(detail * 0.6);
    for (let row = 0; row <= rows; row++) {
      for (let column = 0; column <= detail; column++) {
        const [a, b] = [(column / detail) * Math.PI * 2, (row / rows - 0.5) * Math.PI];
        const out = [Math.cos(b) * Math.cos(a), Math.sin(b), Math.cos(b) * Math.sin(a)];
        const bump = 1 + rough * (Math.sin(out[0] * 5 + roll) * Math.sin(out[1] * 4 + roll * 2) + 0.5 * Math.sin(out[2] * 9 + out[0] * 7));
        this.points.push(...out.map((value) => value * size * bump));
        this.normals.push(...out);
        this.info.push(0, 0, roll);
        if (row && column) { const at = first + row * (detail + 1) + column; this.index.push(at - detail - 2, at - 1, at - detail - 1, at - detail - 1, at - 1, at); }
      }
    }
  }

  done() { return { points: new Float32Array(this.points), normals: new Float32Array(this.normals), info: new Float32Array(this.info), index: new Uint32Array(this.index) }; }
}

/** @param arms how many leave the body @param fineness 1 for the cells seen from near */
export function neuron(seed, arms = 9, fineness = 1) {
  const roll = dice(seed);
  const flesh = new Flesh();
  flesh.ball(0.25, 0.09, seed, Math.round(24 + 24 * fineness));
  const grow = (start, way, length, thick, from, depth) => {
    const steps = Math.max(5, Math.round((depth ? 9 : 16) * fineness));
    const [bend, twist] = [normalize([roll() - 0.5, roll() - 0.5, roll() - 0.5]), roll() * 9];
    const path = [start];
    let heading = way;
    for (let step = 1; step <= steps; step++) {
      const t = step / steps;
      heading = normalize(plus(plus(heading, bend, 0.09), [Math.sin(t * 7 + twist), Math.cos(t * 6 + twist * 2), Math.sin(t * 5 + twist * 3)], 0.13));
      path.push(plus(path[step - 1], heading, length / steps));
    }
    // Where an arm leaves, the body is pulled with it.
    const root = depth ? 0 : 0.15;
    flesh.tube(path, (t) => mix(thick, thick * 0.22, t ** 0.7) + root * Math.exp(-t * 13), (t) => [from + length * t, t, seed + depth], depth ? 5 : 8);
    if (depth === 2) return;
    const count = depth ? 2 : 3 + Math.floor(roll() * 2);
    for (let index = 0; index < count; index++) {
      const at = Math.round(steps * mix(0.32, 0.92, (index + roll() * 0.7) / count));
      const here = path[Math.min(steps, at)];
      const forward = normalize(plus(here, path[at - 1], -1));
      const away = normalize(plus(forward, normalize([roll() - 0.5, roll() - 0.5, roll() - 0.5]), 0.85));
      grow(here, away, length * mix(0.32, 0.55, roll()), thick * 0.5, from + length * (at / steps), depth + 1);
    }
  };
  for (let index = 0; index < arms; index++) {
    const way = ray(index, arms, roll());
    grow(way.map((value) => value * 0.16), way, mix(0.95, 1.7, roll()), mix(0.032, 0.05, roll()), 0, 0);
  }
  return flesh.done();
}

/** A thread through places, slack like a rope between two trees. */
export function thread(places, seed) {
  const roll = dice(seed);
  const flesh = new Flesh();
  let from = 0;
  for (let index = 1; index < places.length; index++) {
    const [a, b] = [places[index - 1], places[index]];
    const length = Math.hypot(...plus(b, a, -1));
    const slack = [roll() - 0.5, roll() * 0.7 - 0.6, roll() - 0.5].map((value) => value * length * 0.5);
    const start = from;
    for (const strand of [0, 1, 2]) {
      const [shift, turns] = [roll() * 6, 0.6 + roll() * 0.7];
      const path = Array.from({ length: 41 }, (_, step) => {
        const t = step / 40;
        const belly = 4 * t * (1 - t);
        const loose = 0.13 * belly * strand;
        return a.map((value, axis) => mix(value, b[axis], t) + slack[axis] * belly + loose * Math.sin(t * Math.PI * 2 * turns + shift + axis * 2));
      });
      flesh.tube(path, (t) => mix(0.05, 0.02, (4 * t * (1 - t)) ** 0.35) * (strand ? 0.45 : 1), (t) => [start + length * t, t, index], strand ? 4 : 7);
    }
    from += length;
  }
  return flesh.done();
}
