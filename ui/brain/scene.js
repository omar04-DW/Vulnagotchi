// Inside the head of the panda. Its tasks are cells tied together in the order of time: the
// first one is the closest to us. Its memories float around them.

import { apply, ease, lookAt, mix, multiply, perspective, smooth } from "../forest/math.js";
import { compile, invert } from "../forest/renderer.js";
import { dice, neuron, thread } from "./neuron.js";
import { CELL, LAMPS, SPECK, WALL } from "./shaders.js";

const STEP = 2.5;
const AIR = { uFog: [0.018, 0.012, 0.022], uRim: [0.15, 0.2, 0.27], uTissue: [0.4, 0.165, 0.15] };

/** The colour, the strength and the rhythm of a task. */
const LOOKS = {
  now: { tint: [1.5, 0.3, 0.14], power: 1.5, speed: 1.15 },
  soon: { tint: [1.45, 0.66, 0.17], power: 1.35, speed: 0.75 },
  today: { tint: [1.35, 0.68, 0.22], power: 1, speed: 0.42 },
  later: { tint: [1.1, 0.6, 0.27], power: 0.62, speed: 0.24 },
  free: { tint: [0.5, 0.72, 0.62], power: 0.5, speed: 0.16 },
};

const turnOf = (roll) => { const q = [roll() - 0.5, roll() - 0.5, roll() - 0.5, roll() - 0.5]; const size = Math.hypot(...q); return q.map((value) => value / size); };

/** Always the same place for the same task and rank: around a line that goes away from us. */
export function placeOf(id, rank) {
  const roll = dice(id + 11);
  const angle = rank * 2.1 + roll() * 0.9 + 0.5;
  const wide = 1.0 + 0.55 * roll();
  return [Math.cos(angle) * wide * 1.25, Math.sin(angle) * wide * 0.8, -rank * STEP - roll() * 0.5];
}

export class Brain {
  constructor(renderer) {
    this.renderer = renderer;
    const { gl, software } = renderer;
    this.gl = gl;
    [this.wall, this.cell, this.speck] = [WALL, CELL, SPECK].map((step) => compile(gl, step));
    const fine = software ? 0.6 : 1;
    this.shapes = [3, 8, 21, 34].map((seed) => this.upload(neuron(seed, 8 + (seed % 3), fine)));
    // The other cells, far and quiet.
    const roll = dice(5);
    const places = [];
    for (let index = 0; index < (software ? 40 : 110); index++) {
      const [a, far] = [roll() * Math.PI * 2, 3.1 + roll() * 2.4];
      places.push(Math.cos(a) * far * 1.2, Math.sin(a) * far * 0.85, 2 - roll() * 27, 0.3 + roll() * 0.45, ...turnOf(roll));
    }
    this.crowd = this.upload(neuron(55, 6, 0.55), new Float32Array(places));
    this.tasks = [];
    this.memories = [];
    this.eye = [0, 0.15, 6];
    this.aim = [0, 0, 0];
    this.depth = 0;
    this.time = 0;
    this.pointer = [0, 0];
    this.near = null;
    this.remember([]);
  }

  upload(mesh, places) {
    const { gl } = this;
    const body = gl.createVertexArray();
    gl.bindVertexArray(body);
    const buffers = [];
    const fill = (target, data) => { const buffer = gl.createBuffer(); buffers.push(buffer); gl.bindBuffer(target, buffer); gl.bufferData(target, data, gl.STATIC_DRAW); };
    ["points", "normals", "info"].forEach((name, place) => {
      fill(gl.ARRAY_BUFFER, mesh[name]);
      gl.enableVertexAttribArray(place);
      gl.vertexAttribPointer(place, 3, gl.FLOAT, false, 0, 0);
    });
    if (places) {
      fill(gl.ARRAY_BUFFER, places);
      for (const place of [3, 4]) {
        gl.enableVertexAttribArray(place);
        gl.vertexAttribPointer(place, 4, gl.FLOAT, false, 32, (place - 3) * 16);
        gl.vertexAttribDivisor(place, 1);
      }
    }
    fill(gl.ELEMENT_ARRAY_BUFFER, mesh.index);
    gl.bindVertexArray(null);
    return { body, buffers, count: mesh.index.length, many: places ? places.length / 8 : 1 };
  }

  free(shape) {
    if (!shape) return;
    shape.buffers.forEach((buffer) => this.gl.deleteBuffer(buffer));
    this.gl.deleteVertexArray(shape.body);
  }

  /** @param tasks [{ id, look }] in the order of time */
  show(tasks) {
    const key = tasks.map(({ id }) => id).join();
    const old = new Map(this.tasks.map((task) => [task.id, task]));
    this.tasks = tasks.slice(0, 24).map((task, rank) => {
      const known = old.get(task.id);
      const home = placeOf(task.id, rank);
      // A new task is born small, at its place. An old one slides to its new rank.
      return { ...task, home, place: known?.place ?? [...home], size: known?.size ?? 0, tint: known?.tint ?? [...LOOKS[task.look].tint], power: known?.power ?? 0, clock: known?.clock ?? task.id * 0.37, turn: known?.turn ?? turnOf(dice(task.id + 3)), shape: this.shapes[task.id % this.shapes.length] };
    });
    if (key === this.key) return;
    this.key = key;
    this.free(this.link);
    const places = this.tasks.map(({ home }) => home);
    // The thread comes from behind us and goes on in the dark.
    this.link = this.upload(thread([[-2.4, -1.8, 5.2], ...places, [0.6, 0.9, -(places.length + 1) * STEP - 3]], 9));
  }

  /** @param lines [{ better }]: each line of the diary is one light */
  remember(lines) {
    const { gl } = this;
    this.free(this.dust);
    const roll = dice(77);
    const data = [];
    this.memories = lines.slice(0, 60).map(({ better }, index) => {
      const a = index * 2.4 + 0.6;
      const place = [Math.cos(a) * (2.2 + roll() * 1.1) * 1.15, Math.sin(a) * (1.6 + roll() * 0.7), 1.2 - index * 0.75 - roll() * 0.6];
      data.push(...place, roll(), ...(better ? [0.5, 1.15, 0.72] : [1.5, 0.42, 0.3]), 1);
      return place;
    });
    for (let index = 0; index < 420; index++) data.push((roll() - 0.5) * 11, (roll() - 0.5) * 8, 5 - roll() * 28, roll(), 0.8, 0.5, 0.32, 0);
    const body = gl.createVertexArray();
    const buffer = gl.createBuffer();
    gl.bindVertexArray(body);
    gl.bindBuffer(gl.ARRAY_BUFFER, buffer);
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(data), gl.STATIC_DRAW);
    for (const place of [0, 1]) { gl.enableVertexAttribArray(place); gl.vertexAttribPointer(place, 4, gl.FLOAT, false, 32, place * 16); }
    gl.bindVertexArray(null);
    this.dust = { body, buffers: [buffer], count: data.length / 8 };
  }

  /** Where a task is on the screen, from 0 to 1, or nothing if it is behind us. */
  project(place) {
    if (!this.view) return null;
    const [x, y, , w] = apply(this.view, place);
    return w > 0.6 ? { x: x / w * 0.5 + 0.5, y: 0.5 - y / w * 0.5, far: w } : null;
  }

  frame(dt, { width, height, shift = 0, light = 1, shadeLeft = 0, dive = 0, memories = 0 }) {
    const { gl, renderer, time } = this;
    const chosen = this.tasks.find(({ id }) => id === this.near);
    for (const task of this.tasks) {
      const look = LOOKS[task.look];
      task.place = task.place.map((value, axis) => ease(value, task.home[axis], 3, dt));
      task.size = ease(task.size, task === chosen ? 1.12 : 1, 3.5, dt);
      task.tint = task.tint.map((value, axis) => ease(value, look.tint[axis], 3, dt));
      task.power = ease(task.power, look.power * (chosen && task !== chosen ? 0.55 : 1), 3, dt);
      task.clock += dt * look.speed;
    }
    // The camera goes to the chosen task, or stands before the first one.
    const goal = chosen ? chosen.home : [0, 0, this.depth * -STEP];
    const narrow = Math.max(0, 1.25 - width / height);
    const away = (chosen ? 3.6 : 5.4) + narrow * 3;
    const wanted = [goal[0] * 0.55 + 0.25 * Math.sin(time * 0.17), goal[1] * 0.55 + 0.12 + 0.15 * Math.sin(time * 0.23), goal[2] + away];
    this.eye = this.eye.map((value, axis) => ease(value, wanted[axis], 2.4, dt));
    this.aim = this.aim.map((value, axis) => ease(value, chosen ? goal[axis] : goal[axis] - (axis === 2 ? 2 : 0), 2.8, dt));
    const eye = [this.eye[0] + this.pointer[0] * 0.3, this.eye[1] + this.pointer[1] * 0.2, this.eye[2] + dive * 7];
    const view = this.view = multiply(perspective(mix(0.86, 1.5, dive ** 2), width / height, 0.1, 60, shift), lookAt(eye, this.aim));

    const lamps = new Float32Array(LAMPS * 4);
    const tints = new Float32Array(LAMPS * 3);
    const lit = [...this.tasks].sort((a, b) => Math.abs(a.place[2] + 2 - eye[2]) - Math.abs(b.place[2] + 2 - eye[2])).slice(0, LAMPS - 1);
    lit.forEach((task, index) => {
      lamps.set([...task.place, task.power * task.size * (0.85 + 0.25 * Math.max(0, Math.sin(task.clock * Math.PI * 2)) ** 4)], index * 4);
      tints.set(task.tint, index * 3);
    });
    // Without any task, the head keeps a night light.
    lamps.set([eye[0] - 1.5, eye[1] + 2.2, eye[2] - 3.5, lit.length ? 0.35 : 1.1], (LAMPS - 1) * 4);
    tints.set([0.75, 0.42, 0.3], (LAMPS - 1) * 3);
    const shared = { ...AIR, uView: view, uEye: eye, uTime: time, uLamps: lamps, uTints: tints };

    renderer.film(() => {
      const cells = (shape, values, place, turn) => {
        renderer.use(this.cell, values);
        gl.bindVertexArray(shape.body);
        if (place) { gl.vertexAttrib4f(3, ...place); gl.vertexAttrib4f(4, ...turn); }
        gl.drawElementsInstanced(gl.TRIANGLES, shape.count, gl.UNSIGNED_INT, 0, shape.many);
      };
      cells(this.crowd, { ...shared, uLoose: 1, uTint: [0.62, 0.3, 0.3], uPower: 0.12, uSpeed: 0.11, uPulse: 1.2, uDim: 1 });
      if (this.link) cells(this.link, { uLoose: 0, uTint: [1.3, 0.62, 0.22], uPower: 0.55, uSpeed: 0.33, uPulse: 1.6, uDim: 0.7 }, [0, 0, 0, 1], [0, 0, 0, 1]);
      for (const task of this.tasks) {
        // A cell that is almost touching us would hide everything.
        const close = smooth(0.8, 1.8, eye[2] - task.place[2]);
        if (close > 0.01) cells(task.shape, { uLoose: 1, uTint: task.tint, uPower: task.power, uTime: time, uSpeed: LOOKS[task.look].speed, uPulse: 1.3, uDim: 1 }, [...task.place, task.size * close * 0.92], task.turn);
      }
      gl.bindVertexArray(renderer.empty);
      gl.depthFunc(gl.LEQUAL);
      renderer.use(this.wall, { ...shared, uBack: invert(view) });
      gl.drawArrays(gl.TRIANGLES, 0, 3);
      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.depthMask(false);
      renderer.use(this.speck, { uView: view, uTime: time, uHeight: height, uBright: mix(0.5, 1.5, memories) });
      gl.bindVertexArray(this.dust.body);
      gl.drawArrays(gl.POINTS, 0, this.dust.count);
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }, { time, light, shadeLeft });
  }
}
