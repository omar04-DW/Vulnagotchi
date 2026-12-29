// A small DOM builder and a small comparison. Text always becomes a text node: the name of a
// program or of a file can never add markup here.

const SVG = "http://www.w3.org/2000/svg";
const LIVE = new Set(["value", "checked", "disabled"]);

/** In French, a sign like « or ? never stays alone at the end or the start of a line. */
export const tidy = (text) => text.replace(/« /g, "«\u00a0").replace(/ ([»?!:;])/g, "\u00a0$1").replace(/(\d) min/g, "$1\u00a0min");

function build(node, props, children) {
  node.props = props ?? {};
  for (const [key, value] of Object.entries(node.props)) set(node, key, value);
  node.append(...children.flat(4).filter((child) => child !== null && child !== undefined && child !== false && child !== "").map((child) => (typeof child === "string" ? tidy(child) : child)));
  return node;
}

function set(node, key, value) {
  if (key === "key" || key === "mount") return;
  if (key.startsWith("on")) node[key] = value ?? null;
  // Through the style object, because the page forbids styles written in attributes.
  else if (key === "vars") for (const [name, number] of Object.entries(value)) node.style.setProperty(name, number);
  else if (LIVE.has(key)) node[key] = value ?? false;
  else if (value === null || value === undefined || value === false) node.removeAttribute(key);
  else node.setAttribute(key, value === true ? "" : value);
}

/** h("p", { class: "soft" }, "text", node) */
export const h = (tag, props, ...children) => build(document.createElement(tag), props, children);
export const s = (tag, props, ...children) => build(document.createElementNS(SVG, tag), props, children);

const same = (a, b) => a.nodeType === b.nodeType && a.nodeName === b.nodeName && a.props?.key === b.props?.key;

/** Makes the children of `target` look like `wanted`, and touches only what is different. */
export function morph(target, wanted) {
  const old = [...target.childNodes];
  let place = 0;
  for (const next of wanted) {
    let index = old.findIndex((node) => node && same(node, next));
    // Without a key, only the node at the same place can be the same one.
    if (index >= 0 && !next.props?.key && index !== old.findIndex(Boolean)) index = -1;
    const kept = index >= 0 ? old[index] : null;
    if (kept) {
      old[index] = null;
      update(kept, next);
    }
    const node = kept ?? next;
    if (target.childNodes[place] !== node) target.insertBefore(node, target.childNodes[place] ?? null);
    place++;
  }
  for (const node of old) node?.remove();
}

function update(node, next) {
  if (node.nodeType === Node.TEXT_NODE) {
    if (node.data !== next.data) node.data = next.data;
    return;
  }
  for (const key of Object.keys(node.props)) if (!(key in next.props)) set(node, key, null);
  for (const [key, value] of Object.entries(next.props)) {
    // What the person is typing or choosing belongs to them.
    if (LIVE.has(key) ? node[key] !== (value ?? false) : key.startsWith("on") || key === "vars" || node.props[key] !== value) set(node, key, value);
  }
  node.props = next.props;
  morph(node, [...next.childNodes]);
}

const ICONS = {
  back: "M19 12H5M11 6l-6 6 6 6",
  up: "M7 14l5-5 5 5",
  down: "M7 10l5 5 5-5",
  left: "M14 7l-5 5 5 5",
  right: "M10 7l5 5-5 5",
  open: "M9 6h9v9M18 6 7 17",
  repeat: "M5 11a7 7 0 0 1 12-4l2 2M19 5v4h-4M19 13a7 7 0 0 1-12 4l-2-2M5 19v-4h4",
};
export const icon = (name) => s("svg", { class: "icon", viewBox: "0 0 24 24", "aria-hidden": "true" }, s("path", { d: ICONS[name] }));

/** One ring of the tail, seen a little from above. Its light says how the protection feels. */
export const ring = (state) => s("svg", { class: `ring ${state}`, viewBox: "0 0 24 24", "aria-hidden": "true" },
  s("ellipse", { class: "ring-back", cx: 12, cy: 10.5, rx: 8, ry: 4.5 }), s("path", { class: "ring-front", d: "M4 10.500c0 2.500 3.600 4.500 8 4.500s8-2 8-4.500v3.500c0 2.500-3.600 4.500-8 4.500s-8-2-8-4.500z" }));

let hiding = 0;
export function say(text) {
  const news = document.getElementById("news");
  clearTimeout(hiding);
  news.replaceChildren(h("p", null, text));
  hiding = setTimeout(() => news.replaceChildren(), 7000);
}

/** Asks before doing something that cannot be undone. */
export function ask({ title, text, yes, danger = true }) {
  return new Promise((resolve) => {
    const close = (answer) => { box.close(); box.remove(); resolve(answer); };
    const box = h("dialog", { "aria-labelledby": "ask", oncancel: () => close(false) },
      h("h2", { id: "ask" }, title), h("p", { class: "soft" }, text),
      h("div", { class: "actions" }, h("button", { class: danger ? "danger" : "primary", onclick: () => close(true) }, yes), h("button", { onclick: () => close(false) }, "Annuler")));
    document.body.append(box);
    box.showModal();
  });
}
