// One sheet of paper being turned, drawn with WebGL 2. The sheet is a strip that
// bends like real paper: held at the spine, pulled by its free edge.
//
// Lengths are in page widths. The spine is at x = 0 and the eye looks from z = EYE,
// so a sheet lying flat falls exactly on the picture of the page underneath.

const EYE = 4.6;
/** The canvas is larger than the open book: a lifted sheet comes closer to the eye. */
export const MARGIN = { x: 1.2, y: 1.42 };

const VERTEX = `#version 300 es
in vec2 aPlace;
uniform float uTurn;
out vec2 vPlace;
out vec2 vUp;
const float PI = 3.14159265;
void main() {
  // The corner under the hand goes a little faster than the other one.
  float turn = clamp(uTurn + (aPlace.y - 0.5) * 0.1 * sin(PI * uTurn), 0.0, 1.0);
  float bend = 1.7 * sin(PI * turn);
  float start = PI * turn - bend * 0.5;
  float angle = start + bend * aPlace.x;
  vec2 at = bend < 0.002
    ? aPlace.x * vec2(cos(start), sin(start))
    : vec2(sin(angle) - sin(start), cos(start) - cos(angle)) / bend;
  float near = ${EYE.toFixed(2)} / (${EYE.toFixed(2)} - at.y);
  gl_Position = vec4(at.x * near / ${MARGIN.x.toFixed(2)}, (1.0 - 2.0 * aPlace.y) * near / ${MARGIN.y.toFixed(2)}, -at.y * 0.8, 1.0);
  vPlace = aPlace;
  vUp = vec2(-sin(angle), cos(angle));
}`;

const FRAGMENT = `#version 300 es
precision highp float;
in vec2 vPlace;
in vec2 vUp;
uniform sampler2D uFront, uBack;
uniform float uTurn, uTall, uWide;
out vec4 color;
void main() {
  bool front = gl_FrontFacing;
  vec3 ink = front ? texture(uFront, vPlace).rgb : texture(uBack, vec2(1.0 - vPlace.x, vPlace.y)).rgb;
  vec2 up = normalize(vUp) * (front ? 1.0 : -1.0);
  float lifted = smoothstep(0.0, 0.12, uTurn) * smoothstep(1.0, 0.88, uTurn);
  float light = max(dot(up, normalize(vec2(-0.45, 0.9))), 0.0);
  float shine = pow(max(dot(up, normalize(vec2(-0.3, 0.95))), 0.0), 18.0);
  ink = ink * mix(1.0, 0.4 + 0.65 * light, lifted) + vec3(0.74, 0.68, 0.52) * shine * 0.13 * lifted;
  // The same hollow near the spine as on the pages lying flat, and the edge of the paper.
  ink *= 1.0 - 0.6 * max(0.0, 1.0 - vPlace.x / 0.09);
  vec2 rim = min(vPlace, 1.0 - vPlace) * vec2(uWide, uWide * uTall);
  ink = mix(ink, vec3(0.95, 0.93, 0.87), 0.22 * (1.0 - smoothstep(0.6, 1.8, min(rim.x + step(vPlace.x, 0.5) * 9.0, rim.y))));
  color = vec4(ink, 1.0);
}`;

const STEPS = 64;

export class Leaf {
  /** Throws when the computer has no WebGL 2. */
  constructor(canvas) {
    const gl = canvas.getContext("webgl2", { alpha: true, antialias: true });
    if (!gl) throw new Error("WebGL 2 is not available");
    Object.assign(this, { canvas, gl, pictures: new Map() });
    const program = gl.createProgram();
    for (const [kind, source] of [[gl.VERTEX_SHADER, VERTEX], [gl.FRAGMENT_SHADER, FRAGMENT]]) {
      const shader = gl.createShader(kind);
      gl.shaderSource(shader, source);
      gl.compileShader(shader);
      gl.attachShader(program, shader);
    }
    gl.linkProgram(program);
    if (!gl.getProgramParameter(program, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(program) || "The leaf cannot be drawn");
    gl.useProgram(program);
    this.at = (name) => gl.getUniformLocation(program, name);
    const points = [];
    for (let step = 0; step <= STEPS; step++) for (let row = 0; row <= 8; row++) points.push(step / STEPS, row / 8);
    const order = [];
    for (let step = 0; step < STEPS; step++) for (let row = 0; row < 8; row++) {
      const corner = step * 9 + row;
      order.push(corner, corner + 1, corner + 9, corner + 9, corner + 1, corner + 10);
    }
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(points), gl.STATIC_DRAW);
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, new Uint16Array(order), gl.STATIC_DRAW);
    const place = gl.getAttribLocation(program, "aPlace");
    gl.enableVertexAttribArray(place);
    gl.vertexAttribPointer(place, 2, gl.FLOAT, false, 0, 0);
    gl.enable(gl.DEPTH_TEST);
    gl.uniform1i(this.at("uFront"), 0);
    gl.uniform1i(this.at("uBack"), 1);
    this.count = order.length;
    this.smooth = gl.getExtension("EXT_texture_filter_anisotropic");
  }

  /** The last six pictures stay on the graphics card. `null` is a blank page. */
  picture(image) {
    const { gl, pictures } = this;
    let texture = pictures.get(image);
    pictures.delete(image);
    if (!texture) {
      texture = gl.createTexture();
      gl.bindTexture(gl.TEXTURE_2D, texture);
      if (image) gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, image);
      else gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 1, 1, 0, gl.RGBA, gl.UNSIGNED_BYTE, new Uint8Array([16, 19, 12, 255]));
      gl.generateMipmap(gl.TEXTURE_2D);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE);
      gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE);
      if (this.smooth) gl.texParameterf(gl.TEXTURE_2D, this.smooth.TEXTURE_MAX_ANISOTROPY_EXT, 8);
    }
    pictures.set(image, texture);
    if (pictures.size > 6) {
      const [oldest, unused] = pictures.entries().next().value;
      gl.deleteTexture(unused);
      pictures.delete(oldest);
    }
    return texture;
  }

  /** @param turn 0 lies on the right, 1 on the left */
  draw(front, back, turn, width, height) {
    const { gl, canvas } = this;
    const ratio = Math.min(devicePixelRatio || 1, 2);
    const [wide, high] = [Math.round(width * 2 * MARGIN.x * ratio), Math.round(height * MARGIN.y * ratio)];
    if (canvas.width !== wide || canvas.height !== high) {
      Object.assign(canvas, { width: wide, height: high });
      Object.assign(canvas.style, { width: `${wide / ratio}px`, height: `${high / ratio}px` });
    }
    const [a, b] = [this.picture(front), this.picture(back)];
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, a);
    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, b);
    gl.viewport(0, 0, wide, high);
    gl.clearColor(0, 0, 0, 0);
    gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);
    gl.uniform1f(this.at("uTurn"), turn);
    gl.uniform1f(this.at("uTall"), height / width);
    gl.uniform1f(this.at("uWide"), width * ratio);
    gl.drawElements(gl.TRIANGLES, this.count, gl.UNSIGNED_SHORT, 0);
  }
}
