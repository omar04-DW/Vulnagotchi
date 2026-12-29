// The task that is being written, and the clock that chooses its exact time. The clock follows
// the sentence until the person touches it.

import { h, icon } from "../dom.js";
import { REPEATS, dayOf, repeatName, say, shortDay } from "../words.js";

const DAY = 1440;

export const empty = () => ({ sentence: "", when: null, repeat: "", touched: false, anyDay: false, digits: 0, problem: "" });
export const due = ({ when }) => (when ? when[0] * DAY + when[1] * 60 + when[2] : null);

/** Takes what the program understood of the sentence. */
export function follow(draft, understood) {
  if (draft.touched) return;
  const moment = understood.due;
  draft.when = moment === null ? null : [dayOf(moment), Math.floor((moment - dayOf(moment) * DAY) / 60), moment % 60];
  draft.repeat = understood.repeat;
}

/** Nobody chose the day: it is the next time the clock shows this hour. */
function nextTime(draft, now) {
  if (draft.anyDay) draft.when[0] = dayOf(now) + (draft.when[1] * 60 + draft.when[2] <= now - dayOf(now) * DAY ? 1 : 0);
}

/** @param part 0 the day, 1 the hour, 2 the minutes */
export function turn(draft, part, by, now) {
  draft.problem = "";
  draft.touched = true;
  const fresh = !draft.when;
  if (fresh) {
    // The first touch lights the clock, a few minutes from now, on a round number.
    const soon = Math.floor((now + 6) / 5) * 5;
    draft.when = [dayOf(soon), Math.floor((soon - dayOf(soon) * DAY) / 60), soon % 60];
    draft.anyDay = true;
  }
  if (part === 0) { draft.anyDay = false; draft.when[0] = Math.max(dayOf(now), draft.when[0] + by); }
  else if (!fresh) { const limit = part === 1 ? 24 : 60; draft.when[part] = (draft.when[part] + by + limit) % limit; }
  nextTime(draft, now);
}

/** A digit typed on the hour or on the minutes. True when it is time to go to the next one. */
export function type(draft, part, digit, now) {
  if (!draft.when) turn(draft, part, 0, now);
  draft.touched = true;
  draft.problem = "";
  const limit = part === 1 ? 24 : 60;
  const joined = draft.when[part] * 10 + digit;
  draft.when[part] = draft.digits && joined < limit ? joined : digit;
  draft.digits += 1;
  nextTime(draft, now);
  const full = draft.digits === 2 || (part === 1 && digit > 2);
  if (full) draft.digits = 0;
  return full;
}

let holding = 0;
const release = () => { clearTimeout(holding); holding = 0; };
addEventListener("pointerup", release);
addEventListener("blur", release);

/** An arrow. Held down, it turns faster and faster. */
const arrow = (name, label, move) => h("button", { type: "button", class: "arrow", "aria-label": label, tabindex: -1, onpointerdown: (event) => {
  if (event.button) return;
  event.preventDefault();
  release();
  move();
  let wait = 380;
  const again = () => { move(); wait = wait > 200 ? 110 : Math.max(35, wait * 0.93); holding = setTimeout(again, wait); };
  holding = setTimeout(again, wait);
}, onclick: (event) => { if (event.detail === 0) move(); } }, icon(name));

const two = (value) => String(value).padStart(2, "0");

export function clock({ draft, now, refresh }) {
  const change = (part, by) => () => { turn(draft, part, by, now()); refresh(); };
  const wheel = (part) => (event) => { event.preventDefault(); change(part, event.deltaY < 0 ? 1 : -1)(); };
  const digits = (part, name, limit) => {
    const value = draft.when?.[part];
    return h("div", { class: "digits", onwheel: wheel(part) },
      arrow("up", `${name} suivante`, change(part, 1)),
      h("div", {
        class: "digit", role: "spinbutton", tabindex: 0, "data-part": part, "aria-label": name, "aria-valuemin": 0, "aria-valuemax": limit - 1, "aria-valuenow": value ?? null, "aria-valuetext": value === undefined ? "Pas encore choisie" : two(value),
        onfocus: () => { draft.digits = 0; },
        onkeydown: (event) => {
          if (event.key === "ArrowUp" || event.key === "ArrowDown") { event.preventDefault(); change(part, event.key === "ArrowUp" ? 1 : -1)(); }
          else if (/^\d$/.test(event.key)) { event.preventDefault(); const full = type(draft, part, Number(event.key), now()); refresh(); if (full && part === 1) document.querySelector("[data-part='2']").focus(); }
          else if (part === 1 && /^[h:]$/i.test(event.key)) { event.preventDefault(); document.querySelector("[data-part='2']").focus(); }
          else if (event.key === "Enter") event.target.closest("form").requestSubmit();
        },
      }, value === undefined ? "--" : two(value)),
      arrow("down", `${name} précédente`, change(part, -1)));
  };
  const place = REPEATS.findIndex(([name]) => name === draft.repeat);
  return h("div", { class: "clock", role: "group", "aria-label": "Heure du rappel" },
    h("div", { class: "when" },
      h("div", { class: "day", onwheel: wheel(0) }, arrow("left", "Jour précédent", change(0, -1)), h("span", { class: draft.when ? null : "muted" }, draft.when ? shortDay(draft.when[0], dayOf(now())) : "Quel jour ?"), arrow("right", "Jour suivant", change(0, 1))),
      h("button", { type: "button", class: "often", onclick: () => { if (!draft.when) turn(draft, 1, 0, now()); draft.touched = true; draft.repeat = REPEATS[(place + 1) % REPEATS.length][0]; refresh(); } }, icon("repeat"), repeatName(draft.repeat))),
    h("div", { class: "time" }, digits(1, "Heure", 24), h("span", { class: "colon", "aria-hidden": "true" }, ":"), digits(2, "Minute", 60)));
}

/** One sentence under the clock. */
export function promise(draft, now) {
  const moment = due(draft);
  if (draft.problem) return draft.problem;
  if (moment === null) return "Sans heure, je le garde en tête sans te déranger";
  return moment <= now ? "Cette heure est déjà passée" : `Je te le rappelle ${say(moment, now)}`;
}
