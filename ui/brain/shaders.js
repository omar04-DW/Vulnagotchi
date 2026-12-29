// The light inside the head. Each task is a lamp: the walls, the threads and the other
// cells are lit by the tasks that are close to them.

const HEAD = `#version 300 es
precision highp float;
`;

/** How many tasks can light the walls at the same time. */
export const LAMPS = 8;

const NOISE = `
float hash1(vec3 p) { p = fract(p * .1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
float noise(vec3 p) {
  vec3 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(mix(hash1(i), hash1(i + vec3(1, 0, 0)), f.x), mix(hash1(i + vec3(0, 1, 0)), hash1(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(hash1(i + vec3(0, 0, 1)), hash1(i + vec3(1, 0, 1)), f.x), mix(hash1(i + vec3(0, 1, 1)), hash1(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
`;

const AIR = `
uniform vec3 uEye, uFog, uRim, uTissue;
uniform vec4 uLamps[${LAMPS}];
uniform vec3 uTints[${LAMPS}];
uniform float uTime;
vec3 lamps(vec3 p, vec3 n, float soft) {
  vec3 sum = vec3(0.);
  for (int i = 0; i < ${LAMPS}; i++) {
    vec3 d = uLamps[i].xyz - p;
    float far = dot(d, d);
    sum += uTints[i] * uLamps[i].w * max(0., (dot(n, d) / sqrt(far + .001) + soft) / (1. + soft)) / (.35 + far * .55);
  }
  return sum;
}
vec3 mist(vec3 c, vec3 p) { return mix(uFog, c, exp(-max(0., length(p - uEye) - 1.5) * .085)); }
`;

/** The walls: folds that wander like the ones of a real brain, wet, with light passing through them. */
export const WALL = {
  vertex: `${HEAD}
uniform mat4 uBack;
out vec3 vRay;
void main() {
  vec2 p = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.);
  gl_Position = vec4(p, 1., 1.);
  vec4 a = uBack * vec4(p, 1., 1.), b = uBack * vec4(p, -1., 1.);
  vRay = a.xyz / a.w - b.xyz / b.w;
}`,
  fragment: `${HEAD}${NOISE}${AIR}
uniform float uFine;
in vec3 vRay;
out vec4 color;
// The cave is a long tunnel, closed far away.
const vec3 SIZE = vec3(7.6, 5.4, 26.);
float folds(vec3 p) {
  // Even ribs that a slow wind has pushed around: they wander, join, and keep the same width.
  vec3 q = p * .42;
  float push_ = noise(q * .9) * 10. + noise(q * 2. + 5.) * 4.4;
  float phase = p.z * 1.7 + atan(p.y / SIZE.y, p.x / SIZE.x) * 5. + push_;
  // Beads along the ribs, so that they are never straight
  float tight = abs(sin(phase + .22 * sin(noise(q * 2.6 + 11.) * 9.)));
  // Round tops, and narrow deep lines between them
  return mix(tight, sqrt(tight), .5);
}
void main() {
  vec3 ray = normalize(vRay);
  vec3 o = (uEye - vec3(0., 0., -9.)) / SIZE, d = ray / SIZE;
  float a = dot(d, d), b = dot(o, d), c0 = dot(o, o) - 1.;
  float t = (-b + sqrt(max(0., b * b - a * c0))) / a;
  vec3 p = uEye + ray * t;
  vec3 inward = -normalize((p - vec3(0., 0., -9.)) / (SIZE * SIZE));
  // The relief moves the point a little along the ray: near folds hide the ones behind them.
  float h = folds(p);
  p -= ray * h * .5; h = folds(p);
  vec2 e = vec2(.045, 0.);
  vec3 slope = vec3(folds(p + e.xyy), folds(p + e.yxy), folds(p + e.yyx)) - folds(p);
  slope -= inward * dot(slope, inward);
  vec3 n = normalize(inward + clamp(slope * 9., -2.6, 2.6));
  vec3 view = -ray;
  float deep = smoothstep(.15, .95, h);
  float grain = noise(p * 14.) * .5 + noise(p * 31.) * .5;
  vec3 base = uTissue * mix(.28, 1., deep) * (.82 + .36 * grain);
  // Blood close to the surface
  float vein = smoothstep(.055, .0, abs(noise(p * 1.9 + 3. + .4 * noise(p * 6.)) - .5)) * deep;
  base = mix(base, base * vec3(1.5, .35, .4), vein * .3);
  vec3 light = lamps(p, n, .35);
  vec3 c = base * (light * 2.6 + uRim * (.2 + 1.1 * max(0., dot(n, normalize(vec3(-.35, .8, .5))))) * mix(.3, 1., deep));
  // Light that enters the flesh and comes back redder
  c += uTissue * vec3(1.6, .4, .3) * lamps(p + inward * .5, inward, 1.) * .16 * (1. - deep * .6);
  for (int i = 0; i < ${LAMPS}; i++) {
    vec3 l = uLamps[i].xyz - p;
    vec3 half_ = normalize(normalize(l) + view);
    c += uTints[i] * uLamps[i].w * pow(max(0., dot(n, half_)), 46.) * .55 * deep / (.5 + dot(l, l) * .25);
  }
  c += uRim * pow(1. - max(0., dot(n, view)), 4.) * .22 * deep;
  // A thought crosses the folds from time to time.
  float wave = fract(uTime * .05) * 60. - 24.;
  c += uTints[0] * .1 * exp(-pow((-p.z - wave) * .9, 2.)) * deep;
  color = vec4(mist(c, p), 1.);
}`,
};

const BODY = `${HEAD}
layout(location=0) in vec3 aPoint;
layout(location=1) in vec3 aNormal;
layout(location=2) in vec3 aInfo;
layout(location=3) in vec4 aPlace;
layout(location=4) in vec4 aTurn;
uniform mat4 uView;
uniform float uTime, uLoose;
out vec3 vPlace, vNormal, vInfo;
out float vSeed;
vec3 turn(vec4 q, vec3 v) { return v + 2. * cross(q.xyz, cross(q.xyz, v) + q.w * v); }
void main() {
  vec3 p = aPoint;
  // The arms float, the body stays.
  float free = min(aInfo.x, 2.) * uLoose;
  p += free * vec3(sin(uTime * .6 + aPlace.x * 3. + p.y * 1.4), cos(uTime * .5 + aPlace.y * 5. + p.x * 1.7), sin(uTime * .45 + p.z * 1.3 + aPlace.z)) * .05;
  vPlace = turn(aTurn, p) * aPlace.w + aPlace.xyz;
  vNormal = turn(aTurn, aNormal);
  vInfo = aInfo; vSeed = aPlace.x * 7. + aPlace.z * 3.;
  gl_Position = uView * vec4(vPlace, 1.);
}`;

/** A cell, or a thread between two cells. A signal runs through it. */
export const CELL = {
  vertex: BODY,
  fragment: `${HEAD}${NOISE}${AIR}
uniform vec3 uTint;
uniform float uPower, uSpeed, uPulse, uDim;
in vec3 vPlace, vNormal, vInfo;
in float vSeed;
out vec4 color;
void main() {
  vec3 n = normalize(vNormal), view = normalize(uEye - vPlace);
  float edge = 1. - max(0., dot(n, view));
  float from = vInfo.x;
  // Clear like jelly: dark in the middle, bright where the eye crosses more of it.
  vec3 c = uTissue * .5 * (lamps(vPlace, n, .5) + uRim * .35);
  c += uRim * pow(edge, 2.5) * .5 * uDim;
  float near = exp(-from * 1.5);
  float spots = noise(vPlace * 9.) * .5 + noise(vPlace * 23.) * .5;
  float core = pow(max(0., dot(n, view)), 1.6) * smoothstep(.3, .0, from);
  // The beat leaves the body and runs to the tips.
  float run = fract(uTime * uSpeed - from * .42 + vSeed * .13);
  float pulse = exp(-pow((run - .8) * 13., 2.)) + .3 * run * run * smoothstep(1., .8, run);
  float beat = .72 + .28 * pow(.5 + .5 * sin(uTime * uSpeed * 6.2832), 4.);
  vec3 lit = uTint * uPower * (near * (.1 + .62 * pow(edge, 1.5)) * beat + core * (.16 + 1.35 * spots * spots) * beat + pulse * uPulse * (.35 + .65 * exp(-from * .35)));
  c += lit;
  color = vec4(mist(c, vPlace), 1.);
}`,
};

/** Memories: small lights that drift, each at its own rhythm. */
export const SPECK = {
  vertex: `${HEAD}
layout(location=0) in vec4 aGrain;
layout(location=1) in vec4 aTint;
uniform mat4 uView;
uniform float uTime, uHeight, uBright;
out vec4 vTint;
void main() {
  float s = aGrain.w;
  vec3 p = aGrain.xyz + vec3(sin(uTime * .21 + s * 40.), sin(uTime * .17 + s * 70.), cos(uTime * .13 + s * 20.)) * .3;
  gl_Position = uView * vec4(p, 1.);
  float big = aTint.w;
  vTint = vec4(aTint.rgb * (big > .5 ? uBright : .5) * (.55 + .45 * sin(uTime * (.5 + s) + s * 90.)), 1.) * exp(-gl_Position.w * .06);
  gl_PointSize = uHeight * (big > .5 ? .075 : .01 + .012 * s) * 2.4 / max(.4, gl_Position.w);
}`,
  fragment: `${HEAD}
in vec4 vTint;
out vec4 color;
void main() {
  float r = length(gl_PointCoord * 2. - 1.);
  color = vec4(vTint.rgb * (pow(max(0., 1. - r), 2.5) + 2. * smoothstep(.16, .06, r)), 0.);
}`,
};
