// How the panda feels, and the ten rings of its tail.

import { h, icon, ring } from "../dom.js";
import { count, upper } from "../words.js";

const ORDER = ["bon", "cache", "conseil", "faible", "danger"];
const STATES = { bon: "Tout va bien", cache: "Caché", conseil: "Conseil", faible: "À réparer", danger: "Danger" };

export const worst = (checks) => checks.reduce((most, { state }) => (ORDER.indexOf(state) > ORDER.indexOf(most) ? state : most), "bon");
const inRing = (health, index) => health.checks.filter((check) => check.ring === index);

/** What to say of a ring, in a few words. */
function short(checks) {
  const many = (state) => checks.filter((check) => check.state === state).length;
  const [danger, weak, advice] = ["danger", "faible", "conseil"].map(many);
  if (danger) return danger > 1 ? `${danger} dangers` : "Danger";
  if (weak) return `${weak} à réparer`;
  if (advice) return `${advice} conseil${advice > 1 ? "s" : ""}`;
  return "Tout va bien";
}

function feeling({ checks }) {
  if (!checks.length) return ["Je regarde ton PC", "Une seconde, je fais le tour de ses protections"];
  const [danger, weak] = ["danger", "faible"].map((state) => checks.filter((check) => check.state === state));
  if (danger.length) return [danger.length > 1 ? `${upper(count(danger.length))} dangers me font peur` : "Un danger me fait peur", `${danger[0].title} : ${danger[0].seen.charAt(0).toLowerCase()}${danger[0].seen.slice(1)}`];
  if (weak.length) return [weak.length > 1 ? `${upper(count(weak.length))} choses m’inquiètent` : "Une chose m’inquiète", "Ma queue perd un peu de lumière. Choisis un anneau terni et je t’explique comment le rallumer"];
  return ["Je me sens bien ici", `J’ai regardé ${checks.length} réglages de ton PC et rien ne m’inquiète`];
}

function growth({ growth: grown, days }) {
  const left = Math.round(30 * (1 - grown));
  const age = grown >= 1 ? "Adulte" : grown > 0.45 ? "Jeune panda" : "Bébé panda";
  return h("div", { class: "growth" },
    h("p", null, h("strong", null, age), h("span", { class: "muted" }, `${days} jour${days > 1 ? "s" : ""} sans danger`)),
    h("progress", { max: 1, value: Math.max(0.03, grown), "aria-label": "Croissance" }),
    h("p", { class: "muted" }, grown >= 1 ? "Il a fini de grandir" : `Encore ${left} jour${left > 1 ? "s" : ""} sans danger pour devenir adulte`));
}

export function forest({ state: { health }, hover }) {
  const [title, text] = feeling(health);
  return h("section", { class: "column", key: "forest" },
    h("h1", null, title), h("p", { class: "lead" }, text),
    health.checks.length > 0 && h("ol", { class: "rings" }, health.rings.map(({ name }, index) => {
      const checks = inRing(health, index);
      const state = worst(checks);
      return h("li", { key: index }, h("a", { class: state, href: `#/anneau/${index + 1}`, onpointerenter: () => hover(index), onpointerleave: () => hover(null), onfocus: () => hover(index), onblur: () => hover(null) }, ring(state), h("span", { class: "grow" }, name), h("span", { class: "state" }, short(checks))));
    })),
    health.checks.length > 0 && growth(health));
}

export function oneRing({ state: { health }, id, act }) {
  const index = Number(id) - 1;
  const about = health.rings[index];
  if (!about) return h("section", { class: "column", key: "lost" }, h("h1", null, "Cet anneau n’existe pas"), h("p", null, h("a", { href: "#/" }, "Retour à la forêt")));
  const checks = inRing(health, index).sort((a, b) => ORDER.indexOf(b.state) - ORDER.indexOf(a.state));
  return h("section", { class: "column", key: `ring-${index}` },
    h("a", { class: "back", href: "#/" }, icon("back"), "Tous les anneaux"),
    h("h1", null, about.name), h("p", { class: "lead" }, about.about),
    h("ul", { class: "checks" }, checks.map((check) => {
      const good = check.state === "bon";
      return h("li", { key: check.id }, h("details", { class: check.state, open: check.state === "danger" || check.state === "faible" },
        h("summary", null, ring(check.state), h("span", { class: "grow" }, h("strong", null, check.title), h("small", null, check.seen)), !good && h("span", { class: "state" }, STATES[check.state])),
        h("div", { class: "why" }, h("p", null, check.why),
          !good && check.state !== "cache" && h("p", null, h("strong", null, "Comment faire. "), check.how),
          h("button", { class: good ? null : "primary", onclick: () => act("open", { id: check.id }) }, icon("open"), good ? "Voir le réglage" : "Ouvrir le réglage"))));
    })),
    h("p", { class: "muted" }, "Je ne change jamais un réglage moi-même. Je t’ouvre la bonne page, et c’est toi qui décides"));
}
