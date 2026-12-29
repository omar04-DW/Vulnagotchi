// What the panda says out loud. Beside the picture, its bubble follows its head. In a small window,
// or without the picture, the same bubble is at the top of the page.

import { h, tidy } from "../dom.js";
import { count, many } from "../words.js";

const BROKEN = ["danger", "faible"];
const standing = (attack) => attack.walls.filter(({ stands }) => stands).length;
export const imagining = ({ health }) => health.pretend.length > 0;

/** What is left to repair, the most useful first, without what the person does not want to hear. */
export function worries({ health }) {
  const by = new Map(health.checks.map((check) => [check.id, check]));
  const list = health.repairs.map(({ id }) => by.get(id)).filter((check) => BROKEN.includes(check?.state) && !health.quiet.includes(check.id));
  return list.sort((a, b) => BROKEN.indexOf(a.state) - BROKEN.indexOf(b.state));
}

const link = (href, text) => h("a", { class: "button", href }, text);
const back = (act) => h("button", { onclick: () => act("pretend", { list: [] }) }, "Revenir à la réalité");

/** The weakest attack: the one that arrives, or has the fewest walls left. */
export const weakest = ({ attacks }) => attacks.toSorted((a, b) => b.arrives - a.arrives || standing(a) / a.walls.length - standing(b) / b.walls.length)[0];

function home({ state, memory, act, refresh }) {
  if (imagining(state)) return { text: "C’est pour de faux, mais ça me fait bizarre. En vrai, rien n’a changé", actions: [back(act)] };
  const list = worries(state);
  if (list.length) {
    const place = (memory.worry ?? 0) % list.length;
    const check = list[place];
    return { text: check.say, note: list.length > 1 && `${place + 1} sur ${list.length}`, actions: [link(`#/anneau/${check.ring + 1}/${check.id}`, "Explique-moi"), list.length > 1 && h("button", { onclick: () => { memory.worry = place + 1; refresh(); } }, "Et ensuite ?")] };
  }
  const advice = state.health.checks.filter((check) => check.state === "conseil" && !state.health.quiet.includes(check.id));
  if (advice.length) return { text: `Rien de grave. J’ai quand même ${many(advice.length, "petit conseil").replace(/^une/, "un").replace("petit conseils", "petits conseils")}`, actions: [link(`#/anneau/${advice[0].ring + 1}/${advice[0].id}`, "Montre-moi")] };
  return { text: "Je me sens bien ici. Tu me grattes derrière l’oreille ?", actions: [] };
}

function ring({ state: { health }, id }) {
  const mine = health.checks.filter((check) => check.ring === Number(id) - 1);
  const order = ["danger", "faible", "conseil"];
  const check = mine.filter(({ state }) => order.includes(state)).sort((a, b) => order.indexOf(a.state) - order.indexOf(b.state))[0];
  return mine.length ? { text: check ? check.say : "Cet anneau brille. Merci de t’en occuper", actions: [] } : null;
}

function attack({ state: { health }, id, memory }) {
  const one = health.attacks.find((other) => other.id === (id ?? memory.attack)) ?? weakest(health);
  if (!one) return null;
  const left = standing(one);
  const text = one.arrives ? `« ${one.title} » arrive jusqu’à moi. J’ai peur` : left === 1 && one.walls.length > 1 ? `Contre « ${one.title} », il ne me reste qu’un mur` : left === one.walls.length ? `« ${one.title} » ? Même pas peur, tous mes murs tiennent` : `« ${one.title} » s’écrase sur un mur. Il m’en reste ${count(left)}`;
  return { text, below: true, actions: [] };
}

function whatIf({ state: { health }, act }) {
  const now = health.attacks.filter(({ arrives }) => arrives).length;
  const { arriving } = health.real;
  if (!health.pretend.length) return { text: "Vas-y, éteins quelque chose. C’est pour de faux, promis", actions: [] };
  const text = now > arriving ? `Aïe. Là, ${many(now, "attaque")} ${now > 1 ? "arrivent" : "arrive"} jusqu’à moi` : health.pretend.some(({ fixed }) => !fixed) ? "Ça pique un peu, mais mes autres murs tiennent" : "Ah, je respire mieux. On le fait pour de vrai ?";
  return { text, below: health.attacks.some(({ arrives }) => arrives), actions: [back(act)] };
}

const SPEECHES = { "": home, anneau: ring, attaques: attack, attaque: attack, "et-si": whatIf };
export const speech = (name, context) => (context.state.health.checks.length ? SPEECHES[name]?.(context) ?? null : null);

/** How long it takes to say it, in seconds. */
export const length = ({ text }) => text.split(" ").length * 0.075 + 0.2;

/** The words come one by one, like when someone talks. */
export function bubble({ text, note, actions }, floating) {
  const words = tidy(text).split(" ").flatMap((word, index) => [h("span", { class: "word", vars: { "--i": index } }, word), " "]);
  const buttons = actions.filter(Boolean);
  return h("div", { key: `says-${text}`, class: `says${floating ? " floating" : ""}` },
    !floating && h("img", { src: "icon.svg", alt: "", width: 32, height: 32 }),
    h("div", null, h("p", null, words),
      (buttons.length > 0 || note) && h("div", { class: "actions" }, buttons, note && h("small", null, note))));
}
