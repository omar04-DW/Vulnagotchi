// The book: which pages lie open, and how a hand, a key or a link turns them.

import { Leaf } from "./leaf.js";
import { PAGES } from "./pages.js";

const RATIO = 210 / 297;
const LAST = PAGES.length;
const find = (id) => document.getElementById(id);
const [stage, book] = [find("stage"), find("book")];
const [left, right] = book.querySelectorAll(".page");
const canvas = book.querySelector("canvas");
const calm = matchMedia("(prefers-reduced-motion: reduce)");

let leaf = null;
try {
  leaf = new Leaf(canvas);
} catch {
  // Without a graphics card, the pages change without turning.
}

let single = false;
let page = 1;
let turning = null;
let width = 0;
let height = 0;

const clamp = (value, low, high) => Math.min(high, Math.max(low, value));
/** An open book shows an even page on the left and an odd one on the right. */
const openAt = (number) => (single ? { left: 0, right: number } : { left: number - (number % 2), right: number - (number % 2) + 1 });
const exists = (number) => number >= 1 && number <= LAST;
const same = (a, b) => a.left === b.left && a.right === b.right;
/** A closed book is centred on its cover. */
const shiftOf = (open) => (exists(open.left) ? 0 : -0.5) + (exists(open.right) ? 0 : 0.5);

const images = new Map();
function imageOf(number) {
  if (!exists(number)) return null;
  if (!images.has(number)) {
    const image = new Image();
    image.src = `book/pages/${String(number).padStart(2, "0")}.webp`;
    image.alt = `Page ${number}. ${PAGES[number - 1].text}`;
    image.draggable = false;
    images.set(number, image);
  }
  return images.get(number);
}
const ready = (...numbers) => Promise.all(numbers.filter(exists).map((number) => imageOf(number).decode().catch(() => {})));

function linksOf(number) {
  return PAGES[number - 1].links.map(({ to, label, box: [x, y, w, h] }) => {
    const link = document.createElement("a");
    link.href = typeof to === "number" ? `#page-${to}` : to;
    link.setAttribute("aria-label", label);
    Object.assign(link.style, { left: `${x}%`, top: `${y}%`, width: `${w}%`, height: `${h}%` });
    return link;
  });
}

function lay(side, number) {
  if (side.dataset.page === String(number)) return;
  side.dataset.page = number;
  side.replaceChildren(...(exists(number) ? [imageOf(number), ...linksOf(number)] : []));
}

function shift(value) {
  book.style.setProperty("--shift", `${value * width}px`);
}

function rest() {
  const open = openAt(page);
  turning = null;
  book.classList.remove("turning");
  for (const side of [left, right]) side.style.setProperty("--shade", 0);
  lay(left, open.left);
  lay(right, open.right);
  shift(shiftOf(open));
  const shown = [open.left, open.right].filter(exists);
  find("where").textContent = `${shown.length > 1 ? `Pages ${shown.join(" et ")}` : `Page ${shown[0]}`} sur ${LAST}`;
  find("previous").disabled = shown[0] === 1;
  find("next").disabled = shown.at(-1) === LAST;
  history.replaceState(null, "", `#page-${shown[0]}`);
  // The next pages are ready before the hand reaches them.
  for (const near of [shown.at(-1) + 1, shown.at(-1) + 2, shown[0] - 1, shown[0] - 2]) imageOf(near);
}

function show() {
  const { from, to, front, back, turn } = turning;
  leaf.draw(imageOf(front), imageOf(back), turn, width, height);
  const lifted = Math.sin(Math.PI * turn);
  right.style.setProperty("--shade", 0.55 * lifted * (turn < 0.5 ? 1 : 0.6));
  left.style.setProperty("--shade", 0.55 * lifted * (turn < 0.5 ? 0.3 : 1));
  const done = turning.forward ? turn : 1 - turn;
  shift(shiftOf(from) + (shiftOf(to) - shiftOf(from)) * done * done * (3 - 2 * done));
}

/** Lifts the sheet between two openings. Whole chapters move as a single sheet. */
function lift(target) {
  const [from, to] = [openAt(page), openAt(target)];
  const forward = target > page;
  const [low, high] = forward ? [from, to] : [to, from];
  turning = { from, to, forward, target, front: low.right, back: high.left, turn: forward ? 0 : 1, speed: 0, goal: null };
  show();
  book.classList.add("turning");
  lay(left, low.left);
  lay(right, high.right);
}

let previous = 0;
function frame(now) {
  if (!turning || turning.goal === null) return;
  // Small equal steps: a slow computer shows fewer pictures, but the sheet takes the same time.
  const gap = clamp((now - previous) / 1000, 0.001, 0.25);
  const steps = Math.ceil(gap / 0.016);
  previous = now;
  for (let index = 0; index < steps; index++) {
    turning.speed += ((turning.goal - turning.turn) * 46 - turning.speed * 13) * (gap / steps);
    turning.turn = clamp(turning.turn + turning.speed * (gap / steps), 0, 1);
  }
  if (Math.abs(turning.goal - turning.turn) < 0.002 && Math.abs(turning.speed) < 0.06) {
    if ((turning.goal === 1) === turning.forward) page = turning.target;
    rest();
    return;
  }
  show();
  requestAnimationFrame(frame);
}

function release(finish) {
  turning.goal = finish === turning.forward ? 1 : 0;
  previous = performance.now();
  requestAnimationFrame(frame);
}

let asked = 0;
async function go(target) {
  const mine = ++asked;
  if (turning) {
    if (turning.goal !== null && (turning.goal === 1) === turning.forward) page = turning.target;
    rest();
  }
  target = clamp(target, 1, LAST);
  const [from, to] = [openAt(page), openAt(target)];
  if (same(from, to)) return;
  await ready(from.left, from.right, to.left, to.right);
  if (mine !== asked || turning) return;
  if (!leaf || calm.matches) {
    page = target;
    rest();
    return;
  }
  lift(target);
  release(true);
}

const forward = () => go(openAt(page).right + 1);
const backward = () => go(single ? page - 1 : openAt(page).left - 1);

/** For the film of the README: a sheet stopped at a given moment. */
export async function pose(from, to, turn) {
  page = from;
  rest();
  await ready(...Object.values(openAt(from)), ...Object.values(openAt(to)));
  if (turn > 0) {
    lift(to);
    turning.turn = turn;
    show();
  }
}

// The hand: drag a sheet, or simply click on a page.
let hand = null;
book.addEventListener("pointerdown", (event) => {
  if (event.button || turning || document.body.classList.contains("zoomed") || event.target.closest("a")) return;
  const middle = book.getBoundingClientRect().left + width;
  hand = { x: event.clientX, middle, onRight: single ? event.clientX > middle + width / 2 : event.clientX > middle, moved: false, last: event.clientX, speed: 0 };
});
addEventListener("pointermove", (event) => {
  if (!hand) return;
  const way = event.clientX - hand.x;
  if (!hand.moved) {
    if (Math.abs(way) < 8) return;
    hand.moved = true;
    book.setPointerCapture(event.pointerId);
    const target = way < 0 ? openAt(page).right + 1 : single ? page - 1 : openAt(page).left - 1;
    const [from, to] = [openAt(page), openAt(target)];
    const drawn = [from.left, from.right, to.left, to.right].filter(exists).every((number) => imageOf(number).complete);
    if (!exists(target) || same(from, to) || !leaf || calm.matches || !drawn) {
      hand = null;
      go(target);
      return;
    }
    lift(target);
  }
  if (!turning) return;
  hand.speed = event.clientX - hand.last;
  hand.last = event.clientX;
  const reach = clamp(Math.abs(way) / (width * (single ? 1 : 1.7)), 0, 1);
  const pulled = way < 0 === turning.forward ? reach : 0;
  turning.turn = turning.forward ? pulled : 1 - pulled;
  show();
});
function drop(event) {
  if (!hand) return;
  const { moved, speed, onRight } = hand;
  hand = null;
  if (!moved) {
    if (event.type === "pointerup") onRight ? forward() : backward();
    return;
  }
  if (!turning) return;
  const done = turning.forward ? turning.turn : 1 - turning.turn;
  const thrown = turning.forward ? speed < -4 : speed > 4;
  release(event.type === "pointerup" && (done > 0.4 || (thrown && done > 0.04)));
}
addEventListener("pointerup", drop);
addEventListener("pointercancel", drop);

addEventListener("keydown", (event) => {
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  const action = { ArrowRight: forward, PageDown: forward, ArrowLeft: backward, PageUp: backward, Home: () => go(1), End: () => go(LAST) }[event.key];
  if (!action) return;
  event.preventDefault();
  action();
});
find("next").addEventListener("click", forward);
find("previous").addEventListener("click", backward);
const asPage = () => clamp(Number(/^#page-(\d+)$/.exec(location.hash)?.[1]) || 1, 1, LAST);
addEventListener("hashchange", () => go(asPage()));

function fit() {
  const zoomed = document.body.classList.contains("zoomed");
  const [room, tall] = [stage.clientWidth, stage.clientHeight];
  const wasSingle = single;
  single = room < tall * RATIO * 1.5;
  document.body.classList.toggle("single", single);
  width = zoomed ? Math.min(794, single ? 794 : 900) : Math.floor(Math.min(single ? room - 32 : (room - 64) / 2, (tall - 32) * RATIO));
  height = Math.round(width / RATIO);
  book.style.setProperty("--w", `${width}px`);
  book.style.setProperty("--h", `${height}px`);
  if (single !== wasSingle || !turning) rest();
}
find("zoom").addEventListener("click", ({ currentTarget }) => {
  const zoomed = document.body.classList.toggle("zoomed");
  currentTarget.setAttribute("aria-pressed", zoomed);
  currentTarget.textContent = zoomed ? "Réduire" : "Agrandir";
  fit();
  const open = openAt(page);
  // Start at the top of the first page that can be read.
  if (zoomed) stage.scrollTo(single || exists(open.left) ? 0 : width, 0);
});
const full = find("full");
full.hidden = !document.fullscreenEnabled;
full.addEventListener("click", () => (document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen()));
document.addEventListener("fullscreenchange", () => { full.textContent = document.fullscreenElement ? "Quitter le plein écran" : "Plein écran"; });

page = asPage();
new ResizeObserver(fit).observe(stage);
fit();
await ready(...Object.values(openAt(page)));
document.documentElement.dataset.ready = "";

// The panda of the program sits beside the book and watches the mouse. Without a graphics card,
// or on a narrow screen, only the wood is shown.
if (!calm.matches && innerWidth > 1000) import("../demo/forest/scene.js").then(({ Forest }) => {
  const forest = new Forest(find("wood"));
  if (forest.still) return;
  forest.away = 3;
  let last = 0;
  const paint = (now) => {
    requestAnimationFrame(paint);
    // Thirty pictures a second, and none while a page is turning.
    if (now - last < 31 || document.hidden || turning) return;
    const step = Math.min((now - last) / 1000, 0.1);
    last = now;
    forest.time += step;
    // Its place is in the margin, at the right of the open book.
    const margin = (innerWidth - 2 * width) / 2;
    forest.lift = 1.2;
    forest.frame(step, { shift: 1 - margin / innerWidth, light: 0.8 });
  };
  requestAnimationFrame(paint);
  find("wood").style.opacity = 1;
}).catch(() => {});
