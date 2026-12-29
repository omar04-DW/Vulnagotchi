#version 330 core

uniform mat4 uBones[26];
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

layout(location=2) in vec3 aPaint;
layout(location=3) in vec4 aFinish;
out vec3 vRest, vPlace, vNormal, vAlong, vPaint;
out float vLayer, vHair;
flat out float vKind;
out float vTail;
void main() {
  mat4 m = pull();
  float t = float(gl_InstanceID) / (uLayers - 1.);
  vPlace = strand(m, t, vAlong);
  vRest = aPoint; vNormal = mat3(m) * normal(); vPaint = aPaint;
  vLayer = t; vHair = aHair.w; vKind = aFinish.w; vTail = aFinish.z;
  gl_Position = uView * vec4(vPlace, 1.);
}