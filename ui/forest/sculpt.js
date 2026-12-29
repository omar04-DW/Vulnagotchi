// Builds soft shapes as triangles. Each point knows its colour, the two bones that
// pull it, and the hair that grows from it: which way, and how long.

import { apply, cross, dot, identity, normalize } from "./math.js";

const minus = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];

export class Sculpt {
  /** @param fineness 1 for every facet, 0.5 for half as many in each direction */
  constructor(fineness = 1) {
    this.fineness = fineness;
    Object.assign(this, { points: [], normals: [], paint: [], finish: [], skin: [], hair: [], index: [] });
    this.matrix = identity();
    this.bones = [0, 0, 0];
  }

  /** What follows is pulled by this bone, or by two: `(point) => [first, second, share of the second]`. */
  on(bones) {
    this.bones = typeof bones === "number" ? [bones, bones, 0] : bones;
    this.matrix = identity();
    return this;
  }

  at(matrix) {
    this.matrix = matrix;
    return this;
  }

  /**
   * Any closed surface given as a function of (u, v), around `centre(v)`.
   * @param material { color, metal, rough, glow, kind, hair, comb } or a function (point, u, v, normal) giving it
   */
  shape(columns, rows, surface, material, centre = () => [0, 0, 0]) {
    columns = Math.max(6, Math.round(columns * this.fineness));
    rows = Math.max(4, Math.round(rows * this.fineness));
    const first = this.points.length / 3;
    const step = 2e-3;
    let inward = 0;
    for (let row = 0; row <= rows; row++) {
      for (let column = 0; column <= columns; column++) {
        const [u, v] = [column / columns, row / rows];
        const point = surface(u, v);
        const [low, high] = [Math.max(0, v - step), Math.min(1, v + step)];
        // At the two ends the columns meet, so the normal is measured a little further.
        const near = Math.min(1 - step, Math.max(step, v));
        let normal = normalize(cross(minus(surface(u + step, near), surface(u - step, near)), minus(surface(u, high), surface(u, low))));
        const wrong = dot(normal, minus(point, centre(v))) < 0;
        if (wrong) normal = normal.map((value) => -value);
        inward += wrong ? 1 : -1;
        this.add(point, normal, typeof material === "function" ? material(point, u, v, normal) : material);
      }
    }
    for (let row = 0; row < rows; row++) {
      for (let column = 0; column < columns; column++) {
        const a = first + row * (columns + 1) + column;
        const b = a + columns + 1;
        // The side that is painted is always the outside.
        if (inward > 0) this.index.push(a, b, a + 1, b, b + 1, a + 1); else this.index.push(a, a + 1, b, b, a + 1, b + 1);
      }
    }
    return this;
  }

  add(point, normal, { color, metal = 0, rough = 0.6, glow = 0, kind = 0, hair = 0, comb = [0, -1, 0] }) {
    const place = apply(this.matrix, point).slice(0, 3);
    this.points.push(...place);
    this.normals.push(...normalize(apply(this.matrix, normal, 0)));
    this.paint.push(...color);
    this.finish.push(metal, rough, glow, kind);
    this.hair.push(...apply(this.matrix, comb, 0).slice(0, 3), hair);
    this.skin.push(...(typeof this.bones === "function" ? this.bones(place) : this.bones));
  }

  ball([rx, ry, rz], material, detail = 32) {
    return this.shape(detail, Math.round(detail * 0.7), (u, v) => {
      const [a, b] = [u * Math.PI * 2, (v - 0.5) * Math.PI];
      return [rx * Math.cos(b) * Math.sin(a), ry * Math.sin(b), rz * Math.cos(b) * Math.cos(a)];
    }, material);
  }

  /** A tube with round ends along a curve: `path(t)` gives the place, `radius(t)` the thickness. */
  tube(path, radius, material, detail = 14, rows = 24) {
    const frame = (t) => {
      const along = normalize(minus(path(Math.min(1, t + 1e-3)), path(Math.max(0, t - 1e-3))));
      const side = normalize(cross(Math.abs(along[1]) > 0.94 ? [0, 0, 1] : [0, 1, 0], along));
      return [along, side, cross(along, side)];
    };
    return this.shape(detail, rows, (u, v) => {
      const [, side, up] = frame(v);
      const [c, s, r, p] = [Math.cos(u * Math.PI * 2), Math.sin(u * Math.PI * 2), radius(v), path(v)];
      return p.map((value, axis) => value + r * (side[axis] * c + up[axis] * s));
    }, typeof material === "function" ? (point, u, v, normal) => material(point, u, v, normal, frame(v)[0]) : material, path);
  }

  done() {
    const mesh = { index: new Uint32Array(this.index) };
    for (const name of ["points", "normals", "paint", "finish", "skin", "hair"]) mesh[name] = new Float32Array(this[name]);
    return mesh;
  }
}

/** A smooth curve through points, travelled at an even speed. */
export function curve(points) {
  const at = (x) => {
    const index = Math.min(points.length - 2, Math.floor(x));
    const t = x - index;
    const [a, b, c, d] = [-1, 0, 1, 2].map((offset) => points[Math.min(points.length - 1, Math.max(0, index + offset))]);
    return b.map((_, axis) => 0.5 * (2 * b[axis] + (c[axis] - a[axis]) * t + (2 * a[axis] - 5 * b[axis] + 4 * c[axis] - d[axis]) * t * t + (3 * b[axis] - a[axis] - 3 * c[axis] + d[axis]) * t ** 3));
  };
  const steps = 200;
  const lengths = [0];
  for (let index = 1; index <= steps; index++) {
    const [a, b] = [index - 1, index].map((step) => at((step / steps) * (points.length - 1)));
    lengths.push(lengths[index - 1] + Math.hypot(...minus(a, b)));
  }
  return (t) => {
    const wanted = Math.min(1, Math.max(0, t)) * lengths[steps];
    let index = lengths.findIndex((length) => length >= wanted);
    index = Math.max(1, index);
    const inside = (wanted - lengths[index - 1]) / (lengths[index] - lengths[index - 1] || 1);
    return at(((index - 1 + inside) / steps) * (points.length - 1));
  };
}
