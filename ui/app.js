// Puts together what the panda knows, the page being read and the world behind it.

import { h, morph, say as tell } from "./dom.js";
import { follow, post } from "./link.js";
import { brain, look, waiting } from "./pages/brain.js";
import { forest, oneRing, worst } from "./pages/forest.js";
import { near } from "./words.js";

const PAGES = { "": forest, anneau: oneRing, cerveau: brain };
const [top, page, labels] = ["top", "page", "labels"].map((id) => document.getElementById(id));
/** The picture above the words, in a window that is small or tall. The style sheet says the same. */
const stacked = matchMedia("(max-width: 899px), (max-aspect-ratio: 5/6)");
/** Where the column of words ends, in a wide window. */
const WORDS = 512;
/** What the person has chosen but not sent yet. */
const memory = {};
let [state, world, shown, gone, frightened] = [null, null, null, null, 0];

const route = () => {
  const [name, id] = location.hash.replace(/^#\/?/, "").split("/");
  return PAGES[name] ? { name, id } : { name: "", id: undefined };
};

/** Asks the program for something. The new state arrives by itself afterwards. */
async function act(what, body, refused = tell) {
  try {
    return await post(what, body);
  } catch (error) {
    refused(error.message);
    return undefined;
  }
}

function choose(id) {
  memory.task = id;
  render();
}

const mark = () => h("img", { class: "mark", src: "icon.svg", alt: "", width: 28, height: 28 });

function render() {
  if (gone) {
    morph(page, [h("section", { class: "column", key: "gone" }, h("h1", null, "Il est parti"), h("p", { class: "lead" }, gone))]);
    if (world) world.forest.mood = "asleep";
    return;
  }
  if (!state) return;
  const { name, id } = route();
  const late = state.tasks.filter((task) => task.done === null && task.due !== null && task.due <= state.now).length;
  const link = (path, label, on, extra) => h("a", { href: `#/${path}`, "aria-current": on ? "page" : null }, label, extra);
  morph(top, [h("a", { class: "brand", href: "#/" }, mark(), "Vulnagotchi"), h("nav", { "aria-label": "Pages" }, link("", "Forêt", name !== "cerveau"), link("cerveau", "Cerveau", name === "cerveau", late > 0 && h("span", { class: "count", "aria-label": `${late} en attente` }, late)))]);
  morph(page, [PAGES[name]({ state, act, id, memory, refresh: render, choose, hover: (index) => { if (world) { world.forest.hot = index; world.dirty = true; } } })]);
  document.body.dataset.page = name || "foret";
  const place = `${name}/${id ?? ""}`;
  if (place !== shown) {
    if (shown !== null) { scrollTo(0, 0); page.focus({ preventScroll: true }); }
    shown = place;
  }
  if (world) stage(name, id);
}

/** Tells the world what to show. */
function stage(name, id) {
  const { health, tasks, now } = state;
  const narrow = stacked.matches;
  const { forest: wood } = world;
  Object.assign(world, { shift: narrow ? 0 : Math.max(name === "anneau" ? 0.42 : 0.36, WORDS / innerWidth), shade: narrow ? 0 : name === "" ? 0.72 : 0.94, memoriesGoal: id === "souvenirs" ? 1 : 0, dirty: true });
  world.settled = 0;
  world.renderer.words = WORDS / innerWidth;
  wood.lift = narrow ? -1.1 : 0;
  // The camera steps back until the whole panda fits beside the words.
  wood.away = narrow ? null : Math.max(1, (0.77 * innerHeight) / (innerWidth - WORDS - 12));
  wood.near = name === "anneau" && health.rings[id - 1] ? id - 1 : null;
  if (name !== "") wood.hot = wood.near;
  const most = worst(health.checks);
  wood.mood = !health.checks.length ? "calm" : most === "danger" ? (performance.now() < frightened ? "scared" : "sick") : most === "faible" ? "calm" : "happy";
  wood.rings = health.rings.map((_, index) => ({ danger: 0, faible: 0.42 })[worst(health.checks.filter((check) => check.ring === index))] ?? 1);
  wood.size = 0.92 + 0.12 * health.growth;
  world.tell = (head) => {
    head.show(waiting(state.tasks).map((task) => ({ id: task.id, look: look(task, state.now), text: task.text, due: task.due })));
    const lines = JSON.stringify(state.health.diary);
    if (lines !== memory.lines) { memory.lines = lines; head.remember(state.health.diary); }
    head.near = route().id === "souvenirs" ? null : memory.task ?? null;
    if (head.near !== null && !head.tasks.some((task) => task.id === head.near)) head.near = null;
  };
  if (world.brain) world.tell(world.brain);
  world.go(name === "cerveau" ? "brain" : "forest");
}

/** The words that follow the cells. */
function float() {
  const head = world.brain;
  const inside = head && world.where > 0.86 && route().id !== "souvenirs";
  const wanted = inside ? head.tasks.slice(0, 9).map((task) => ({ task, at: head.project(task.place) })).filter(({ at }) => at && at.far > 1.6 && at.far < 17 && at.y < 0.86 && at.y > 0.06 && at.x < 0.94 && at.x * innerWidth > (stacked.matches ? 100 : 600)) : [];
  // The closest words win: two names are never written one over the other.
  const kept = [];
  for (const one of wanted.sort((a, b) => (b.task.id === head.near) - (a.task.id === head.near) || a.at.far - b.at.far)) {
    one.x = one.at.x * innerWidth;
    one.y = one.at.y * innerHeight + (0.42 * innerHeight) / one.at.far;
    if (!kept.some(({ x, y }) => Math.abs(x - one.x) < 190 && Math.abs(y - one.y) < 60)) kept.push(one);
  }
  kept.sort((a, b) => a.task.id - b.task.id);
  morph(labels, kept.map(({ task }) => h("p", { key: task.id, class: `${task.look}${task.id === head.near || task.id === memory.over ? " near" : ""}` }, h("strong", null, task.text), task.due !== null && h("span", null, near(task.due, state.now)))));
  kept.forEach(({ x, y, at }, index) => {
    const node = labels.children[index];
    node.style.transform = `translate(${x.toFixed(1)}px, ${y.toFixed(1)}px) translateX(-50%)`;
    node.style.opacity = Math.min(1, 7 / at.far) * Math.min(1, (world.where - 0.86) / 0.1);
  });
}

/** The cell under the mouse. */
function cell(x, y) {
  const found = world.brain?.tasks.map((task) => ({ task, at: world.brain.project(task.place) })).filter(({ at }) => at && at.far > 1).map(({ task, at }) => ({ task, away: Math.hypot((at.x - x) * innerWidth, (at.y - y) * innerHeight) * at.far / innerHeight })).filter(({ away }) => away < 0.6).sort((a, b) => a.away - b.away)[0];
  return found?.task.id ?? null;
}

/** True when the mouse is over the picture, and not over words. */
const free = ({ target }) => target === document.documentElement || target === document.body || target === page || target.id === "world";

let old = [0, 0];
addEventListener("pointermove", (event) => {
  if (!world || !state) return;
  const [x, y] = [event.clientX / innerWidth, event.clientY / innerHeight];
  if (world.brain) world.brain.pointer = [x * 2 - 1, 1 - y * 2];
  let hand = false;
  if (free(event)) {
    if (world.inside) { memory.over = cell(x, y); hand = memory.over !== null; } else {
      const under = world.forest.at(x, y);
      if (under === "panda") world.forest.pet(Math.min(0.12, Math.hypot(event.clientX - old[0], event.clientY - old[1]) / 260));
      if (route().name === "") world.forest.hot = typeof under === "number" ? under : null;
      hand = typeof under === "number";
    }
  } else memory.over = null;
  document.documentElement.classList.toggle("hand", hand);
  old = [event.clientX, event.clientY];
});
addEventListener("click", (event) => {
  if (!world || !state || !free(event)) return;
  const [x, y] = [event.clientX / innerWidth, event.clientY / innerHeight];
  if (world.inside) { if (route().id !== "souvenirs") choose(cell(x, y)); return; }
  const under = world.forest.at(x, y);
  if (typeof under === "number") location.hash = `#/anneau/${under + 1}`;
});
addEventListener("wheel", (event) => {
  // Over the picture, the wheel goes deeper in the head.
  if (!world?.inside || !free(event) || !world.brain.tasks.length) return;
  memory.task = null;
  world.brain.near = null;
  world.brain.depth = Math.max(0, Math.min(world.brain.tasks.length - 1, world.brain.depth + Math.sign(event.deltaY) * 0.5));
}, { passive: true });
addEventListener("keydown", (event) => { if (event.key === "Escape" && memory.task) choose(null); });
addEventListener("resize", render);
addEventListener("hashchange", () => { if (world) world.forest.hot = null; render(); });
addEventListener("scroll", () => top.classList.toggle("over", scrollY > 8), { passive: true });

follow((next) => {
  if (state?.health.checks.length && worst(next.health.checks) === "danger" && worst(state.health.checks) !== "danger") {
    frightened = performance.now() + 7000;
    setTimeout(render, 7100);
  }
  // The clock of the program and ours tell the same minute.
  const turn = state && next.asked.times !== state.asked.times;
  [state, gone, memory.now] = [next, null, next.now];
  document.title = "Vulnagotchi";
  if (turn) location.hash = `#/${next.asked.page}`;
  render();
}, (reason) => {
  gone = reason;
  // The panda looks for its window by this name: a dead one must not be brought back.
  document.title = "Vulnagotchi est parti";
  render();
});

// The pages are already useful before the picture is ready, and also without it.
import("./world.js").then(({ World }) => {
  world = new World(document.getElementById("world"));
  world.after = float;
  window.world = world;
  if (route().name === "cerveau") world.open().then(() => { world.where = 1; });
  document.body.dataset.world = "on";
  render();
  // The head is ready before the first trip.
  setTimeout(() => world.open(), 2500);
}).catch((error) => { console.warn(error.message); document.body.dataset.world = "off"; });
