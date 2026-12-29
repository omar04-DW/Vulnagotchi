// The forest where the panda lives: what it feels, how it moves, and the weather, which
// follows the protection of the computer.

import { apply, clamp, ease, grow, identity, mix, multiply, smooth, turnY } from "./math.js";
import { Siege } from "./siege.js";
import { BONE, BONES, KIND, RINGS, between, panda, ringPlace, skeleton } from "./panda.js";
import { Renderer } from "./renderer.js";
import { Sculpt, curve } from "./sculpt.js";

const wave = (time, speed, shift = 0) => Math.sin(time * speed + shift);

/** The stone where the panda sits, covered with moss. */
function ground(fineness) {
  const mesh = new Sculpt(fineness);
  const bumps = (x, z) => 0.05 * Math.sin(x * 2.1 + 1) * Math.cos(z * 2.4) + 0.025 * Math.sin(x * 5.3 + z * 3.1);
  mesh.shape(140, 60, (u, v) => {
    const a = u * Math.PI * 2;
    const r = 12 * v ** 1.9;
    const [x, z] = [r * Math.sin(a), r * Math.cos(a)];
    return [x, bumps(x, z) * (0.4 + smooth(0.6, 2.5, r) * 2.2) - 0.03 - 0.02 * r * r * smooth(0, -3, z), z];
  }, { color: [0.1, 0.16, 0.04], rough: 0.95, kind: KIND.moss, hair: 0.09, comb: [0.25, 0.5, 0.2] }, () => [0, -3, 0]);
  return mesh.done();
}

const TAIL = 10;
const tailPose = (bend) => Array.from({ length: TAIL }, (_, index) => bend(index / (TAIL - 1), index));

/** What the body does for each mood. Angles are in radians. */
const POSES = {
  happy: { head: [-0.04, 0, 0.1], brow: 0.05, jaw: [0.12], armL: [0, 0, 0], armR: [0, 0, 0], shut: 0.02, droop: 0 },
  calm: { head: [0.02, 0, 0.05], jaw: [0], shut: 0.14, droop: 0.12 },
  sick: { head: [0.3, 0.05, 0.2], jaw: [0.05], chest: [0.16, 0, 0.03], earL: [0, 0, -0.45], earR: [0, 0, 0.45], brow: -0.3, shut: 0.5, droop: 0.84 },
  petted: { head: [-0.1, 0.05, 0.16], jaw: [0.14], brow: 0.12, chest: [0, 0, 0.03], earL: [0, 0, -0.16], earR: [0, 0, 0.16], shut: 0.9, droop: 0 },
  // A frightened red panda stands up with both arms in the air to look bigger.
  scared: { hips: [0, 0, 0, 0, 0.1, 0], chest: [-0.12], head: [0.02, 0, 0], jaw: [0.34], armL: [-2.2, 0.15, 0.95], armR: [-2.2, -0.15, -0.95], handL: [-0.35, 0, 0.15], handR: [-0.35, 0, -0.15], earL: [0.1, 0, -0.2], earR: [0.1, 0, 0.2], brow: -0.12, shut: -0.12, droop: 0.05 },
  // On four legs, one front paw with the opposite back paw.
  walk: { head: [0.05], shut: 0.03, droop: 0, stance: 1 },
  asleep: { head: [0.42, 0.2, 0.28], chest: [0.2, 0, 0.05], earL: [0, 0, -0.2], earR: [0, 0, 0.2], shut: 1, droop: 0.85 },
};

/** The weather of each mood. */
const SKIES = {
  happy: { sun: [2.1, 1.3, 0.66], sky: [0.4, 0.42, 0.38], ground: [0.13, 0.12, 0.05], fog: [0.1, 0.105, 0.055], glow: [1, 0.55, 0.16], rain: 0, wind: 0.05, dull: 0 },
  calm: { sun: [1.4, 1.02, 0.68], sky: [0.38, 0.41, 0.4], ground: [0.1, 0.11, 0.06], fog: [0.09, 0.1, 0.075], glow: [1, 0.58, 0.2], rain: 0, wind: 0.05, dull: 0.05 },
  sick: { sun: [0.3, 0.36, 0.42], sky: [0.36, 0.43, 0.48], ground: [0.07, 0.09, 0.08], fog: [0.065, 0.085, 0.092], glow: [1, 0.45, 0.12], rain: 1, wind: 0.08, dull: 0.5 },
  scared: { sun: [0.62, 0.26, 0.18], sky: [0.27, 0.27, 0.36], ground: [0.09, 0.05, 0.05], fog: [0.075, 0.055, 0.065], glow: [1.2, 0.12, 0.06], rain: 1, wind: 0.2, dull: 0.2 },
  asleep: { sun: [0.24, 0.33, 0.55], sky: [0.2, 0.26, 0.4], ground: [0.04, 0.06, 0.07], fog: [0.045, 0.065, 0.095], glow: [0.9, 0.5, 0.18], rain: 0, wind: 0.02, dull: 0.1 },
};

/** How long it talks once a sentence has begun. */
const mouth = (time) => Math.max(0, wave(time, 13) * 0.6 + wave(time, 8.3) * 0.5) * 0.3;

export class Forest {
  constructor(canvas, renderer = new Renderer(canvas)) {
    this.canvas = canvas;
    this.renderer = renderer;
    const { software } = this.renderer;
    const fineness = software ? 0.45 : 0.8;
    const body = panda(fineness);
    this.panda = { fur: this.renderer.upload(body.fur), solid: this.renderer.upload(body.hard) };
    const floor = ground(fineness);
    // Its triangles are laid the other way round: only the side that is seen is painted.
    this.ground = { fur: this.renderer.upload({ ...floor, index: floor.index.slice().reverse() }) };
    this.still = software || matchMedia("(prefers-reduced-motion: reduce)").matches;
    const grains = new Float32Array(4 * 900);
    for (let index = 0; index < grains.length; index += 4) grains.set([(Math.random() - 0.5) * 9, Math.random() * 5 - 0.4, (Math.random() - 0.6) * 7, Math.random()], index);
    this.grains = this.renderer.grains(grains);
    this.time = 0;
    this.mood = "happy";
    this.pose = structuredClone(POSES.happy);
    this.sky = structuredClone(SKIES.happy);
    this.rings = new Array(RINGS).fill(1);
    this.lit = [...this.rings];
    this.pointer = [0, 0];
    this.gaze = [0, 0];
    this.turn = 0.12;
    this.scale = 1;
    /** The ring that the camera looks at, the one under the mouse, and how much the panda is stroked. */
    this.near = null;
    this.hot = null;
    this.petted = 0;
    /** From 0, a baby, to 1, an adult. `age` follows it slowly. */
    this.growth = 0;
    this.age = null;
    this.eye = null;
    this.hearts = [];
    /** An attack to play around the panda, the time left to talk, and how scared it still is. */
    this.attack = null;
    this.siege = new Siege(this.renderer);
    this.talking = 0;
    this.fright = 0;
    addEventListener("pointermove", (event) => { this.pointer = [(event.clientX / innerWidth) * 2 - 1, 1 - (event.clientY / innerHeight) * 2]; });
  }

  settle() {
    this.pose = structuredClone(POSES[this.mood]);
    this.sky = structuredClone(SKIES[this.mood] ?? SKIES.happy);
    this.lit = [...this.rings];
  }

  /** What is at this place of the screen: a ring, "panda", or nothing. From 0 to 1, from the top left. */
  at(x, y) {
    if (!this.places) return null;
    const [width, height] = this.renderer.size;
    const far = this.places.rings.map(({ x: a, y: b }) => Math.hypot((a - x) * width, (b - y) * height));
    const ring = far.indexOf(Math.min(...far));
    if (far[ring] < height * 0.03 * (this.near === null ? 1 : 1.8)) return ring;
    const { head, belly } = this.places;
    return Math.hypot((head.x - x) * width, (head.y - y) * height) < head.size * height || Math.hypot((belly.x - x) * width, (belly.y - y) * height) < belly.size * height ? "panda" : null;
  }

  /** One stroke of the mouse. */
  pet(amount) {
    this.petted = Math.min(1.8, this.petted + amount);
    if (this.petted > 0.5 && this.hearts.length < 14 && Math.random() < 0.12) this.hearts.push({ x: (Math.random() - 0.5) * 1.1, y: 2.1 + Math.random() * 0.2, z: 0.5, age: 0, sway: Math.random() * 6 });
  }

  /** @param view { shift, light, shadeLeft, dive }: `dive` goes from 0 to 1 when the camera enters the head */
  frame(dt, { shift = 0, light = 1, shadeLeft = 0, dive = 0 } = {}) {
    const { time, renderer } = this;
    const width = Math.round(this.canvas.clientWidth * this.scale);
    const height = Math.round(this.canvas.clientHeight * this.scale);
    if (!width || !height) return;
    renderer.resize(width, height);
    const blend = 1 - Math.exp(-3.2 * dt);
    this.petted = Math.max(0, this.petted - dt * 0.7);
    this.siege.update(this.attack, dt);
    this.fright = this.siege.struck ? 1.4 : Math.max(0, this.fright - dt);
    this.talking = Math.max(0, this.talking - dt);
    const happy = this.petted > 0.45 && this.mood !== "asleep";
    this.pose = between(this.pose, POSES[this.fright ? "scared" : happy ? "petted" : this.mood], this.fright ? 1 - Math.exp(-9 * dt) : blend);
    this.sky = between(this.sky, SKIES[this.mood] ?? SKIES.happy, 1 - Math.exp(-1.4 * dt));
    this.lit = this.lit.map((value, index) => ease(value, this.rings[index] * (index === this.hot ? 1.7 : 1) + (index === this.hot ? 0.25 : 0), 7, dt));
    this.gaze = this.gaze.map((value, axis) => ease(value, this.pointer[axis], 5, dt));

    this.age = this.age === null ? this.growth : ease(this.age, this.growth, 2.4, dt);

    const { pose, sky } = this;
    const asleep = this.mood === "asleep";
    const shake = this.mood === "scared" ? 0.012 : 0;
    const breath = wave(time, asleep ? 1.1 : this.mood === "scared" ? 5 : 1.9);
    // It blinks now and then, sometimes twice.
    const blinkAt = time % 4.3;
    const blink = asleep ? 0 : Math.max(1 - Math.abs(blinkAt - 0.12) / 0.1, time % 12.9 > 8 ? 1 - Math.abs(blinkAt - 0.42) / 0.1 : 0, 0);
    const look = asleep ? [0, 0] : this.gaze;
    const plus = (a = [], b) => b.map((value, index) => (a[index] ?? 0) + value);
    const twitch = Math.max(0, wave(time, 0.7, 2) - 0.96) * 8 * wave(time, 34);
    const droop = pose.droop ?? 0;
    const stance = smooth(0, 1, pose.stance ?? 0);
    const step = (shift) => { const a = time * 7 + shift; return [0.42 * Math.sin(a) * stance, 0, 0, 0, 0.09 * Math.max(0, Math.cos(a)) * stance]; };
    const body = {
      ...pose,
      jaw: plus(pose.jaw, [this.talking > 0 ? mouth(time) : 0]),
      breath: 0.012 + 0.012 * breath,
      hips: plus(pose.hips, [0, 0.05 * wave(time, 7) * stance, 0.012 * wave(time, 0.9), shake * wave(time, 47), 0.02 * wave(time, 14) * stance, 0]),
      chest: plus(pose.chest, [0.01 * breath, 0.03 * look[0], 0.015 * wave(time, 0.9)]),
      head: plus(pose.head, [-0.13 * look[1] - 0.012 * breath, 0.3 * look[0] - 0.08, 0.04 * wave(time, 0.6)]),
      earL: plus(pose.earL, [0, 0, twitch * 0.1]),
      earR: plus(pose.earR, [0, 0, -Math.max(0, wave(time, 0.53) - 0.97) * 6 * wave(time, 30)]),
      armL: plus(plus(pose.armL, step(0)), [0.02 * breath, 0, shake * 4 * wave(time, 40), 0, 0]),
      armR: plus(plus(pose.armR, step(Math.PI)), [0.02 * breath, 0, shake * 4 * wave(time, 43), 0, 0]),
      legL: step(Math.PI + 0.35),
      legR: step(0.35),
      lids: [0, 1].map(() => clamp(Math.max(pose.shut ?? 0, blink), -0.15, 1)),
      tail: tailPose((t, index) => {
        const lively = (1 - droop * 0.8) * (this.mood === "happy" || stance ? 1 : 0.6);
        const sway = wave(time, 1.5, -index * 0.42) * 0.055 * lively;
        // Healthy, it stands beside the body. Tired, it falls on the moss.
        const fall = [0, 0, -0.5, -0.62, -0.42, -0.1, 0, 0, 0, 0][index] * droop;
        const curl = [0, 0, 0, 0.12, 0.34, 0.42, 0.42, 0.4, 0.34, 0.2][index] * droop;
        return [sway * 0.5 + curl, sway * 0.4, sway + fall];
      }),
    };
    const beat = Math.max(0, wave(time, this.mood === "scared" ? 9 : 4.2)) ** 6;
    const narrow = clamp((1.25 - width / height) / 0.6);
    const drift = [0.05 * wave(time, 0.23), 0.03 * wave(time, 0.31)];
    const bones = skeleton(body, stance, this.age);
    const model = multiply(turnY(this.turn), grow(mix(0.9, 1.1, this.age)));
    const world = (bone, place) => apply(multiply(model, [...bones.subarray(bone * 16, bone * 16 + 16)]), place).slice(0, 3);
    const rings = Array.from({ length: RINGS }, (_, index) => { const { place, bone } = ringPlace(index); return world(bone, place); });

    // Three places for the camera: before the panda, close to a ring, or on its way into the head.
    const forehead = world(BONE.head, [0, 1.86, 0.55]);
    const ring = this.near === null ? null : rings[this.near];
    const siege = this.attack && !ring;
    const from = siege ? [0.28, 1.9, this.wide ?? 10.2] : ring ? [ring[0] + mix(1.5, 0.4, smooth(0, 5, this.near)), ring[1] + 0.35, ring[2] + 3.1 + narrow] : [0.25, 1.75, this.away ? Math.max(8.8, 8 * this.away) : 8.2 + narrow * 2.6];
    const to = siege ? [0.28, 1.35 + (this.lift ? -0.15 * (this.wide ?? 10.2) : 0), 0] : ring ? ring : [0.25, 1.2 + (this.lift ?? 0), 0];
    this.eye = this.eye ? this.eye.map((value, axis) => ease(value, from[axis], 3, dt)) : from;
    this.aim = this.aim ? this.aim.map((value, axis) => ease(value, to[axis], 3.4, dt)) : to;
    const t = dive * dive * (3 - 2 * dive);
    const eye = [this.eye[0] + drift[0] + look[0] * 0.12, this.eye[1] + drift[1] + look[1] * 0.06, this.eye[2]].map((value, axis) => mix(value, forehead[axis] + (axis === 2 ? 0.45 : 0), t));
    const target = this.aim.map((value, axis) => mix(value, forehead[axis], smooth(0, 0.5, dive)));

    for (const heart of this.hearts) heart.age += dt;
    this.hearts = this.hearts.filter(({ age }) => age < 1.7);
    // Seen from far away, the ground still goes beyond the picture.
    const wide = Math.max(1, eye[2] / 13);
    // More layers when the camera is close enough to see between the hairs.
    renderer.layers = renderer.software ? 12 : Math.round(20 + 5 * clamp(Math.max(dive * 2, (6.2 - eye[2]) / 2.4)));
    renderer.draw(
      [{ ...this.panda, stance, bones, model }, { ...this.ground, thick: 0.4, bones: this.rest ??= ident(), model: grow(wide, 1, wide) }],
      {
        eye, target, angle: 0.56, shift: shift * (1 - t),
        sun: [3.4, 5.6, -3.4], sunTarget: [0.3, 0.9, 0], time, grains: this.grains, rain: sky.rain, light, shadeLeft, hearts: this.hearts,
        over: (view, eye, high) => this.siege.draw(view, eye, high, time, shadeLeft ? renderer.words : -1),
        values: { uSunColor: sky.sun, uSky: sky.sky, uGround: sky.ground, uFog: sky.fog, uMist: 0.1 * Math.min(1, 6.9 / eye[2]) ** 2, uGlow: sky.glow, uWind: sky.wind * (0.7 + 0.5 * wave(time, 0.4)), uDull: sky.dull * (1 - 0.6 * Math.min(1, this.petted)), uWet: sky.rain * 0.75, uRings: new Float32Array(this.lit), uBeat: beat, uGaze: look },
      },
    );
    const screen = (place) => { const [x, y, , w] = apply(renderer.view, place); return { x: x / w * 0.5 + 0.5, y: 0.5 - y / w * 0.5, size: 1.75 / w }; };
    this.places = { rings: rings.map(screen), head: screen(world(BONE.head, [0, 1.62, 0.1])), belly: screen(world(BONE.chest, [0, 0.6, 0.2])), top: screen(world(BONE.head, [0, 2.42, 0])), feet: screen(world(0, [0, -0.12, 0.7])) };
  }
}

function ident() {
  const out = new Float32Array(BONES * 16);
  for (let index = 0; index < BONES; index++) out.set(identity(), index * 16);
  return out;
}

export { POSES, SKIES, curve, mix };
