// An attack, played around the panda. Each wall is a shell of light; those that miss a protection
// are torn. A spark of coral comes from the sky, goes through the holes, and breaks on the first
// wall that stands.

import { clamp, mix, normalize } from "./math.js";
import { compile, invert } from "./renderer.js";
import { NOISE } from "./shaders.js";

export const MOST = 4;
const HEART = [0.28, 1.12, 0];
/** Where the attack comes from. */
const FROM = normalize([-0.62, 0.62, 0.72]);
const [FLIGHT, CYCLE] = [1.5, 5.4];
const [TRAIL, BURST] = [46, 70];
const radius = (index, count) => 1.78 + 0.31 * (count - 1 - index);

const SHELLS = {
  vertex: `#version 300 es
precision highp float;
uniform mat4 uBack;
out vec3 vRay;
out float vAcross;
void main() {
  vec2 p = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.);
  gl_Position = vec4(p, 0., 1.);
  vAcross = p.x * .5 + .5;
  vec4 a = uBack * vec4(p, 1., 1.), b = uBack * vec4(p, -1., 1.);
  vRay = a.xyz / a.w - b.xyz / b.w;
}`,
  fragment: `#version 300 es
precision highp float;
${NOISE}
uniform vec3 uEye, uHeart, uFrom;
uniform vec4 uWalls[${MOST}];
uniform float uTime, uShow, uWords;
in vec3 vRay;
in float vAcross;
out vec4 color;
// How far from the side of its hexagon, and which hexagon.
vec3 hexagon(vec2 p) {
  const vec2 s = vec2(1., 1.7320508);
  vec4 c = floor(vec4(p, p - vec2(.5, 1.)) / s.xyxy) + .5;
  vec4 h = vec4(p - c.xy * s, p - (c.zw + .5) * s);
  vec2 q = dot(h.xy, h.xy) < dot(h.zw, h.zw) ? h.xy : h.zw;
  vec2 id = dot(h.xy, h.xy) < dot(h.zw, h.zw) ? c.xy : c.zw + .5;
  q = abs(q);
  return vec3(.5 - max(dot(q, s * .5), q.x), id);
}
void main() {
  vec3 ray = normalize(vRay), sum = vec3(0.);
  vec3 u = normalize(cross(vec3(0., 1., 0.), uFrom)), v = cross(uFrom, u);
  for (int i = 0; i < ${MOST}; i++) {
    // Its radius, 1 when it stands, how much it is pointed at, and the time since it was touched.
    vec4 wall = uWalls[i];
    if (wall.x <= 0.) continue;
    vec3 o = uEye - uHeart;
    float b = dot(o, ray), d = b * b - dot(o, o) + wall.x * wall.x;
    if (d < 0.) continue;
    vec3 p = o - ray * (b + sqrt(d));
    vec3 n = p / wall.x;
    float angle = acos(clamp(dot(n, uFrom), -1., 1.));
    // Flat coordinates around the point where the attack arrives: no seam on this side.
    vec2 flat_ = vec2(dot(n, u), dot(n, v)) / (1.05 + dot(n, uFrom));
    vec3 cell = hexagon(flat_ * 11.);
    float line = smoothstep(.07, .0, cell.x);
    float dice = hash1(vec3(cell.yz, float(i) + 3.));
    float rim = pow(1. - abs(dot(n, ray)), 3.2);
    float after = wall.w;
    float wave = after < 0. ? 0. : exp(-pow((angle - after * 1.5) / .16, 2.)) * exp(-after * 1.4);
    float hit = after < 0. ? 0. : exp(-after * 2.6);
    float ground = smoothstep(-.08, .3, p.y + uHeart.y);
    vec3 light;
    if (wall.y > .5) {
      vec3 tint = vec3(1., .62, .22);
      light = tint * (rim * .34 + line * (.035 + .16 * exp(-angle * angle * 3.)) + (1. - line) * .012);
      light += tint * wave * (.25 + 1.5 * line) + vec3(1., .85, .6) * hit * exp(-angle * angle * 9.) * (.5 + 1.6 * line);
      light *= 1. + 1.3 * wall.z;
    } else {
      // Torn: the cells around the way in are gone, and the others flicker.
      float torn = angle + (dice - .5) * .75 + .12 * sin(uTime * 2. + dice * 30.);
      float left = smoothstep(.62, .78, torn);
      vec3 tint = vec3(1., .2, .11);
      float edge = smoothstep(.2, .0, abs(torn - .74));
      light = tint * left * (rim * .16 + line * (.05 + .5 * edge) + edge * .035) * (.75 + .25 * sin(uTime * 7. + dice * 40.));
      light += tint * wave * line * left;
      light *= 1. + 1.6 * wall.z;
    }
    sum += light * ground;
  }
  if (max(sum.r, max(sum.g, sum.b)) < .002) discard;
  // The walls stop before the words.
  color = vec4(sum * uShow * smoothstep(uWords - .06, uWords + .04, vAcross), 0.);
}`,
};

const SPARKS = {
  vertex: `#version 300 es
precision highp float;
uniform mat4 uView;
uniform float uHeight;
layout(location=0) in vec4 aGrain;
layout(location=1) in vec4 aTint;
out vec4 vTint;
void main() {
  gl_Position = uView * vec4(aGrain.xyz, 1.);
  gl_PointSize = uHeight * aGrain.w / gl_Position.w;
  vTint = aTint;
}`,
  fragment: `#version 300 es
precision highp float;
in vec4 vTint;
out vec4 color;
void main() {
  float d = length(gl_PointCoord * 2. - 1.);
  color = vec4(vTint.rgb * (pow(max(0., 1. - d), 2.4) + smoothstep(.22, .1, d) * vTint.a), 0.);
}`,
};

export class Siege {
  constructor(renderer) {
    const { gl } = renderer;
    this.renderer = renderer;
    this.shells = compile(gl, SHELLS);
    this.sparks = compile(gl, SPARKS);
    this.body = gl.createVertexArray();
    this.buffer = gl.createBuffer();
    this.data = new Float32Array((TRAIL + BURST) * 8);
    gl.bindVertexArray(this.body);
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferData(gl.ARRAY_BUFFER, this.data.byteLength, gl.DYNAMIC_DRAW);
    for (const place of [0, 1]) { gl.enableVertexAttribArray(place); gl.vertexAttribPointer(place, 4, gl.FLOAT, false, 32, place * 16); }
    gl.bindVertexArray(null);
    this.chance = Array.from({ length: BURST }, () => [Math.random(), Math.random(), Math.random()]);
    this.show = 0;
    this.time = 0;
    this.glow = new Array(MOST).fill(0);
    this.plan = null;
  }

  /** @param plan { id, walls: [true when it stands], focus } or null */
  update(plan, dt) {
    if (plan && (plan.id !== this.plan?.id || String(plan.walls) !== String(this.plan.walls))) this.time = -0.5;
    if (plan) this.plan = plan;
    this.show = clamp(this.show + (plan ? dt * 1.6 : -dt * 2.6));
    this.time += dt;
    if (this.time > CYCLE) this.time = -0.2;
    // A picture that does not move shows the end of the attack: stopped by a wall, or on the panda.
    if (this.still) this.time = FLIGHT + 0.4;
    this.glow = this.glow.map((value, index) => mix(value, plan?.focus === index ? 1 : 0, 1 - Math.exp(-9 * dt)));
    const { walls = [] } = this.plan ?? {};
    this.radii = walls.map((_, index) => radius(index, walls.length));
    const first = walls.indexOf(true);
    this.stop = first < 0 ? 0.42 : this.radii[first];
    /** The attack has just reached the panda. */
    this.struck = Boolean(plan) && first < 0 && walls.length > 0 && this.time > FLIGHT * 0.94 && this.time < FLIGHT + 2;
  }

  /** How far from the heart the spark is, at this moment of its flight. */
  far(time) { const t = clamp(time / FLIGHT); return mix(7.5, this.stop, t * t * (1.6 - 0.6 * t)); }

  point(distance, bend = 0) {
    const curl = Math.max(0, distance - 1) * 0.05;
    return HEART.map((value, axis) => value + FROM[axis] * distance + [Math.sin(distance * 2.1) * curl, Math.cos(distance * 1.7) * curl, 0][axis] + bend);
  }

  draw(view, eye, height, time, words = -1) {
    if (this.show <= 0 || !this.radii?.length) return;
    const { renderer, renderer: { gl } } = this;
    const { walls } = this.plan;
    const uWalls = new Float32Array(MOST * 4);
    walls.forEach((stands, index) => {
      // The moment when the spark crosses this wall.
      let moment = FLIGHT;
      if (index !== walls.indexOf(true)) { moment = 0; while (moment < FLIGHT && this.far(moment) > this.radii[index]) moment += 0.02; }
      const touched = this.radii[index] >= this.stop - 0.01;
      uWalls.set([this.radii[index] * (0.94 + 0.06 * this.show), stands ? 1 : 0, this.glow[index], touched && this.time > moment ? this.time - moment : -1], index * 4);
    });
    gl.bindVertexArray(renderer.empty);
    renderer.use(this.shells, { uBack: invert(view), uEye: eye, uHeart: HEART, uFrom: FROM, uWalls, uTime: time, uShow: this.show, uWords: words });
    gl.disable(gl.DEPTH_TEST);
    gl.drawArrays(gl.TRIANGLES, 0, 3);

    const { data } = this;
    data.fill(0);
    const flying = this.time > 0 && this.time < FLIGHT;
    for (let index = 0; index < TRAIL; index++) {
      const when = this.time - index * 0.011;
      if (when <= 0 || when > FLIGHT + 0.001 || (!flying && index === 0)) continue;
      const age = index / TRAIL;
      const power = (1 - age) ** 2 * this.show;
      data.set([...this.point(this.far(when)), index ? 0.2 * (1 - age) + 0.03 : 0.62, 2.2 * power, 0.42 * power, 0.2 * power, index ? 0 : 3], index * 8);
    }
    const after = this.time - FLIGHT;
    if (after > 0 && after < 1.5) {
      const from = this.point(this.stop);
      this.chance.forEach(([a, b, c], index) => {
        // Outside of the wall, in all directions, then they fall.
        const [turn, up, speed] = [a * Math.PI * 2, b * 2 - 1, 0.5 + 2.2 * c];
        const side = Math.sqrt(1 - up * up);
        const way = [side * Math.cos(turn), up, side * Math.sin(turn)];
        const out = way.reduce((sum, value, axis) => sum + value * FROM[axis], 0);
        const slow = (1 - Math.exp(-2.4 * after)) / 2.4;
        const place = from.map((value, axis) => value + (way[axis] + (out < 0 ? -2 * out * FROM[axis] : 0)) * speed * slow - (axis === 1 ? 0.8 * after * after : 0));
        const power = Math.max(0, 1 - after / (0.6 + 0.9 * a)) * this.show;
        data.set([...place, 0.05 + 0.06 * c, 2.4 * power, (0.6 + 0.5 * b) * power, 0.25 * power, 1], (TRAIL + index) * 8);
      });
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, this.buffer);
    gl.bufferSubData(gl.ARRAY_BUFFER, 0, data);
    gl.bindVertexArray(this.body);
    renderer.use(this.sparks, { uView: view, uHeight: height });
    gl.drawArrays(gl.POINTS, 0, TRAIL + BURST);
    gl.enable(gl.DEPTH_TEST);
  }
}
