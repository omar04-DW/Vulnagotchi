// The baby red panda. All of it is computed, there is no 3D file. The ten light rings
// of its tail are the ten protections of the computer.

import { chain, clamp, grow, identity, mix, move, multiply, normalize, smooth, turnX, turnY, turnZ } from "./math.js";
import { Sculpt, curve } from "./sculpt.js";

export const RINGS = 10;

/** Kinds of surface, drawn differently by the shader. */
export const KIND = { plain: 0, tail: 1, eye: 2, light: 3, moss: 4, stone: 5 };

const TAIL_BONES = 10;
export const BONE = { hips: 0, chest: 1, head: 2, earL: 3, earR: 4, armL: 5, handL: 6, armR: 7, handR: 8, legL: 9, legR: 10, eyeL: 11, eyeR: 12, lidL: 13, lidR: 14, jaw: 15, tail: 16 };
export const BONES = BONE.tail + TAIL_BONES;

const RUST = [0.4, 0.092, 0.024];
const FLAME = [0.6, 0.2, 0.055];
const EMBER = [0.15, 0.032, 0.014];
const SOOT = [0.034, 0.017, 0.012];
const CREAM = [0.8, 0.66, 0.48];
const SNOW = [0.88, 0.8, 0.68];

const blend = (a, b, t) => a.map((value, axis) => mix(value, b[axis], t));
const away = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
/** 1 at the place, 0 beyond the size, soft in between. */
const spot = (point, place, size, soft = 0.4) => 1 - smooth(size * (1 - soft), size, away(point, place));
const mirror = ([x, y, z]) => [Math.abs(x), y, z];

function stroke(point, a, b, size) {
  const line = b.map((value, axis) => value - a[axis]);
  const t = clamp(line.reduce((sum, value, axis) => sum + value * (point[axis] - a[axis]), 0) / line.reduce((sum, value) => sum + value * value, 0));
  return spot(point, a.map((value, axis) => value + line[axis] * t), size);
}

/** Two bodies with the same points: one sits, the other stands on four legs. */
const HEADS = [[0, 1.62, 0.1], [0, 1.17, 0.9]];
const EYE = normalize([0.4, -0.02, 0.91]);
const EYE_SIZE = 0.126;
/** How much each eye looks to its own side. */
const TURNED = 0.12;

/** Where the tail rests: out from behind, then up beside the body, so that every ring is seen. */
const TAILS = [curve([[0, 0.26, -0.4], [0.42, 0.17, -0.62], [0.92, 0.26, -0.6], [1.26, 0.66, -0.42], [1.34, 1.16, -0.28], [1.18, 1.64, -0.2], [1.12, 2.06, -0.14], [1.3, 2.38, -0.1]]), curve([[0, 0.7, -0.72], [0, 0.66, -1.1], [0, 0.5, -1.55], [0, 0.4, -2.0], [0, 0.46, -2.5], [0, 0.68, -2.95], [0, 0.98, -3.25]])];

/** The middle of a light ring, sitting, and the bone that carries it. */
export const ringPlace = (ring) => {
  const t = 0.05 + (0.93 * (ring + 0.7)) / RINGS;
  return { place: TAILS[0](t), bone: BONE.tail + Math.round(clamp(t * TAIL_BONES - 0.5, 0, TAIL_BONES - 1)) };
};

const headSize = (d) => {
  const m = mirror(d);
  const bump = (place, width) => Math.exp(-((away(m, normalize(place)) / width) ** 2));
  return 1 + 0.1 * bump([0.82, -0.32, 0.4], 0.5) + 0.3 * bump([0, -0.27, 1], 0.27) + 0.08 * bump([0.14, -0.36, 1], 0.2) - 0.08 * bump(EYE, 0.19) + 0.05 * bump([0.36, 0.34, 0.85], 0.28) - 0.04 * bump([0, 0.2, 1], 0.25);
};

const facing = (u, v) => {
  const [a, b] = [u * Math.PI * 2, (v - 0.5) * Math.PI];
  return [Math.cos(b) * Math.sin(a), Math.sin(b), Math.cos(b) * Math.cos(a)];
};
const onHead = (d, lift = 1) => [0.69, 0.585, 0.565].map((size, axis) => d[axis] * size * headSize(d) * lift);

function face(d) {
  const m = mirror(d);
  let color = blend(RUST, FLAME, smooth(0.1, 0.8, d[1]) * 0.8);
  color = blend(color, EMBER, spot(m, normalize([0, 0.55, 0.9]), 0.42, 0.9) * 0.35);
  let hair = 0.12 + 0.13 * smooth(0.4, 0.95, m[0]) * smooth(0.6, -0.1, d[1]);
  // The white mask: cheeks, eyebrows and muzzle.
  const cheek = Math.max(spot(m, normalize([0.84, -0.12, 0.52]), 0.36, 0.6), spot(m, normalize([0.78, -0.46, 0.5]), 0.36, 0.6), spot(m, normalize([0.7, 0.1, 0.72]), 0.17, 0.8));
  color = blend(color, SNOW, cheek);
  color = blend(color, SNOW, spot(m, normalize([0.33, 0.33, 0.88]), 0.17, 0.8) * 0.92);
  const muzzle = Math.max(spot(m, normalize([0, -0.2, 1]), 0.27, 0.55), spot(m, normalize([0.14, -0.36, 0.95]), 0.27, 0.5));
  color = blend(color, SNOW, muzzle);
  // The two dark tears that run from the eyes to the corners of the mouth.
  color = blend(color, blend(RUST, EMBER, 0.45), stroke(m, normalize([0.45, -0.1, 0.88]), normalize([0.5, -0.74, 0.6]), 0.2) * (1 - muzzle * 0.8));
  color = blend(color, SOOT, smooth(-0.62, -0.86, d[1]));
  const eye = away(m, EYE);
  color = blend(color, SOOT, 1 - smooth(0.19, 0.25, eye));
  hair = mix(hair, 0.045, Math.max(muzzle, 1 - smooth(0.2, 0.42, eye)));
  hair *= smooth(0.17, 0.25, eye);
  // Hair leaves from the nose and lies back.
  const nose = normalize([0, -0.12, 1]);
  const out = d.map((value, axis) => value - nose[axis]);
  return { color, hair, rough: 0.5, comb: normalize([out[0], out[1] - 0.25 * m[0], out[2]]) };
}

/** @param fineness lower on a computer without graphics card */
export function panda(fineness = 1) {
  const [sitting, standing] = [build(fineness, 0), build(fineness, 1)];
  for (const part of ["fur", "hard"]) Object.assign(sitting[part], { points2: standing[part].points, normals2: standing[part].normals, hair2: standing[part].hair });
  return sitting;
}

/** The bamboo that it holds in its left hand to eat, or to thank. */
export function bamboo(fineness = 1) {
  const stick = new Sculpt(fineness);
  const [low, high] = [[0.6, -0.16, 0.56], [-0.4, 0.16, 0.9]];
  const along = (t) => low.map((value, axis) => mix(value, high[axis], t));
  stick.on(BONE.handL);
  stick.tube(along, (t) => 0.05 + 0.014 * Math.exp(-260 * (((t * 4) % 1) - 0.5) ** 2), (_, u, v) => ({ color: blend([0.07, 0.17, 0.025], [0.2, 0.3, 0.06], smooth(0.2, 1, v)), rough: 0.35 }), 12, 60);
  // Long thin leaves near the tip
  for (const [start, dx, dy, dz] of [[0.72, -0.16, 0.36, 0.1], [0.84, -0.34, 0.2, 0.04], [0.97, -0.36, -0.1, 0.14], [0.8, 0.02, -0.3, 0.2], [0.95, -0.2, 0.36, 0.2]]) {
    const root = along(start);
    const leaf = curve([root, [root[0] + dx * 0.5, root[1] + dy * 0.6, root[2] + dz * 0.6], [root[0] + dx, root[1] + dy * 0.85, root[2] + dz]]);
    stick.tube(leaf, (t) => 0.066 * Math.sin(Math.PI * Math.min(1, t * 0.9 + 0.1)) ** 0.8, { color: [0.05, 0.19, 0.03], rough: 0.6 }, 8, 14);
  }
  return stick.done();
}

function build(fineness, stands) {
  const [HEAD, tailPath] = [HEADS[stands], TAILS[stands]];
  const pick = (sitting, standing) => (stands ? standing : sitting);
  // How far along the shape we are: the bones that pull a point must not depend on the body.
  let along = 0;
  const fur = new Sculpt(fineness);
  const hard = new Sculpt(fineness);

  // ---- body: a pear, darker underneath
  const trunk = (v) => {
    const y = 0.06 + v * 1.2;
    const round = Math.sqrt(Math.max(0, 1 - (2 * v - 1) ** 6));
    return [y, round * mix(0.55, 0.33, smooth(0.2, 1, v)), 0.02 - 0.05 * Math.sin(v * Math.PI)];
  };
  const barrel = (v) => [0.64 + 0.05 * v, Math.sqrt(Math.max(0, 1 - (2 * v - 1) ** 6)) * (0.36 + 0.07 * Math.sin(v * 2.6)), mix(-0.78, 0.66, v)];
  fur.on(() => [BONE.hips, BONE.chest, smooth(0.24, 0.74, along)]);
  fur.shape(80, 48, (u, v) => {
    const a = u * Math.PI * 2;
    const [y, r, z] = pick(trunk, barrel)(v);
    return stands ? [Math.sin(a) * r * 0.92, y - Math.cos(a) * r, z] : [Math.sin(a) * r, y, z + Math.cos(a) * r * 0.9];
  }, (point, u, v) => {
    along = v;
    const front = Math.cos(u * Math.PI * 2);
    const belly = smooth(0.15, 0.75, front);
    return { color: blend(blend(FLAME, RUST, smooth(1.1, 0.5, point[1])), SOOT, Math.max(belly, smooth(0.3, 0.08, point[1]))), hair: mix(0.21, 0.17, belly), comb: pick([point[0] * 0.3, -1, 0.1], [0, -0.45, -1]) };
  }, (v) => [0, pick(trunk, barrel)(v)[0], pick(trunk, barrel)(v)[2]]);

  // ---- head
  fur.on(BONE.head).at(move(...HEAD));
  fur.shape(150, 104, (u, v) => onHead(facing(u, v)), (_, u, v) => face(facing(u, v)));
  // The chin moves alone, for yawns and coughs.
  fur.on(BONE.jaw).at(move(0, HEAD[1] - 0.27, HEAD[2] + 0.45));
  fur.ball([0.13, 0.062, 0.13], { color: SNOW, hair: 0.035, comb: [0, -0.4, -1] }, 28);

  // ---- ears: big, white on the edge, dark inside
  for (const side of [1, -1]) {
    fur.on(side > 0 ? BONE.earL : BONE.earR).at(chain(move(side * 0.47, HEAD[1] + 0.44, HEAD[2] - 0.06), turnZ(-side * 0.5), turnY(side * 0.25), turnX(-0.1)));
    fur.shape(56, 36, (u, v) => {
      const [x, y, z] = facing(u, v);
      const cup = z > 0 ? 0.35 - 0.9 * (1 - Math.min(1, Math.hypot(x, y) * 1.05)) : 1;
      return [x * 0.24 * (1 - 0.5 * smooth(-0.1, 1.05, y)), y * 0.27 + 0.02, z * 0.085 * cup];
    }, (_, u, v) => {
      const [x, y, z] = facing(u, v);
      const edge = Math.hypot(x, y);
      const front = smooth(-0.35, 0.1, z);
      const inside = front * (1 - smooth(0.62, 0.8, edge));
      const color = blend(blend(RUST, SNOW, smooth(0.66, 0.86, edge) * smooth(-0.75, -0.2, z)), SOOT, inside);
      return { color, hair: mix(0.06 + 0.075 * smooth(0.55, 1, edge), 0.045, inside), comb: [x, y + 0.3, front * 0.4] };
    });
  }

  // ---- arms, almost black, with round paws
  for (const side of [1, -1]) {
    const [arm, hand] = side > 0 ? [BONE.armL, BONE.handL] : [BONE.armR, BONE.handR];
    const path = pick(curve([[side * 0.29, 1.0, 0.1], [side * 0.4, 0.74, 0.24], [side * 0.33, 0.4, 0.46], [side * 0.2, 0.1, 0.62]]), curve([[side * 0.24, 0.76, 0.42], [side * 0.29, 0.5, 0.48], [side * 0.28, 0.26, 0.43], [side * 0.27, 0.09, 0.54]]));
    fur.on(() => [arm, hand, smooth(0.42, 0.66, along)]);
    fur.tube(path, (t) => mix(0.17, 0.115, smooth(0, 0.6, t)) * Math.sqrt(clamp(1 - (2 * t - 1) ** 10)) + 0.035 * smooth(0.75, 0.95, t) * Math.sqrt(clamp(1 - t ** 16)),
      (_, u, v, normal, forward) => { along = v; return { color: blend(RUST, SOOT, smooth(0.08, 0.35, v)), hair: mix(0.15, 0.065, smooth(0.45, 0.92, v)), comb: forward }; }, 28, 32);
  }

  // ---- legs, sitting, soles toward us
  for (const side of [1, -1]) {
    fur.on(side > 0 ? BONE.legL : BONE.legR).at(pick(chain(move(side * 0.41, 0.3, 0.12), turnY(side * 0.35)), chain(move(side * 0.26, 0.47, -0.5), turnX(0.12))));
    fur.ball(pick([0.25, 0.27, 0.37], [0.19, 0.38, 0.28]), (point) => ({ color: blend(RUST, SOOT, smooth(0.02, 0.3, point[2])), hair: 0.15, comb: pick([side * 0.2, -0.8, 0.6], [0, -1, -0.3]) }), 44);
    fur.at(pick(chain(move(side * 0.55, 0.18, 0.5), turnY(side * 0.45), turnX(-0.3)), move(side * 0.28, 0.1, -0.42)));
    fur.ball(pick([0.155, 0.2, 0.115], [0.125, 0.1, 0.18]), (point) => ({ color: blend(SOOT, blend(CREAM, EMBER, 0.55), spot(point, [0, 0, 0.115], 0.16, 0.7) * 0.4), hair: 0.06, comb: [point[0], point[1] + 0.05, 0.05] }), 36);
  }

  // ---- tail
  const bend = (t) => clamp(t * TAIL_BONES - 0.5, 0, TAIL_BONES - 1);
  fur.on(() => { const x = bend(along); return [BONE.tail + Math.floor(x), BONE.tail + Math.min(TAIL_BONES - 1, Math.floor(x) + 1), x % 1]; });
  fur.tube(tailPath, (t) => mix(0.09, 0.15, smooth(0, 0.35, t)) * Math.sqrt(clamp(1 - Math.max(0, (t - 0.8) / 0.2) ** 2.4)), (_, u, v, normal, forward) => {
    along = v;
    return { color: RUST, hair: mix(0.12, 0.25, smooth(0, 0.35, v)), kind: KIND.tail, glow: v, comb: forward };
  }, 44, 150);

  // ---- eyes, eyelids, nose, mouth, whiskers
  for (const side of [1, -1]) {
    const [x, y, z] = onHead([EYE[0] * side, EYE[1], EYE[2]], 0.93);
    const place = [HEAD[0] + x, HEAD[1] + y, HEAD[2] + z];
    hard.on(side > 0 ? BONE.eyeL : BONE.eyeR).at(chain(move(...place), turnY(side * TURNED)));
    hard.ball([EYE_SIZE, EYE_SIZE * 1.04, EYE_SIZE * 0.8], { color: [0.09, 0.035, 0.015], rough: 0.06, kind: KIND.eye }, 40);
    fur.on(side > 0 ? BONE.lidL : BONE.lidR).at(chain(move(...place), turnY(side * TURNED)));
    fur.shape(30, 16, (u, v) => {
      const [a, b] = [(u - 0.5) * Math.PI, v * Math.PI * 0.62];
      const r = EYE_SIZE * 1.03;
      return [r * Math.sin(a), r * 1.03 * Math.cos(a) * Math.sin(b), -r * 0.8 * Math.cos(a) * Math.cos(b)];
    }, (_, u, v) => ({ color: blend(blend(RUST, SOOT, 0.72), SOOT, smooth(0.74, 0.9, v)), hair: 0.02 + 0.035 * smooth(0.93, 1, v), comb: [0, -1, 0.3] }));
  }
  const tip = onHead(normalize([0, -0.13, 1]), 1.03);
  hard.on(BONE.head).at(chain(move(tip[0], HEAD[1] + tip[1], HEAD[2] + tip[2]), turnX(0.25)));
  hard.shape(32, 22, (u, v) => {
    const [x, y, z] = facing(u, v);
    return [x * 0.088 * (1 + 0.3 * y), y * 0.056, z * 0.055];
  }, { color: [0.012, 0.01, 0.011], rough: 0.2 });
  const lip = (x, y) => { const d = normalize([x, y, 1]); const p = onHead(d, 1.075); return [p[0], p[1] + HEAD[1], p[2] + HEAD[2]]; };
  const line = { color: [0.02, 0.01, 0.01], rough: 0.5 };
  hard.on(BONE.head);
  hard.tube(curve([lip(0, -0.2), lip(0, -0.3), lip(0, -0.35)]), () => 0.0105, line, 8, 8);
  for (const side of [1, -1]) {
    hard.tube(curve([lip(0, -0.35), lip(side * 0.08, -0.39), lip(side * 0.17, -0.37), lip(side * 0.235, -0.3)]), (t) => 0.0115 * (1 - 0.6 * t), line, 8, 16);
    for (const [height, rise] of [[-0.2, 0.05], [-0.26, -0.02], [-0.31, -0.09]]) {
      const root = lip(side * 0.2, height);
      hard.tube(curve([root, [root[0] + side * 0.24, root[1] + rise, root[2] + 0.02], [root[0] + side * 0.44, root[1] + rise * 1.2 - 0.03, root[2] - 0.12]]), (t) => 0.0042 * (1 - 0.8 * t), { color: SNOW, rough: 0.4 }, 6, 14);
    }
  }
  hard.on(BONE.jaw).at(move(0, HEAD[1] - 0.235, HEAD[2] + 0.45));
  hard.ball([0.1, 0.03, 0.1], { color: [0.25, 0.04, 0.045], rough: 0.4 }, 24);

  // ---- the collar, and the small light that beats like a heart
  const ring = (radius, thickness, u, v) => { const [a, b] = [u * Math.PI * 2, v * Math.PI * 2]; return [(radius + thickness * Math.cos(b)) * Math.sin(a), thickness * 1.5 * Math.sin(b), (radius + thickness * Math.cos(b)) * Math.cos(a) * 0.94]; };
  hard.on(BONE.chest).at(pick(chain(move(0, 1.145, 0.02), turnX(0.2)), chain(move(0, 0.82, 0.6), turnX(0.95))));
  for (const [radius, thickness, material] of [[0.425, 0.03, { color: [0.05, 0.06, 0.065], metal: 0.7, rough: 0.35 }], [0.452, 0.011, { color: [1, 1, 1], kind: KIND.light, glow: 0.8 }]]) {
    hard.shape(64, 12, (u, v) => ring(radius, thickness, u, v), material);
  }
  hard.at(pick(chain(move(0, 1.055, 0.49), turnX(-0.1)), chain(move(0, 0.5, 0.83), turnX(0.25))));
  hard.shape(40, 20, (u, v) => {
    const [x, y, z] = facing(u, v);
    // A heart: two rounds above, a point below.
    return [x * 0.085, (y + 0.42 * Math.abs(x) ** 0.8 - 0.1) * 0.08, z * 0.036];
  }, { color: [1, 1, 1], kind: KIND.light, glow: 2.2 });

  return { fur: fur.done(), hard: hard.done() };
}

/** Where each joint is, in one body or the other. */
export const PIVOTS = [0, 1].map((stands) => {
  const [head, pick] = [HEADS[stands], (sitting, standing) => (stands ? standing : sitting)];
  const eye = (side) => { const [x, y, z] = onHead([EYE[0] * side, EYE[1], EYE[2]], 0.93); return [x, head[1] + y, head[2] + z]; };
  const both = (name, [x, y, z]) => ({ [`${name}L`]: [x, y, z], [`${name}R`]: [-x, y, z] });
  return {
    hips: pick([0, 0.2, 0], [0, 0.66, -0.45]), chest: pick([0, 0.55, 0], [0, 0.68, 0.05]), head: pick([0, 1.12, 0.02], [0, 0.86, 0.58]),
    ...both("ear", [0.4, head[1] + 0.36, head[2] - 0.06]), ...both("arm", pick([0.33, 1.0, 0.1], [0.25, 0.74, 0.42])), ...both("hand", pick([0.38, 0.62, 0.32], [0.285, 0.36, 0.45])),
    ...both("leg", pick([0.36, 0.25, 0], [0.26, 0.66, -0.5])), jaw: [0, head[1] - 0.2, head[2] + 0.2],
    eyeL: eye(1), eyeR: eye(-1), lidL: eye(1), lidR: eye(-1),
    tail: Array.from({ length: TAIL_BONES }, (_, index) => TAILS[stands](index / TAIL_BONES)),
  };
});

const PARENT = { chest: "hips", head: "chest", earL: "head", earR: "head", armL: "chest", armR: "chest", handL: "armL", handR: "armR", legL: "hips", legR: "hips", eyeL: "head", eyeR: "head", lidL: "head", lidR: "head", jaw: "head" };

/**
 * Turns a pose into the matrices of the bones.
 * @param pose { hips: [x, y, z angles, then a move], …, tail: [[x, y, z]…], breath }
 * @param stance 0 sitting, 1 standing on four legs, or anything between
 */
/** `growth` goes from 0, a baby with a big head and a short tail, to 1, an adult. */
export function skeleton(pose, stance = 0, growth = 0) {
  const PIVOT = between(PIVOTS[0], PIVOTS[1], stance);
  const out = new Float32Array(BONES * 16);
  const done = {};
  const set = (index, matrix) => out.set(matrix, index * 16);
  const joint = (parent, pivot, [x = 0, y = 0, z = 0, dx = 0, dy = 0, dz = 0] = [], size = 1) =>
    chain(parent, move(pivot[0] + dx, pivot[1] + dy, pivot[2] + dz), turnY(y), turnX(x), turnZ(z), ...(size === 1 ? [] : [grow(size)]), move(-pivot[0], -pivot[1], -pivot[2]));
  for (const name of ["hips", "chest", "head", "earL", "earR", "armL", "handL", "armR", "handR", "legL", "legR", "eyeL", "eyeR", "jaw"]) {
    done[name] = joint(done[PARENT[name]] ?? identity(), PIVOT[name], pose[name], name === "chest" ? 1 + (pose.breath ?? 0) : name === "head" ? mix(1.03, 0.84, growth) : 1);
    set(BONE[name], done[name]);
  }
  // An eyelid slides in the socket: it turns the way the eye looks out, not the way the head does.
  for (const [name, side, shut] of [["lidL", 1, pose.lids?.[0] ?? 0], ["lidR", -1, pose.lids?.[1] ?? 0]]) {
    const p = PIVOT[name];
    set(BONE[name], chain(done.head, move(...p), turnY(side * TURNED), turnZ(side * (pose.brow ?? 0)), turnX(mix(-0.35, 1.5, shut)), turnY(-side * TURNED), move(-p[0], -p[1], -p[2])));
  }
  let parent = done.hips;
  for (let index = 0; index < TAIL_BONES; index++) {
    parent = joint(parent, PIVOT.tail[index], pose.tail?.[index], index ? 1 : mix(0.92, 1.1, growth));
    set(BONE.tail + index, parent);
  }
  return out;
}

export const between = (a, b, t) => {
  if (typeof a === "number" || typeof b === "number") return mix(a ?? 0, b ?? 0, t);
  if (Array.isArray(a) || Array.isArray(b)) return Array.from({ length: Math.max(a?.length ?? 0, b?.length ?? 0) }, (_, index) => between(a?.[index], b?.[index] ?? (Array.isArray(a?.[index]) ? [] : 0), t));
  return Object.fromEntries([...new Set([...Object.keys(a ?? {}), ...Object.keys(b ?? {})])].map((key) => [key, between(a?.[key], b?.[key], t)]));
};

export { multiply };
