#version 330 core
out vec2 vPlace;
void main() {
  vPlace = vec2(gl_VertexID == 1 ? 2. : 0., gl_VertexID == 2 ? 2. : 0.);
  // Upside down on purpose: Windows reads the lines from the top, OpenGL writes them from the bottom.
  gl_Position = vec4(vPlace.x * 2. - 1., 1. - vPlace.y * 2., 0., 1.);
}
