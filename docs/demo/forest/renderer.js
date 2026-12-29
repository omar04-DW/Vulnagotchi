// Draws one picture of the forest: shadows of the sun, the scene in high range with
// its layers of fur, the halo of what shines, then the film.

import { lookAt, multiply, orthographic, perspective } from "./math.js";
import { BACKGROUND, DEVELOP, FUR, GRAIN, HEART, SHADOW, SHRINK, SOLID, WIDEN } from "./shaders.js";

const SHADOW_SIZE = 1024;
const STEPS = 5;

export function compile(gl, { vertex, fragment }) {
  const program = gl.createProgram();
  for (const [type, source] of [[gl.VERTEX_SHADER, vertex], [gl.FRAGMENT_SHADER, fragment]]) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, source);
    gl.compileShader(shader);
    gl.attachShader(program, shader);
  }
  gl.linkProgram(program);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS) && !gl.isContextLost()) {
    throw new Error(gl.getAttachedShaders(program).map((shader) => gl.getShaderInfoLog(shader)).join("\n") || gl.getProgramInfoLog(program));
  }
  const places = {};
  for (let index = 0; index < gl.getProgramParameter(program, gl.ACTIVE_UNIFORMS); index++) {
    const name = gl.getActiveUniform(program, index).name.replace("[0]", "");
    places[name] = gl.getUniformLocation(program, name);
  }
  return { program, places };
}

export class Renderer {
  /** Throws when the computer has no WebGL 2: the page then works without the picture. */
  constructor(canvas) {
    this.canvas = canvas;
    const gl = canvas.getContext("webgl2", { alpha: false, antialias: false, powerPreference: "high-performance" });
    if (!gl) throw new Error("WebGL 2 indisponible");
    this.gl = gl;
    const info = gl.getExtension("WEBGL_debug_renderer_info");
    /** True when the processor does the work of a missing graphics card. */
    this.software = /swiftshader|llvmpipe|softpipe|software|basic render/i.test(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER));
    // Without this extension, the light is only less rich.
    this.rich = Boolean(gl.getExtension("EXT_color_buffer_float") || gl.getExtension("EXT_color_buffer_half_float"));
    gl.getExtension("OES_texture_float_linear");
    this.shadow = compile(gl, SHADOW);
    this.fur = compile(gl, FUR);
    this.solid = compile(gl, SOLID);
    this.background = compile(gl, BACKGROUND);
    this.grain = compile(gl, GRAIN);
    this.heart = compile(gl, HEART);
    /** How many layers of fur. */
    this.layers = this.software ? 12 : 30;
    this.shrink = compile(gl, SHRINK);
    this.widen = compile(gl, WIDEN);
    this.develop = compile(gl, DEVELOP);
    this.empty = gl.createVertexArray();
    this.depth = this.texture(SHADOW_SIZE, SHADOW_SIZE, gl.DEPTH_COMPONENT24);
    gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE);
    this.lampFrame = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.lampFrame);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, this.depth, 0);
    this.size = [0, 0];
    /** The part of the width where the words are. */
    this.words = 0.4;
    this.spare = [];
  }

  texture(width, height, format) {
    const { gl } = this;
    const texture = gl.createTexture();
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.texStorage2D(gl.TEXTURE_2D, 1, format, width, height);
    for (const [name, value] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE], [gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE]]) gl.texParameteri(gl.TEXTURE_2D, name, value);
    return texture;
  }

  picture(width, height) {
    const { gl } = this;
    const [w, h] = [Math.max(1, Math.round(width)), Math.max(1, Math.round(height))];
    const texture = this.texture(w, h, this.rich ? gl.RGBA16F : gl.RGBA8);
    const frame = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, frame);
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, texture, 0);
    this.spare.push(() => { gl.deleteTexture(texture); gl.deleteFramebuffer(frame); });
    return { texture, frame, w, h };
  }

  resize(width, height) {
    const { gl } = this;
    if (this.size[0] === width && this.size[1] === height) return;
    this.size = [width, height];
    this.canvas.width = width;
    this.canvas.height = height;
    for (const free of this.spare.splice(0)) free();
    this.scene = this.picture(width, height);
    const samples = this.software ? 0 : Math.min(4, gl.getParameter(gl.MAX_SAMPLES));
    const [color, depth] = [gl.createRenderbuffer(), gl.createRenderbuffer()];
    this.smooth = gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.smooth);
    for (const [buffer, format, place] of [[color, this.rich ? gl.RGBA16F : gl.RGBA8, gl.COLOR_ATTACHMENT0], [depth, gl.DEPTH_COMPONENT24, gl.DEPTH_ATTACHMENT]]) {
      gl.bindRenderbuffer(gl.RENDERBUFFER, buffer);
      gl.renderbufferStorageMultisample(gl.RENDERBUFFER, samples, format, width, height);
      gl.framebufferRenderbuffer(gl.FRAMEBUFFER, place, gl.RENDERBUFFER, buffer);
    }
    const { smooth } = this;
    this.spare.push(() => { gl.deleteRenderbuffer(color); gl.deleteRenderbuffer(depth); gl.deleteFramebuffer(smooth); });
    this.steps = Array.from({ length: STEPS }, (_, index) => this.picture(width / 2 ** (index + 1), height / 2 ** (index + 1)));
  }

  upload(mesh) {
    const { gl } = this;
    const body = gl.createVertexArray();
    gl.bindVertexArray(body);
    [["points", 3], ["normals", 3], ["paint", 3], ["finish", 4], ["skin", 3], ["hair", 4], ["points2", 3], ["normals2", 3], ["hair2", 4]].forEach(([name, size], place) => {
      gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
      gl.bufferData(gl.ARRAY_BUFFER, mesh[name] ?? mesh[name.slice(0, -1)], gl.STATIC_DRAW);
      gl.enableVertexAttribArray(place);
      gl.vertexAttribPointer(place, size, gl.FLOAT, false, 0, 0);
    });
    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, mesh.index, gl.STATIC_DRAW);
    gl.bindVertexArray(null);
    return { body, count: mesh.index.length };
  }

  /** Four numbers for each grain: its place, and one that makes it different. */
  grains(data) {
    const { gl } = this;
    const body = gl.createVertexArray();
    gl.bindVertexArray(body);
    gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
    gl.bufferData(gl.ARRAY_BUFFER, data, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 4, gl.FLOAT, false, 0, 0);
    gl.bindVertexArray(null);
    return { body, count: data.length / 4 };
  }

  use({ program, places }, values) {
    const { gl } = this;
    gl.useProgram(program);
    for (const [name, value] of Object.entries(values)) {
      const place = places[name];
      if (!place) continue;
      if (typeof value === "number") gl.uniform1f(place, value);
      else if (name === "uBones") gl.uniformMatrix4fv(place, false, value);
      else if (name === "uRings") gl.uniform1fv(place, value);
      else if (name === "uLamps" || name === "uWalls") gl.uniform4fv(place, value);
      else if (name === "uTints") gl.uniform3fv(place, value);
      else gl[{ 2: "uniform2fv", 3: "uniform3fv", 4: "uniform4fv" }[value.length] ?? "uniformMatrix4fv"](place, ...(value.length === 16 ? [false, value] : [value]));
    }
  }

  screen(step, target, texture, values) {
    const { gl } = this;
    gl.bindFramebuffer(gl.FRAMEBUFFER, target?.frame ?? null);
    gl.viewport(0, 0, target?.w ?? this.size[0], target?.h ?? this.size[1]);
    this.use(step, values);
    gl.activeTexture(gl.TEXTURE0);
    gl.bindTexture(gl.TEXTURE_2D, texture);
    gl.uniform1i(step.places.uPicture, 0);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }

  /**
   * @param actors [{ fur, solid, bones, model }]: `fur` and `solid` come from `upload`
   * @param shot { eye, target, angle, shift, sun, sunTarget, time, …the values of the shaders }
   */
  draw(actors, shot) {
    const { gl, size: [width, height] } = this;
    if (gl.isContextLost()) return;
    const { eye, target, angle, shift = 0, sun, sunTarget, grains, rain, values } = shot;
    const view = multiply(perspective(angle, width / height, 0.3, 60, shift), lookAt(eye, target));
    const shade = multiply(orthographic(6.4, 6.4, 0.5, 16), lookAt(sun, sunTarget));
    const shared = { ...values, uEye: eye, uSun: sun, uTime: shot.time, uShade: shade, uLayers: this.layers, uFine: this.software ? 60 : 88 };
    const each = (step, name, more, layers = 1) => {
      this.use(step, more);
      for (const actor of actors) {
        if (!actor[name]) continue;
        const count = layers > 1 ? Math.round(layers * (actor.thick ?? 1)) : 1;
        this.use(step, { uBones: actor.bones, uModel: actor.model, uStance: actor.stance ?? 0, uLayers: count });
        gl.bindVertexArray(actor[name].body);
        gl.drawElementsInstanced(gl.TRIANGLES, actor[name].count, gl.UNSIGNED_INT, 0, count);
      }
    };

    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.lampFrame);
    gl.viewport(0, 0, SHADOW_SIZE, SHADOW_SIZE);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    for (const name of ["fur", "solid"]) each(this.shadow, name, { ...shared, uView: shade });

    this.film(() => {
      gl.activeTexture(gl.TEXTURE0);
      gl.bindTexture(gl.TEXTURE_2D, this.depth);
      each(this.solid, "solid", { ...shared, uView: view });
      // The edge of each hair covers a part of the pixel only.
      gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE);
      gl.enable(gl.CULL_FACE);
      each(this.fur, "fur", { ...shared, uView: view }, this.layers);
      gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE);
      gl.disable(gl.CULL_FACE);

      gl.bindVertexArray(this.empty);
      gl.depthFunc(gl.LEQUAL);
      this.use(this.background, { ...shared, uBack: invert(view) });
      gl.drawArrays(gl.TRIANGLES, 0, 3);

      gl.enable(gl.BLEND);
      gl.blendFunc(gl.ONE, gl.ONE);
      gl.depthMask(false);
      for (const [amount, tint, falls] of [[1 - rain, [1.5, 1.05, 0.5], 0], [rain, [0.5, 0.6, 0.7], 1]]) {
        if (amount < 0.02) continue;
        this.use(this.grain, { uView: view, uHeight: height, uTime: shot.time, uRain: falls, uTint: tint, uAmount: amount });
        gl.bindVertexArray(grains.body);
        gl.drawArrays(gl.POINTS, 0, falls ? grains.count : Math.round(grains.count * 0.16));
      }
      shot.over?.(view, eye, height);
      gl.blendFunc(gl.ONE, gl.ONE_MINUS_SRC_ALPHA);
      gl.bindVertexArray(this.empty);
      for (const { x, y, z, age, sway } of shot.hearts ?? []) {
        this.use(this.heart, { uView: view, uHeight: height, uHeart: [x + 0.1 * Math.sin(age * 4 + sway), y + age * 0.5, z, age / 1.7] });
        gl.drawArrays(gl.POINTS, 0, 1);
      }
      gl.depthMask(true);
      gl.disable(gl.BLEND);
    }, { ...values, time: shot.time, light: shot.light, shadeLeft: shot.shadeLeft });
    this.view = view;
  }

  /** Lets `paint` draw in high range, then develops the picture: the halo, the lens, the film. */
  film(paint, { time, light = 1, shadeLeft = 0, ...values }) {
    const { gl, size: [width, height] } = this;
    if (gl.isContextLost()) return;
    gl.enable(gl.DEPTH_TEST);
    gl.disable(gl.BLEND);
    gl.depthMask(true);
    gl.bindFramebuffer(gl.FRAMEBUFFER, this.smooth);
    gl.viewport(0, 0, width, height);
    gl.clear(gl.DEPTH_BUFFER_BIT);
    paint();
    gl.disable(gl.DEPTH_TEST);

    gl.bindFramebuffer(gl.READ_FRAMEBUFFER, this.smooth);
    gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, this.scene.frame);
    gl.blitFramebuffer(0, 0, width, height, 0, 0, width, height, gl.COLOR_BUFFER_BIT, gl.NEAREST);

    gl.bindVertexArray(this.empty);
    this.steps.forEach((step, index) => this.screen(this.shrink, step, (this.steps[index - 1] ?? this.scene).texture, { uFirst: index ? 0 : 1 }));
    gl.enable(gl.BLEND);
    gl.blendFunc(gl.ONE, gl.ONE);
    for (let index = STEPS - 1; index > 0; index--) this.screen(this.widen, this.steps[index - 1], this.steps[index].texture, {});
    gl.disable(gl.BLEND);

    gl.activeTexture(gl.TEXTURE1);
    gl.bindTexture(gl.TEXTURE_2D, this.steps[0].texture);
    gl.useProgram(this.develop.program);
    gl.uniform1i(this.develop.places.uHalo, 1);
    this.screen(this.develop, null, this.scene.texture, { uDull: 0, ...values, uTime: time % 7, uLight: light, uShadeLeft: shadeLeft, uWords: this.words });
  }
}

export function invert(m) {
  const out = new Array(16);
  const s = [m[0] * m[5] - m[1] * m[4], m[0] * m[6] - m[2] * m[4], m[0] * m[7] - m[3] * m[4], m[1] * m[6] - m[2] * m[5], m[1] * m[7] - m[3] * m[5], m[2] * m[7] - m[3] * m[6]];
  const c = [m[8] * m[13] - m[9] * m[12], m[8] * m[14] - m[10] * m[12], m[8] * m[15] - m[11] * m[12], m[9] * m[14] - m[10] * m[13], m[9] * m[15] - m[11] * m[13], m[10] * m[15] - m[11] * m[14]];
  const d = 1 / (s[0] * c[5] - s[1] * c[4] + s[2] * c[3] + s[3] * c[2] - s[4] * c[1] + s[5] * c[0]);
  out[0] = (m[5] * c[5] - m[6] * c[4] + m[7] * c[3]) * d;
  out[1] = (m[2] * c[4] - m[1] * c[5] - m[3] * c[3]) * d;
  out[2] = (m[13] * s[5] - m[14] * s[4] + m[15] * s[3]) * d;
  out[3] = (m[10] * s[4] - m[9] * s[5] - m[11] * s[3]) * d;
  out[4] = (m[6] * c[2] - m[4] * c[5] - m[7] * c[1]) * d;
  out[5] = (m[0] * c[5] - m[2] * c[2] + m[3] * c[1]) * d;
  out[6] = (m[14] * s[2] - m[12] * s[5] - m[15] * s[1]) * d;
  out[7] = (m[8] * s[5] - m[10] * s[2] + m[11] * s[1]) * d;
  out[8] = (m[4] * c[4] - m[5] * c[2] + m[7] * c[0]) * d;
  out[9] = (m[1] * c[2] - m[0] * c[4] - m[3] * c[0]) * d;
  out[10] = (m[12] * s[4] - m[13] * s[2] + m[15] * s[0]) * d;
  out[11] = (m[9] * s[2] - m[8] * s[4] - m[11] * s[0]) * d;
  out[12] = (m[5] * c[1] - m[4] * c[3] - m[6] * c[0]) * d;
  out[13] = (m[0] * c[3] - m[1] * c[1] + m[2] * c[0]) * d;
  out[14] = (m[13] * s[1] - m[12] * s[3] - m[14] * s[0]) * d;
  out[15] = (m[8] * s[3] - m[9] * s[1] + m[10] * s[0]) * d;
  return out;
}
