#version 330 core

float hash1(vec3 p) { p = fract(p * .1031); p += dot(p, p.zyx + 31.32); return fract((p.x + p.y) * p.z); }
vec3 hash3(vec3 p) { p = fract(p * vec3(.1031, .1030, .0973)); p += dot(p, p.yxz + 33.33); return fract((p.xxy + p.yxx) * p.zyx); }
float noise(vec3 p) {
  vec3 i = floor(p), f = fract(p); f = f * f * (3. - 2. * f);
  return mix(mix(mix(hash1(i), hash1(i + vec3(1, 0, 0)), f.x), mix(hash1(i + vec3(0, 1, 0)), hash1(i + vec3(1, 1, 0)), f.x), f.y),
             mix(mix(hash1(i + vec3(0, 0, 1)), hash1(i + vec3(1, 0, 1)), f.x), mix(hash1(i + vec3(0, 1, 1)), hash1(i + vec3(1, 1, 1)), f.x), f.y), f.z);
}

uniform vec3 uEye, uSun, uSunColor, uSky, uGround, uFog;
uniform float uMist;
uniform highp sampler2DShadow uDepth;
uniform mat4 uShade;
float shadow(vec3 p) {
  vec4 q = uShade * vec4(p, 1.);
  vec3 s = q.xyz / q.w * .5 + .5;
  if (any(lessThan(s, vec3(0.))) || any(greaterThan(s, vec3(1.)))) return 1.;
  float sum = 0.; vec2 t = vec2(1.7 / 1024.);
  for (int x = -1; x <= 1; x++) for (int y = -1; y <= 1; y++) sum += texture(uDepth, vec3(s.xy + vec2(x, y) * t, s.z - .004));
  return sum / 9.;
}
vec3 ambient(vec3 n) { return mix(uGround, uSky, .5 + .5 * n.y); }
vec3 distance_(vec3 c, vec3 p) { return mix(uFog, c, exp(-max(0., length(p - uEye) - 6.) * uMist)); }

uniform float uRings[10];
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
  float tuft = noise(vRest * 17.);
  float height = mix(.5, 1., dice.x) * mix(.72, 1.08, tuft);
  float thick = .62 * sqrt(max(0., 1. - vLayer / height));
  float far = length(off.xy * .8 + off.z * .6);
  float edge = fwidth(far) + .02;
  float cover = vLayer < .02 ? 1. : smoothstep(thick + edge, thick - edge, far) * step(vLayer, height);
  cover *= mix(1., .82, vLayer);
  if (cover < .06) discard;

  vec3 base = vPaint;
  float shine = 0.;
  if (vKind == 1.) {
    // Ten rings, from the root to the tip. Hairs of two colours mix where they meet.
    float x = (vTail + (dice.y - .5) * .02 + (tuft - .5) * .022 - .05) * 10. / .93;
    int ring = clamp(int(floor(x)), 0, 9);
    float inside = fract(x);
    float band = smoothstep(.36, .56, inside) * smoothstep(1.04, .86, inside) * step(0., x) * step(x, 10.);
    float lit = uRings[ring];
    vec3 dark = mix(vec3(.2, .034, .012), vec3(.36, .08, .022), dice.z);
    vec3 pale = mix(vec3(.085, .07, .064), vec3(.62, .37, .19), lit);
    base = mix(dark, pale, band);
    base = mix(base, vec3(.05, .02, .015), smoothstep(10. - .02, 10. + .25, x));
    shine = band * lit;
  }
  if (vKind == 4.) {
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
}