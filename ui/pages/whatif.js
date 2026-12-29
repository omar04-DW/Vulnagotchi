// "What if": protections switched off, or repaired, in the imagination of the panda only.

import { h, ring } from "../dom.js";

const SCENES = [
  ["Sans antivirus", ["av-actif", "av-direct"]],
  ["Sans pare-feu", ["feu-public", "feu-prive", "feu-domaine"]],
  ["Jamais mis à jour", ["maj-date", "maj-relance", "version", "logiciels"]],
  ["Oui à tout", ["uac", "uac-question", "uac-ecran"]],
];
const well = (state) => state === "bon" || state === "cache";

export function whatIf({ state: { health }, act, memory }) {
  const arriving = health.attacks.filter(({ arrives }) => arrives);
  const real = new Map(health.real.states.map(({ id, state }) => [id, state]));
  const send = (list) => act("pretend", { list });
  // Imagining what is already true is not imagining.
  const turn = (ids, on, from = health.pretend) => send([...from.filter(({ id }) => !ids.includes(id)), ...ids.filter((id) => well(real.get(id)) !== on).map((id) => ({ id, fixed: on }))]);
  const broken = [...real].filter(([, state]) => !well(state)).map(([id]) => id);
  const same = (ids, fixed) => ids.filter((id) => well(real.get(id)) !== fixed).every((id) => health.pretend.some((one) => one.id === id && one.fixed === fixed)) && health.pretend.length > 0;
  const scene = (name, ids, fixed) => h("button", { "aria-pressed": same(ids, fixed) ? "true" : "false", onclick: () => (same(ids, fixed) ? turn(ids, !fixed) : turn(ids, fixed)) }, name);
  return h("section", { class: "column", key: "what-if" },
    h("h1", null, "Et si ?"),
    h("p", { class: "lead" }, "Éteins une protection pour de faux, et regarde ce qui arrive. Ton PC, lui, ne bouge pas"),
    h("div", { class: "result" },
      h("p", { class: arriving.length ? "danger" : null }, h("strong", null, arriving.length), h("span", null, arriving.length > 1 ? "attaques arrivent" : "attaque arrive")),
      h("p", null, h("strong", null, health.real.arriving), h("span", null, "en vrai")),
      health.pretend.length > 0 && h("button", { onclick: () => send([]) }, "Revenir à la réalité")),
    h("div", { class: "actions", role: "group", "aria-label": "Situations" }, SCENES.map(([name, ids]) => scene(name, ids, false)), broken.length > 0 && scene("Tout réparé", broken, true)),
    arriving.length > 0 && h("ul", { class: "rows" }, arriving.map((attack) => h("li", { key: attack.id }, h("a", { class: "danger", href: `#/attaque/${attack.id}` }, h("span", { class: "grow" }, attack.title), h("span", { class: "state" }, "Elle arrive"))))),
    h("h2", { class: "over" }, "Une par une"),
    h("div", { class: "switches" }, health.rings.map(({ name }, index) => {
      const mine = health.checks.filter((check) => check.ring === index);
      const off = mine.filter(({ state }) => !well(state)).length;
      return h("details", { key: index, open: memory.opened?.has(index), ontoggle: (event) => { (memory.opened ??= new Set())[event.target.open ? "add" : "delete"](index); } },
        h("summary", null, ring(off ? "danger" : "bon"), h("span", { class: "grow" }, name), h("span", { class: "state" }, off ? `${off} en moins` : "Allumé")),
        h("ul", null, mine.map((check) => h("li", { key: check.id }, h("label", null, h("span", { class: "grow" }, check.title), h("input", { type: "checkbox", role: "switch", checked: well(check.state), onchange: (event) => turn([check.id], event.target.checked) }))))));
    })));
}
