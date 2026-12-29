// Plays the part of the program in the demonstration. The computer behind it is invented, and
// everything is forgotten when the page is closed.

import { say } from "./dom.js";
import { COMPUTER } from "./computer.js";
import { ATTACKS, CHECKS, RINGS } from "./knowledge.js";
import { after, understand } from "./when.js";

const now = () => { const at = new Date(); return Math.floor((at.getTime() - at.getTimezoneOffset() * 60_000) / 60_000); };
const start = now();
const DAY = 1440;

const real = CHECKS.map((check) => ({ ...check, state: COMPUTER[check.id]?.[0] ?? "bon", seen: COMPUTER[check.id]?.[1] ?? "Allumé" }));
let [pretend, quiet, watcher] = [[], [], () => {}];
let tasks = [["Sortir le chien", 24, "jour"], ["Envoyer mon CV", 190, ""], ["Réviser les réseaux", DAY + 75, "travail"], ["Rendre le livre à la bibliothèque", 3 * DAY, ""], ["Payer la cantine", 9 * DAY, "mois"], ["Acheter une lampe", null, ""]].map(([text, due, repeat], index) => ({ id: index + 1, text, due: due === null ? null : start + due, repeat, done: null }));
const diary = [
  [start - 12 * DAY, "Je suis né sur cet ordinateur", true], [start - 9 * DAY + 80, "Pare-feu sur les réseaux publics : éteint", false], [start - 9 * DAY + 92, "Pare-feu sur les réseaux publics : allumé", true],
  [start - 6 * DAY, "Protection en temps réel : allumée", true], [start - 2 * DAY - 200, "Logiciels dépassés : un lecteur vidéo de 2019", false], [start - 300, "Redémarrage en attente : une mise à jour attend que tu redémarres", false],
].map(([at, text, better]) => ({ at, text, better })).reverse();

// ---------------------------------------------------------------- the same thinking as src/attacks.rs
const BROKEN = ["conseil", "faible", "danger"];
const WORTH = { danger: 3, faible: 1, conseil: 0 };

/** The attacks on this computer, and the repairs, the most useful first. */
export function think(checks) {
  const wrong = new Set(checks.filter(({ state }) => BROKEN.includes(state)).map(({ id }) => id));
  const attacks = ATTACKS.map((attack) => {
    const walls = attack.walls.map((wall) => { const missing = checks.filter(({ id }) => wrong.has(id) && wall.needs.includes(id)).map(({ id }) => id); return { ...wall, missing, stands: !missing.length }; });
    return { ...attack, walls, arrives: walls.every(({ stands }) => !stands) };
  });
  const repairs = checks.filter(({ id }) => wrong.has(id)).map(({ id, state }) => {
    let [helps, stops, worth] = [0, 0, WORTH[state]];
    for (const { walls } of attacks) {
      const standing = walls.filter(({ stands }) => stands).length;
      for (const { missing } of walls.filter(({ missing }) => missing.includes(id))) {
        helps++;
        if (!standing && missing.length === 1) stops++;
        worth += 12 / ((1 + standing * standing) * missing.length);
      }
    }
    return { id, helps, stops, worth: worth + 20 * stops };
  }).sort((a, b) => b.worth - a.worth).map(({ id, helps, stops }) => ({ id, helps, stops }));
  return { attacks, repairs };
}

function state() {
  const felt = real.map((check) => { const one = pretend.find(({ id }) => id === check.id); return one ? { ...check, state: one.fixed ? "bon" : "danger", seen: one.fixed ? "Imaginé réparé" : "Imaginé éteint" } : check; });
  return {
    now: now(), tasks: structuredClone(tasks), asked: { times: 0, page: "" },
    health: {
      checks: felt, ...think(felt), quiet: [...quiet], pretend: structuredClone(pretend),
      real: { arriving: think(real).attacks.filter(({ arrives }) => arrives).length, states: real.map(({ id, state }) => ({ id, state })) },
      growth: 11 / 30, born: start - 12 * DAY, days: 12, rings: RINGS, diary: [...diary],
    },
  };
}
const told = () => watcher(state());

const ACTS = {
  understand: ({ sentence }) => understand(sentence, now()),
  remember({ sentence, due = null, repeat = "" }) {
    const { text } = understand(sentence, now());
    if (!text) throw new Error("Dis-moi quoi faire, pas seulement quand");
    if (due !== null && due <= now()) throw new Error("Cette date est déjà passée");
    const task = { id: Math.max(0, ...tasks.map(({ id }) => id)) + 1, text, due, repeat: due === null ? "" : repeat, done: null };
    tasks.push(task);
    return task;
  },
  change({ id, what, minutes }) {
    if (what === "forget") tasks = tasks.filter((task) => task.id !== id);
    const task = tasks.find((task) => task.id === id);
    if (!task) return;
    const next = what === "done" && task.due !== null ? after(task.repeat, task.due, Math.max(now(), task.due)) : null;
    if (what === "done") { if (next === null) task.done = now(); else task.due = next; }
    if (what === "undo") task.done = null;
    if (what === "later") task.due = now() + minutes;
  },
  pretend({ list }) { pretend = list.filter(({ id }) => real.some((check) => check.id === id)); },
  hush({ id, quiet: wanted }) { quiet = quiet.filter((other) => other !== id); if (wanted) quiet.push(id); },
  open({ id }) {
    const check = real.find((check) => check.id === id);
    if (!BROKEN.includes(check.state)) return say("Le vrai programme ouvrirait ici la page de Windows");
    say("Le vrai programme ouvre la page de Windows. Ici, on fait comme si tu venais de réparer");
    setTimeout(() => { Object.assign(check, { state: "bon", seen: "Réparé à l’instant" }); diary.unshift({ at: now(), text: `${check.title} : réparé`, better: true }); told(); }, 2200);
  },
};

export async function post(path, body = {}) {
  const answer = ACTS[path](structuredClone(body)) ?? null;
  if (path !== "understand") queueMicrotask(told);
  return answer;
}

export function follow(see) {
  watcher = see;
  told();
  let last = now();
  setInterval(() => { if (now() !== last) { last = now(); told(); } }, 1000);
}
