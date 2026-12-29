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
  if (vFinish.w == 3.) {
    vec3 c = uGlow * vFinish.z * (vFinish.z > 1. ? .55 + .75 * uBeat : 1.) * (.35 + .65 * max(0., dot(n, view)));
    color = vec4(c, 1.); return;
  }
  float free = shadow(vPlace + n * .03);
  float spec = 0.;
  vec3 extra = vec3(0.);
  if (vFinish.w == 2.) {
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
  } else if (vFinish.w == 4.) {
    float g = noise(vRest * 9.) * .6 + noise(vRest * 31.) * .4;
    base = mix(vec3(.035, .07, .018), vec3(.13, .2, .045), g);
    n = normalize(n + (hash3(floor(vRest * 60.)) - .5) * .7);
  } else if (vFinish.w == 5.) {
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
}