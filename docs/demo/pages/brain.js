// The head of the panda: what it must remember for you, and what it lived.

import { ask, h, icon, ring } from "../dom.js";
import { dayOf, near, repeatName, say } from "../words.js";
import { clock, due, empty, follow, promise } from "./draft.js";

/** How strongly a task shines. */
export function look(task, now) {
  if (task.due === null) return "free";
  if (task.due <= now) return "now";
  if (task.due - now <= 60) return "soon";
  return dayOf(task.due) === dayOf(now) ? "today" : "later";
}

export const waiting = (tasks) => tasks.filter((task) => task.done === null).sort((a, b) => (a.due ?? Infinity) - (b.due ?? Infinity) || a.id - b.id);

const GROUPS = [["C’est l’heure", (task, now) => task.due !== null && task.due <= now], ["Aujourd’hui", (task, now) => task.due !== null && dayOf(task.due) === dayOf(now)], ["Demain", (task, now) => task.due !== null && dayOf(task.due) === dayOf(now) + 1], ["Plus tard", (task) => task.due !== null], ["Sans heure", () => true]];

function composer({ state, memory, act, refresh }) {
  const draft = (memory.draft ??= empty());
  const now = () => memory.now ?? state.now;
  const understand = () => {
    clearTimeout(memory.reading);
    memory.reading = setTimeout(async () => {
      const { sentence } = draft;
      const understood = await act("understand", { sentence });
      if (understood && draft.sentence === sentence) { follow(draft, understood); refresh(); }
    }, 120);
  };
  return h("form", {
    class: "composer", onsubmit: async (event) => {
      event.preventDefault();
      if (memory.sending) return;
      memory.sending = true;
      clearTimeout(memory.reading);
      // The answer to the last letters may not be here yet.
      if (!draft.touched) { const understood = await act("understand", { sentence: draft.sentence }); if (understood) follow(draft, understood); }
      const task = await act("remember", { sentence: draft.sentence, due: due(draft), repeat: draft.repeat }, (message) => { draft.problem = message; });
      memory.sending = false;
      if (task) { memory.draft = empty(); memory.task = task.id; document.getElementById("sentence")?.focus(); }
      refresh();
    },
  },
  h("label", { for: "sentence" }, "Qu’est-ce que je dois retenir ?"),
  h("input", { id: "sentence", type: "text", autocomplete: "off", maxlength: 200, placeholder: "appeler l’école demain à 14h", value: draft.sentence, oninput: (event) => { draft.sentence = event.target.value; draft.problem = ""; understand(); } }),
  clock({ draft, now, refresh }),
  h("div", { class: "send" }, h("p", { class: draft.problem ? "problem" : "muted", role: "status" }, promise(draft, now())), h("button", { class: "primary", type: "submit" }, "Retiens-le")));
}

function oneTask(task, { state: { now }, memory, act, choose }) {
  const open = memory.task === task.id;
  const kind = look(task, now);
  const change = (what, more) => async () => { choose(null); await act("change", { id: task.id, what, ...more }); };
  const forget = async () => { if (await ask({ title: "Oublier cette tâche ?", text: `« ${task.text} » sortira de ma tête pour de bon`, yes: "Oublier" })) await change("forget")(); };
  const tomorrow = (dayOf(now) + 1) * 1440 + 540 - now;
  return h("li", { key: task.id, class: `task ${kind}${open ? " open" : ""}` },
    h("button", { class: "row", "aria-expanded": open ? "true" : "false", onclick: () => choose(open ? null : task.id) }, h("span", { class: "cell", "aria-hidden": "true" }), h("span", { class: "grow" }, task.text), task.due !== null && h("span", { class: "state" }, near(task.due, now))),
    open && h("div", { class: "more" },
      task.due !== null && h("p", { class: "muted" }, `Rappel ${say(task.due, now)}${task.repeat ? `, ${repeatName(task.repeat).toLowerCase()}` : ""}`),
      h("div", { class: "actions" }, h("button", { class: "primary", onclick: change("done") }, "C’est fait"), h("button", { onclick: change("later", { minutes: 10 }) }, "Dans 10 min"), h("button", { onclick: change("later", { minutes: tomorrow }) }, "Demain à 9 h"), h("button", { class: "bare", onclick: forget }, "Oublier"))));
}

function tasks(context) {
  const { state: { tasks: all, now }, act } = context;
  const left = waiting(all);
  const groups = GROUPS.map(([name, wanted]) => { const mine = left.filter((task) => wanted(task, now)); mine.forEach((task) => left.splice(left.indexOf(task), 1)); return [name, mine]; }).filter(([, mine]) => mine.length);
  const done = all.filter((task) => task.done !== null).sort((a, b) => b.done - a.done).slice(0, 12);
  return [
    composer(context),
    groups.length === 0 && h("p", { class: "empty" }, "Ma tête est vide pour l’instant. Écris une tâche et regarde-la naître"),
    ...groups.map(([name, mine]) => h("section", { key: name, class: "group" }, h("h2", null, name), h("ul", null, mine.map((task) => oneTask(task, context))))),
    done.length > 0 && h("details", { key: "done", class: "done" }, h("summary", null, `Déjà faites, ${done.length}`), h("ul", null, done.map((task) => h("li", { key: task.id, class: "task" }, h("div", { class: "row" }, h("span", { class: "grow" }, task.text), h("button", { class: "bare", onclick: () => act("change", { id: task.id, what: "undo" }) }, "Remettre")))))),
  ];
}

function memories({ state: { health, now } }) {
  return [
    h("p", { class: "lead" }, "Chaque lumière qui flotte ici est un moment que j’ai vécu sur ton PC"),
    h("ol", { class: "diary" }, health.diary.map((line, index) => h("li", { key: `${line.at}-${index}` }, ring(line.better ? "bon" : "danger"), h("div", null, h("p", null, line.text), h("small", null, say(line.at, now)))))),
  ];
}

export function brain(context) {
  const past = context.id === "souvenirs";
  const tab = (path, name, on) => h("a", { href: `#/cerveau${path}`, "aria-current": on ? "page" : null }, name);
  return h("section", { class: "column", key: "brain" },
    h("h1", null, past ? "Mes souvenirs" : "Dans ma tête"),
    h("nav", { class: "tabs", "aria-label": "Cerveau" }, tab("", "Tâches", !past), tab("/souvenirs", "Souvenirs", past)),
    ...(past ? memories(context) : tasks(context)));
}
