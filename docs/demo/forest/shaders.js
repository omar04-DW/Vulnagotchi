// The light of the forest. The coat of the panda is a stack of thin layers: each layer
// is cut into thousands of dots, and the dots of all the layers line up into hairs.

import { BONES, KIND, RINGS } from "./panda.js";

const HEAD = `#version 300 es
precision highp float;
`;

const SKIN = `${HEAD}
uniform mat4 uBones[${BONES}];
uniform mat4 uModel, uView;
uniform float uTime, uLayers, uWind, uStance;
layout(location=0) in vec3 aPoint;
layout(location=1) in vec3 aNormal;
layout(location=4) in vec3 aSkin;
layout(location=5) in vec4 aHair;
layout(location=6) in vec3 aPoint2;
layout(location=7) in vec3 aNormal2;
layout(location=8) in vec4 aHair2;
// The body slides from sitting to standing.
vec3 point() { return mix(aPoint, aPoint2, uStance); }
vec3 normal() { return mix(aNormal, aNormal2, uStance); }
mat4 pull() { return uModel * (uBones[int(aSkin.x)] * (1. - aSkin.z) + uBones[int(aSkin.y)] * aSkin.z); }
// Where the hair is at this height: it leaves along the skin, then bends the way it is combed.
vec3 strand(mat4 m, float t, out vec3 along) {
  vec3 n = normalize(mat3(m) * normal());
  vec3 comb = mat3(m) * mix(aHair.xyz, aHair2.xyz, uStance);
  comb -= n * dot(comb, n);
  vec3 p = (m * vec4(point(), 1.)).xyz;
  vec3 gust = vec3(sin(uTime * 1.7 + p.y * 3. + p.x * 2.), 0., cos(uTime * 1.3 + p.y * 2.5)) * uWind;
  vec3 lean = comb * .95 + vec3(0., -.28, 0.) + gust;
  along = normalize(n + lean * t * 1.8);
  return p + (n * t * (1. - .22 * t) + lean * t * t) * aHair.w;
}
`;

export const NOISE = `
float hash1(vec3 p) { p = fract(p * .1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
vec3 hash3(vec3 p) { p = fract(p * vec3(.1031, .1030, .0973)); p += dot(p, p.yxz + 33.33); return fract((p.xxy + p.yxx) * p.zyx); }
float noise(vec3 p) {
  vec3 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(mix(hash1(i), hash1(i + vec3(1, 0, 0)), f.x), mix(hash1(i + vec3(0, 1, 0)), hash1(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(hash1(i + vec3(0, 0, 1)), hash1(i + vec3(1, 0, 1)), f.x), mix(hash1(i + vec3(0, 1, 1)), hash1(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}
`;

/** Three lights: the sun behind the leaves, the sky above, and what the moss sends back. */
const LIGHT = `
uniform vec3 uEye, uSun, uSunColor, uSky, uGround, uFog;
uniform float uMist;
uniform highp sampler2DShadow uDepth;
uniform mat4 uShade;
float shadow(vec3 p) {
  vec4 q = uShade * vec4(p, 1.);
  vec3 s = q.xyz / q.w * .5 + .5;
  if (any(lessThan(s, vec3(0.))) || any(greaterThan(s, vec3(1.)))) return 1.;
  float sum = 0.; vec2 t = vec2(1.2 / 1024.);
  for (int x = -1; x <= 1; x += 2) for (int y = -1; y <= 1; y += 2) sum += texture(uDepth, vec3(s.xy + vec2(x, y) * t, s.z - .004));
  return sum / 4.;
}
vec3 ambient(vec3 n) { return mix(uGround, uSky, .5 + .5 * n.y); }
vec3 distance_(vec3 c, vec3 p) { return mix(uFog, c, exp(-max(0., length(p - uEye) - 6.) * uMist)); }
`;

export const SHADOW = {
  vertex: `${SKIN}
void main() { vec3 a; gl_Position = uView * vec4(strand(pull(), .55, a), 1.); }`,
  fragment: `${HEAD}void main() {}`,
};

export const FUR = {
  vertex: `${SKIN}
layout(location=2) in vec3 aPaint;
layout(location=3) in vec4 aFinish;
out vec3 vRest, vPlace, vNormal, vAlong, vPaint;
out float vLayer, vHair;
flat out float vKind;
out float vTail;
void main() {
  mat4 m = pull();
  // The tips first: what they hide is then never painted.
  float t = 1. - float(gl_InstanceID) / (uLayers - 1.);
  vPlace = strand(m, t, vAlong);
  vRest = aPoint; vNormal = mat3(m) * normal(); vPaint = aPaint;
  vLayer = t; vHair = aHair.w; vKind = aFinish.w; vTail = aFinish.z;
  gl_Position = uView * vec4(vPlace, 1.);
}`,
  fragment: `${HEAD}${NOISE}${LIGHT}
uniform float uRings[${RINGS}];
uniform float uTime, uWet, uDull, uFine;
uniform vec3 uGlow;
in vec3 vRest, vPlace, vNormal, vAlong, vPaint;
in float vLayer, vHair, vTail;
flat in float vKind;
out vec4 color;
void main() {
  // One hair in each small box of space. Its root never moves, so it lines up through the layers.
  vec3 n = normalize(vNormal);
  vec3 q = vRest * uFine;
  vec3 box = floor(q);
  vec3 dice = hash3(box);
  vec3 off = fract(q) - .5 - (dice - .5) * .5;
  float far = length(off.xy * .8 + off.z * .6);
  float edge = fwidth(far) + .02;
  // Most points fall between two hairs, even if this hair were as tall as it can be.
  float tall = mix(.5, 1., dice.x);
  if (vLayer >= .02 && (vLayer > tall * 1.08 || far > .62 * sqrt(max(0., 1. - vLayer / (tall * 1.08))) + edge)) discard;
  float tuft = noise(vRest * 17.);
  float height = tall * mix(.72, 1.08, tuft);
  float thick = .62 * sqrt(max(0., 1. - vLayer / height));
  float cover = vLayer < .02 ? 1. : smoothstep(thick + edge, thick - edge, far) * step(vLayer, height);
  cover *= mix(1., .82, vLayer);
  if (cover < .06) discard;

  vec3 base = vPaint;
  float shine = 0.;
  if (vKind == ${KIND.tail}.) {
    // Ten rings, from the root to the tip. Hairs of two colours mix where they meet.
    float x = (vTail + (dice.y - .5) * .02 + (tuft - .5) * .022 - .05) * ${RINGS}. / .93;
    int ring = clamp(int(floor(x)), 0, ${RINGS - 1});
    float inside = fract(x);
    float band = smoothstep(.36, .56, inside) * smoothstep(1.04, .86, inside) * step(0., x) * step(x, ${RINGS}.);
    float lit = uRings[ring];
    vec3 dark = mix(vec3(.2, .034, .012), vec3(.36, .08, .022), dice.z);
    vec3 pale = mix(vec3(.085, .07, .064), vec3(.62, .37, .19), lit);
    base = mix(dark, pale, band);
    base = mix(base, vec3(.05, .02, .015), smoothstep(${RINGS}. - .02, ${RINGS}. + .25, x));
    shine = band * lit;
  }
  if (vKind == ${KIND.moss}.) {
    float g = noise(vRest * 2.3) * .6 + noise(vRest * 8.) * .4;
    base = mix(vec3(.022, .04, .01), vec3(.12, .15, .03), g * g * 1.5) * mix(.6, 1.35, dice.z);
    base = mix(base, vec3(.13, .07, .03), smoothstep(.45, .95, noise(vRest * 3.7 + 9.) * .7 + noise(vRest * 14.) * .3) * .5);
  }
  // No two hairs have the same colour, and their tips are paler.
  base *= mix(.72, 1.28, dice.y) * mix(.9, 1.12, noise(vRest * 5.));
  base = mix(base, vec3(dot(base, vec3(.3, .6, .1))) * .9, uDull * .55);
  base = mix(base, base * vec3(1.18, 1.12, 1.04) + .012, vLayer * vLayer);
  base *= 1. - uWet * .45;

  vec3 view = normalize(uEye - vPlace);
  vec3 sun = normalize(uSun - vPlace);
  vec3 t = normalize(vAlong + (dice - .5) * .5);
  // The deeper in the coat, the less light arrives.
  float deep = mix(.2, 1., pow(vLayer, .8)) * mix(.75, 1., tuft);
  if (vHair < .03) deep = mix(1., deep, vHair / .03);
  float free = shadow(vPlace + n * .05);
  float wrap = clamp((dot(n, sun) + .45) / 1.45, 0., 1.);
  float side = sqrt(max(0., 1. - pow(dot(t, sun), 2.)));
  vec3 light = ambient(n) * deep;
  light += uSunColor * wrap * mix(.55, 1., side) * free * deep;
  // The window in front of the panda: a soft light that fills the shadows of the face.
  vec3 fill = normalize(vec3(-.5, .55, 1.));
  light += uSky * .75 * clamp(dot(n, fill) * .7 + .3, 0., 1.) * deep;
  vec3 c = base * light;
  // Light slides along each hair.
  vec3 h = normalize(sun + view);
  float gloss = pow(sqrt(max(0., 1. - pow(dot(t, h), 2.))), mix(38., 90., uWet));
  c += (base * .6 + .06) * uSunColor * gloss * free * vLayer * mix(.32, 1.1, uWet) * wrap;
  // Seen against the sun, the tips light up: this is what makes a coat look soft.
  float rim = pow(1. - max(0., dot(n, view)), 2.6);
  float behind = clamp(dot(-view, sun) * .5 + .62, 0., 1.);
  c += (base * 1.1 + .07) * (uSunColor * behind * .85 + uSky * .5) * rim * vLayer * mix(.4, 1., free);
  c += uGlow * shine * (.12 + .2 * vLayer) * (.9 + .1 * sin(uTime * 1.6 - vTail * 9.));
  color = vec4(distance_(c, vPlace), cover);
}`,
};

export const SOLID = {
  vertex: `${SKIN}
layout(location=2) in vec3 aPaint;
layout(location=3) in vec4 aFinish;
out vec3 vPlace, vNormal, vPaint, vRest, vFace;
flat out vec4 vFinish;
void main() {
  mat4 m = pull();
  vPlace = (m * vec4(point(), 1.)).xyz; vNormal = mat3(m) * normal(); vPaint = aPaint; vFinish = aFinish; vRest = aPoint;
  vFace = normalize(mat3(m) * vec3(0., 0., 1.));
  gl_Position = uView * vec4(vPlace, 1.);
}`,
  fragment: `${HEAD}${NOISE}${LIGHT}
uniform float uTime, uBeat, uWet, uGauge;
uniform vec2 uGaze;
uniform vec3 uGlow;
in vec3 vPlace, vNormal, vPaint, vRest, vFace;
flat in vec4 vFinish;
out vec4 color;
void main() {
  vec3 n = normalize(vNormal), view = normalize(uEye - vPlace), sun = normalize(uSun - vPlace);
  vec3 base = vPaint;
  float rough = vFinish.y, metal = vFinish.x;
  if (vFinish.w == ${KIND.light}.) {
    vec3 c = uGlow * vFinish.z * (vFinish.z > 1. ? .55 + .75 * uBeat : 1.) * (.35 + .65 * max(0., dot(n, view)));
    color = vec4(c, 1.); return;
  }
  float free = shadow(vPlace + n * .03);
  float spec = 0.;
  vec3 extra = vec3(0.);
  if (vFinish.w == ${KIND.eye}.) {
    // A young animal: almost all pupil, a thin brown iris, and a wet surface that mirrors the forest.
    vec3 f = normalize(vFace);
    vec3 s = normalize(cross(vec3(0., 1., 0.), f)), u = cross(f, s);
    vec2 p = vec2(dot(n, s), dot(n, u)) - uGaze * .32;
    float r = length(p);
    float ray = noise(vec3(atan(p.y, p.x) * 7., r * 5., 2.));
    vec3 iris = mix(vec3(.105, .04, .016), vec3(.04, .014, .008), smoothstep(.5, .9, r)) * (.6 + .9 * ray);
    base = mix(vec3(.003), iris, smoothstep(.6, .7, r));
    base = mix(base, vec3(.02, .009, .006), smoothstep(.8, .92, r));
    base *= 1. + 1.6 * smoothstep(.3, -.75, p.y) * smoothstep(.5, .6, r);
    vec3 m = reflect(-view, n);
    float trees = smoothstep(.35, .65, noise(vec3(m.x * 9., m.y * 1.5, 3.)));
    extra = mix(uGround * .25, uSky * (1.1 - .7 * trees), smoothstep(0., .5, m.y)) * (.05 + .3 * pow(1. - max(0., dot(n, view)), 4.));
    // The two bright points that make a look alive
    vec2 e = vec2(dot(n, s), dot(n, u));
    extra += vec3(1.35) * smoothstep(.17, .11, length((e - vec2(-.24, .38)) * vec2(1., .8)));
    extra += vec3(.3) * smoothstep(.09, .04, length(e - vec2(.28, -.3)));
    // Wet light along the lower lid
    extra += uSky * .16 * smoothstep(.16, .0, abs(length(e) - .72)) * smoothstep(-.2, -.7, e.y);
    color = vec4(distance_(base * (uSky * 1.5 + uSunColor * .25) + extra, vPlace), 1.); return;
  } else if (vFinish.w == ${KIND.moss}.) {
    float g = noise(vRest * 9.) * .6 + noise(vRest * 31.) * .4;
    base = mix(vec3(.035, .07, .018), vec3(.13, .2, .045), g);
    n = normalize(n + (hash3(floor(vRest * 60.)) - .5) * .7);
  } else if (vFinish.w == ${KIND.stone}.) {
    base *= .7 + .6 * noise(vRest * 13.);
  }
  vec3 h = normalize(sun + view);
  float power = 2. / max(.002, rough * rough * rough * rough) ;
  spec = pow(max(0., dot(n, h)), min(power, 900.)) * (min(power, 900.) + 8.) / 60. * free;
  float fresnel = .04 + .96 * pow(1. - max(0., dot(n, view)), 5.);
  vec3 tint = mix(vec3(fresnel), base, metal);
  vec3 c = base * (1. - metal) * (ambient(n) + uSky * .6 * max(0., n.z * .7 + .3) + uSunColor * max(0., dot(n, sun)) * free);
  c += tint * uSunColor * spec * .7;
  c += tint * mix(uGround, uSky * 1.6, smoothstep(-.3, .8, reflect(-view, n).y)) * (1. - rough * .8);
  color = vec4(distance_(c + extra, vPlace), 1.);
}`,
};

/** Rows of bamboo that disappear in the mist, and the sun that goes through them. */
export const BACKGROUND = {
  vertex: `${HEAD}
uniform mat4 uBack;
out vec3 vRay;
void main() {
  vec2 p = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.);
  gl_Position = vec4(p, 1., 1.);
  vec4 a = uBack * vec4(p, 1., 1.), b = uBack * vec4(p, -1., 1.);
  vRay = a.xyz / a.w - b.xyz / b.w;
}`,
  fragment: `${HEAD}${NOISE}
uniform vec3 uEye, uSun, uSunColor, uSky, uFog;
uniform float uTime, uWind;
in vec3 vRay;
out vec4 color;
float fbm(vec2 p) { return noise(vec3(p, 1.)) * .55 + noise(vec3(p * 2.1, 5.)) * .3 + noise(vec3(p * 4.3, 9.)) * .15; }
void main() {
  vec3 ray = normalize(vRay);
  vec3 sun = normalize(uSun - uEye);
  float near = max(0., dot(ray, sun));
  vec3 c = mix(uFog, uSky * .4, smoothstep(-.1, .7, ray.y));
  c += uSunColor * (pow(near, 8.) * .09 + pow(near, 60.) * .3);
  for (int row = 5; row >= 0; row--) {
    float d = 5.5 + float(row) * 3.6;
    float reach = d / max(.2, -ray.z);
    vec3 p = uEye + ray * reach;
    float gap = 1.05 + float(row) * .12;
    float x = p.x / gap + float(row) * 7.31;
    float id = floor(x);
    float dice = hash1(vec3(id, float(row), 4.));
    float sway = sin(uTime * .5 + dice * 9.) * (.02 + uWind) * max(0., p.y);
    float place = (fract(x) - .5 - (dice - .5) * .55) * gap + sway + (dice - .5) * .1 * p.y;
    float size = mix(.07, .17, hash1(vec3(id, 8., float(row))));
    float blur = .03 + abs(d - 2.) * .008;
    float stem = smoothstep(size + blur, size - blur, abs(place)) * step(.22, dice);
    float knot = fract(p.y * .72 + dice * 3.);
    float node = smoothstep(.035, .0, abs(knot - .5));
    float round = clamp(place / size, -1., 1.);
    vec3 green = mix(vec3(.022, .045, .016), vec3(.085, .105, .032), dice);
    vec3 lit = green * (uSky * 1.1 + uSunColor * (.18 + .6 * pow(max(0., round * sign(sun.x) * .5 + .5), 2.))) * (1. - .45 * node) + uSunColor * .05 * pow(abs(round), 6.);
    float mist = 1. - exp(-(d - 3.) * .085);
    c = mix(c, mix(lit, c, mist), stem);
    // Leaves hang from above
    float leaf = fbm(vec2(p.x * 1.1 + float(row) * 3. + sin(uTime * .5 + float(row)) * (.05 + uWind), p.y * 1.7));
    float hang = smoothstep(.5, .62, leaf + (p.y - 3.1 - float(row) * .35) * .16);
    vec3 foliage = mix(vec3(.02, .04, .012), vec3(.11, .13, .03), leaf * near) * (uSky + uSunColor * (.2 + near * .8));
    c = mix(c, mix(foliage, c, mist), hang * .92);
  }
  // The mist near the ground, and long rays of sun
  float low = smoothstep(.12, -.32, ray.y + .06 * (fbm(ray.xy * 5. + uTime * .03) - .5));
  c = mix(c, uFog * .8, low * .85);
  vec2 q = ray.xy / max(.2, -ray.z) - sun.xy / max(.2, -sun.z);
  // Read around a circle, which has no first and no last point.
  vec2 way = q / max(length(q), 1e-4);
  float beam = noise(vec3(way * 9., uTime * .06)) * noise(vec3(way * 23., 3. + uTime * .05));
  c += uSunColor * beam * .15 * smoothstep(2.4, .1, length(q));
  color = vec4(c, 1.);
}`,
};

/** Dust in the sun, fireflies, or rain. */
export const GRAIN = {
  vertex: `${HEAD}
uniform mat4 uView;
uniform float uTime, uHeight, uRain;
layout(location=0) in vec4 aGrain;
out float vPower;
void main() {
  vec3 p = aGrain.xyz;
  float s = aGrain.w;
  vec3 dust = p + vec3(sin(uTime * .3 * (1. + s) + s * 40.), sin(uTime * .23 + s * 70.), cos(uTime * .27 + s * 20.)) * .35;
  vec3 drop = vec3(p.x, mod(p.y - uTime * (9. + 3. * s), 6.) - .6, p.z);
  p = mix(dust, drop, step(.5, uRain));
  gl_Position = uView * vec4(p, 1.);
  vPower = uRain > .5 ? .5 : pow(.5 + .5 * sin(uTime * (.8 + s) + s * 90.), 3.);
  gl_PointSize = uHeight * mix(.008 + .014 * s, .07, step(.5, uRain)) * 3. / gl_Position.w;
}`,
  fragment: `${HEAD}
uniform vec3 uTint;
uniform float uRain, uAmount;
in float vPower;
out vec4 color;
void main() {
  vec2 p = gl_PointCoord * 2. - 1.;
  float soft = uRain > .5 ? smoothstep(.05, .0, abs(p.x)) * smoothstep(1., .2, abs(p.y)) * .35 : pow(max(0., 1. - length(p)), 2.);
  color = vec4(uTint * soft * vPower * uAmount, 0.);
}`,
};

/** The hearts of a panda that is stroked. */
export const HEART = {
  vertex: `${HEAD}
uniform mat4 uView;
uniform float uHeight;
uniform vec4 uHeart;
out float vAge;
void main() {
  gl_Position = uView * vec4(uHeart.xyz, 1.);
  vAge = uHeart.w;
  gl_PointSize = uHeight * .42 * smoothstep(0., .18, vAge) / gl_Position.w;
}`,
  fragment: `${HEAD}
in float vAge;
out vec4 color;
float two(vec2 v) { return dot(v, v); }
void main() {
  vec2 p = (gl_PointCoord * 2. - 1.) * vec2(1., -1.) * .75;
  p.y += .55; p.x = abs(p.x);
  float d = p.x + p.y > 1. ? sqrt(two(p - vec2(.25, .75))) - .3536 : sqrt(min(two(p - vec2(0., 1.)), two(p - .5 * max(p.x + p.y, 0.)))) * sign(p.x - p.y);
  float e = fwidth(d);
  float cover = smoothstep(e, -e, d) * smoothstep(1., .65, vAge);
  if (cover < .01) discard;
  color = vec4(mix(vec3(1.1, .16, .15), vec3(1.5, .5, .42), smoothstep(-.05, -.4, d) * step(.6, p.y)) * cover, cover);
}`,
};

const SCREEN = `${HEAD}
out vec2 vPlace;
void main() { vec2 p = vec2((gl_VertexID << 1) & 2, gl_VertexID & 2); vPlace = p; gl_Position = vec4(p * 2. - 1., 0., 1.); }`;

/** Halves the picture. The first time, keeps only what is bright. */
export const SHRINK = {
  vertex: SCREEN,
  fragment: `${HEAD}
uniform sampler2D uPicture;
uniform float uFirst;
in vec2 vPlace;
out vec4 color;
vec3 take(vec2 p) {
  vec3 c = min(texture(uPicture, p).rgb, vec3(24.));
  if (uFirst < .5) return c;
  float peak = max(c.r, max(c.g, c.b));
  return c * smoothstep(.35, 1.4, peak) / (1. + peak * .12);
}
void main() {
  vec2 t = .5 / vec2(textureSize(uPicture, 0));
  vec3 c = take(vPlace) * 4.;
  c += take(vPlace + t * vec2(2., 2.)) + take(vPlace + t * vec2(-2., 2.)) + take(vPlace + t * vec2(2., -2.)) + take(vPlace - t * 2.);
  color = vec4(c / 8., 1.);
}`,
};

export const WIDEN = {
  vertex: SCREEN,
  fragment: `${HEAD}
uniform sampler2D uPicture;
in vec2 vPlace;
out vec4 color;
void main() {
  vec2 t = 1. / vec2(textureSize(uPicture, 0));
  vec3 c = vec3(0.);
  for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) c += texture(uPicture, vPlace + vec2(x, y) * t).rgb * float((2 - abs(x)) * (2 - abs(y)));
  color = vec4(c / 16., 1.);
}`,
};

/** The last step: the halo, the lens and the film. */
export const DEVELOP = {
  vertex: SCREEN,
  fragment: `${HEAD}
uniform sampler2D uPicture, uHalo;
uniform float uTime, uDull, uLight, uShadeLeft, uWords;
in vec2 vPlace;
out vec4 color;
vec3 film(vec3 x) { return clamp((x * (2.51 * x + .03)) / (x * (2.43 * x + .59) + .14), 0., 1.); }
float hash(vec2 p) { return fract(sin(dot(p, vec2(12.9898, 78.233)) + uTime) * 43758.5453); }
void main() {
  vec2 away = vPlace - .5;
  vec3 c = vec3(texture(uPicture, vPlace + away * .0012).r, texture(uPicture, vPlace).g, texture(uPicture, vPlace - away * .0012).b);
  c += texture(uHalo, vPlace).rgb * .5;
  c = mix(c, vec3(dot(c, vec3(.3, .6, .1))), uDull * .35);
  c *= uLight * (1. - .55 * pow(length(away * vec2(1.15, 1.)), 2.2));
  // The side where the words are stays calm and dark.
  c *= 1. - uShadeLeft * smoothstep(uWords * 1.35 + .08, uWords * .55, vPlace.x);
  color = vec4(pow(film(c * 1.05), vec3(1. / 2.2)) + (hash(gl_FragCoord.xy) - .5) / 160., 1.);
}`,
};
