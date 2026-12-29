"""Turns the panda of the web page into one file for the desktop: same body, same light, no browser."""

import base64

from stage import ROOT, stage

JS = """async () => {
  const { panda, bamboo, PIVOTS, BONE } = await import("/ui/forest/panda.js");
  const { FUR, SOLID } = await import("/ui/forest/shaders.js");
  const body = panda(0.4);
  const all = [body.fur, body.hard, bamboo(0.6)];
  const half = (value) => {
    const bits = new Uint32Array(new Float32Array([value]).buffer)[0];
    const [sign, exponent, rest] = [(bits >>> 16) & 0x8000, ((bits >>> 23) & 0xff) - 112, bits & 0x7fffff];
    if (exponent <= 0) return exponent < -10 ? sign : sign | (((rest | 0x800000) >> (1 - exponent)) + 0x1000) >> 13;
    return Math.min(sign | 0x7bff, (sign | (exponent << 10) | (rest >> 13)) + ((rest >> 12) & 1));
  };
  const out = [];
  const [u32, u16, f32] = [Uint32Array, Uint16Array, Float32Array].map((Kind) => (values) => out.push(new Uint8Array(new Kind(values).buffer)));
  u32(all.flatMap((mesh) => [mesh.points.length / 3, mesh.index.length]));
  const names = Object.keys(BONE).filter((name) => name !== "tail");
  for (const pivot of PIVOTS) { f32(names.flatMap((name) => pivot[name])); f32(pivot.tail.flat()); }
  for (const mesh of all) {
    const count = mesh.points.length / 3;
    if (count > 65535) throw new Error("too many points");
    const data = new DataView(new ArrayBuffer(count * 64));
    for (let index = 0; index < count; index++) {
      let place = index * 64;
      const halves = (list, size) => { for (let axis = 0; axis < 4; axis++, place += 2) data.setUint16(place, axis < size ? half(list[index * size + axis]) : 0, true); };
      const bytes = (list) => { for (let axis = 0; axis < 4; axis++, place++) data.setInt8(place, axis < 3 ? Math.round(list[index * 3 + axis] * 127) : 0); };
      halves(mesh.points, 3); halves(mesh.paint, 3); halves(mesh.finish, 4); halves(mesh.skin, 3); halves(mesh.hair, 4); halves(mesh.points2 ?? mesh.points, 3); halves(mesh.hair2 ?? mesh.hair, 4); bytes(mesh.normals); bytes(mesh.normals2 ?? mesh.normals);
    }
    out.push(new Uint8Array(data.buffer));
    u16(mesh.index);
    if (mesh.index.length % 2) u16([0]);
  }
  const joined = new Uint8Array(out.reduce((sum, part) => sum + part.length, 0));
  let at = 0;
  for (const part of out) { joined.set(part, at); at += part.length; }
  let text = "";
  for (let index = 0; index < joined.length; index += 32768) text += String.fromCharCode(...joined.subarray(index, index + 32768));
  const desktop = (code) => code.replace(/^#version 300 es\\nprecision highp float;/, "#version 330 core");
  return { body: btoa(text), count: joined.length, desktop: Object.fromEntries(Object.entries({ "fur.vert": FUR.vertex, "fur.frag": FUR.fragment, "solid.vert": SOLID.vertex, "solid.frag": SOLID.fragment }).map(([name, code]) => [name, desktop(code)])) };
}"""

with stage(64, 64) as page:
    made = page.evaluate(JS)
folder = ROOT / "src" / "pet" / "body"
folder.mkdir(exist_ok=True)
(folder / "panda.bin").write_bytes(base64.b64decode(made["body"]))
for name, code in made["desktop"].items():
    (folder / name).write_text(code, "utf-8", newline="\n")
print(f"{folder.relative_to(ROOT)}: {made['count'] // 1024} KB")
