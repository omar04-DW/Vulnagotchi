// How the panda says numbers and times. A moment is a number of minutes since 1970, at the
// hour of this computer: it is read as if there were no time zones.

const DAY = 1440;
const NUMBERS = ["zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix"];
export const count = (value) => NUMBERS[value] ?? value.toLocaleString("fr-FR");
export const upper = (text) => text.charAt(0).toUpperCase() + text.slice(1);

const format = (options) => { const known = new Intl.DateTimeFormat("fr-FR", { timeZone: "UTC", ...options }); return (moment) => known.format(moment * 60_000); };
const [long, short, date] = [format({ weekday: "long", day: "numeric", month: "long" }), format({ weekday: "short", day: "numeric", month: "short" }), format({ day: "numeric", month: "long" })];

export const dayOf = (moment) => Math.floor(moment / DAY);
export const hour = (moment) => { const minute = moment - dayOf(moment) * DAY; return `${Math.floor(minute / 60)} h${minute % 60 ? ` ${String(minute % 60).padStart(2, "0")}` : ""}`; };
export const dayName = (day, today) => (day === today ? "aujourd’hui" : day === today + 1 ? "demain" : day === today - 1 ? "hier" : long(day * DAY));
export const shortDay = (day, today) => (day === today ? "Aujourd’hui" : day === today + 1 ? "Demain" : upper(short(day * DAY)));

/** "demain à 9 h 30" */
export const say = (moment, now) => `${dayName(dayOf(moment), dayOf(now))} à ${hour(moment)}`;

/** "dans 12 min", "à 18 h 47", "demain, 9 h", "4 janvier" */
export function near(moment, now) {
  const left = moment - now;
  if (left === 0) return "maintenant";
  if (left < 0) return left > -60 ? `en retard de ${-left} min` : `prévu ${say(moment, now)}`;
  if (left < 60) return `dans ${left} min`;
  const days = dayOf(moment) - dayOf(now);
  return days === 0 ? `à ${hour(moment)}` : days === 1 ? `demain, ${hour(moment)}` : days < 7 ? `${short(moment)}, ${hour(moment)}` : date(moment);
}

/** "une attaque", "trois attaques" */
export const many = (value, name) => `${value === 1 ? "une" : count(value)} ${name}${value > 1 ? "s" : ""}`;

export const REPEATS = [["", "Une fois"], ["jour", "Chaque jour"], ["travail", "En semaine"], ["semaine", "Chaque semaine"], ["mois", "Chaque mois"]];
export const repeatName = (name) => REPEATS.find(([known]) => known === name)?.[1] ?? "Une fois";
