#version 330 core
uniform sampler2D uPicture;
uniform vec4 uFloor;
in vec2 vPlace;
out vec4 color;
vec3 film(vec3 x) { return clamp((x * (2.51 * x + .03)) / (x * (2.43 * x + .59) + .14), 0., 1.); }
void main() {
  vec4 seen = texture(uPicture, vPlace);
  vec3 c = pow(film(seen.rgb / max(seen.a, .001) * 1.05), vec3(1. / 2.2));
  // The soft shadow under the body: x, half width, height of the ground, strength.
  vec2 q = vec2((vPlace.x - uFloor.x) / uFloor.y, (vPlace.y - uFloor.z) / .035);
  float shade = uFloor.w * exp(-dot(q, q) * 1.6);
  // Windows wants colours already multiplied by how solid they are.
  color = vec4(c * seen.a, seen.a + shade * (1. - seen.a));
}
