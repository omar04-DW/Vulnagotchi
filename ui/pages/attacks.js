// Twelve known attacks, played with the settings of this computer, and the repairs that help the most.

import { h, icon, ring } from "../dom.js";
import { many, upper } from "../words.js";
import { imagining, weakest } from "./speech.js";

const standing = (attack) => attack.walls.filter(({ stands }) => stands).length;
const named = (health, id) => health.checks.find((check) => check.id === id);
const wallsOf = (attack) => h("span", { class: "walls", "aria-hidden": "true" }, attack.walls.map(({ stands }) => ring(stands ? "bon" : "danger")));

export const pretending = (state, act) => imagining(state) && h("p", { class: "pretending" }, h("span", { class: "grow" }, "Tu imagines. Ton PC, lui, n’a pas changé"), h("button", { onclick: () => act("pretend", { list: [] }) }, "Revenir à la réalité"));

function best({ state: { health }, act }) {
  const [first, ...others] = health.repairs.filter(({ id, helps }) => helps && !health.quiet.includes(id));
  if (!first) return h("p", { class: "lead" }, "Il n’y a rien à réparer : tous mes murs tiennent");
  const check = named(health, first.id);
  const why = ({ helps, stops }) => (stops ? `Elle arrête ${many(stops, "attaque")} à elle seule` : `Elle remonte un mur contre ${many(helps, "attaque")}`);
  return h("section", { class: "best" },
    h("h2", null, "La réparation qui aide le plus"),
    h("p", null, h("strong", null, check.title), h("small", null, check.seen)),
    h("p", { class: "soft" }, `${why(first)}. ${check.minutes} min${check.restart ? ", avec un redémarrage" : ""}`),
    h("div", { class: "actions" }, h("button", { class: "primary", onclick: () => act("open", { id: check.id }) }, icon("open"), "Ouvrir le réglage"), h("a", { class: "button", href: `#/anneau/${check.ring + 1}/${check.id}` }, "Explique-moi")),
    others.length > 0 && h("details", null, h("summary", null, `Les suivantes, ${others.length}`),
      h("ol", { class: "rows" }, others.map((repair) => { const next = named(health, repair.id); return h("li", { key: repair.id }, h("a", { href: `#/anneau/${next.ring + 1}/${next.id}` }, ring(next.state), h("span", { class: "grow" }, next.title), h("span", { class: "state" }, many(repair.helps, "attaque")))); }))));
}

export function attacks(context) {
  const { state, act, play } = context;
  const { health } = state;
  const arriving = health.attacks.filter(({ arrives }) => arrives).length;
  const order = health.attacks.toSorted((a, b) => b.arrives - a.arrives || standing(a) / a.walls.length - standing(b) / b.walls.length);
  return h("section", { class: "column", key: "attacks" },
    h("h1", null, arriving ? `${upper(many(arriving, "attaque"))} ${arriving > 1 ? "arrivent" : "arrive"} jusqu’à moi` : "Aucune attaque n’arrive jusqu’à moi"),
    h("p", { class: "lead" }, "J’en connais douze. Je les joue dans ma tête avec les réglages de ton PC, sans jamais rien essayer pour de vrai"),
    // What is imagined must not send anyone to repair what works.
    pretending(state, act) || best(context),
    h("h2", { class: "over" }, "Les douze attaques"),
    h("ul", { class: "rows" }, order.map((attack) => h("li", { key: attack.id }, h("a", { class: attack.arrives ? "danger" : standing(attack) === 1 && attack.walls.length > 1 ? "faible" : null, href: `#/attaque/${attack.id}`, onpointerenter: () => play(attack.id), onfocus: () => play(attack.id) },
      h("span", { class: "grow" }, attack.title), h("span", { class: "state" }, attack.arrives ? "Elle arrive" : standing(attack) === 1 && attack.walls.length > 1 ? "Un seul mur" : "Bloquée"), wallsOf(attack))))),
    h("p", { class: "muted" }, "C’est un modèle simple, fait pour comprendre. Un vrai pirate peut toujours trouver un autre chemin"));
}

export function oneAttack({ state, act, id, focus }) {
  const { health } = state;
  const attack = health.attacks.find((other) => other.id === id);
  const back = h("a", { class: "back", href: "#/attaques" }, icon("back"), "Toutes les attaques");
  if (!attack) return h("section", { class: "column", key: "lost" }, back, h("h1", null, "Je ne connais pas cette attaque"));
  const blocked = attack.walls.findIndex(({ stands }) => stands);
  return h("section", { class: "column", key: `attack-${id}` }, back,
    h("h1", null, attack.title), h("p", { class: "lead" }, attack.start),
    pretending(state, act),
    h("ol", { class: "road" }, attack.walls.map((wall, index) => h("li", { key: index, class: `${wall.stands ? "bon" : "danger"}${blocked >= 0 && index > blocked ? " beyond" : ""}`, onpointerenter: () => focus(index), onpointerleave: () => focus(null) },
      ring(wall.stands ? "bon" : "danger"),
      h("div", null, h("p", null, wall.act),
        wall.stands ? h("p", { class: "holds" }, wall.holds) : h("p", { class: "fallen" }, "Ce mur est tombé"),
        !wall.stands && h("ul", null, wall.missing.map((missing) => { const check = named(health, missing); return h("li", { key: missing }, h("a", { href: `#/anneau/${check.ring + 1}/${missing}` }, `Réparer : ${check.title}`)); })))))),
    h("p", { class: `goal${attack.arrives ? " danger" : ""}` }, h("strong", null, attack.arrives ? "Il y arrive" : "Il n’y arrive pas"), h("span", null, attack.arrives ? attack.goal : `Sinon, ${attack.goal.charAt(0).toLowerCase()}${attack.goal.slice(1)}`)),
    h("p", null, h("a", { href: "#/et-si" }, "Et si une protection s’éteignait ?")));
}

/** The attack that is played around the panda. */
export const played = (name, id, { health }, memory) => {
  if (name === "attaque") return health.attacks.find((attack) => attack.id === id) ?? null;
  if (name === "attaques") return health.attacks.find((attack) => attack.id === memory.attack) ?? weakest(health);
  return name === "et-si" && health.pretend.length ? health.attacks.find(({ arrives }) => arrives) ?? null : null;
};
