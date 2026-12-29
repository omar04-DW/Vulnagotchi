// The same reading of a sentence as src/brain.rs, for the demonstration in a browser.
// tests/demo.py compares the two, sentence by sentence.

const DAY = 1440;
const WEEK = ["lundi", "mardi", "mercredi", "jeudi", "vendredi", "samedi", "dimanche"];
const MONTHS = ["janvier", "fevrier", "mars", "avril", "mai", "juin", "juillet", "aout", "septembre", "octobre", "novembre", "decembre"];
const NUMBERS = { un: 1, une: 1, deux: 2, trois: 3, quatre: 4, cinq: 5, dix: 10, quinze: 15, vingt: 20, trente: 30 };

const days = (year, month, day) => Date.UTC(year, month - 1, day) / 86_400_000;
const date = (day) => { const at = new Date(day * 86_400_000); return [at.getUTCFullYear(), at.getUTCMonth() + 1, at.getUTCDate()]; };
const length = (year, month) => days(year, month + 1, 1) - days(year, month, 1);
const weekday = (day) => (((day + 3) % 7) + 7) % 7;
const dayOf = (moment) => Math.floor(moment / DAY);

/** The first time after `now` that keeps the same hour. */
export function after(repeat, due, now) {
  if (!repeat) return null;
  const [day, minute] = [dayOf(due), due - dayOf(due) * DAY];
  const [year, month, wanted] = date(day);
  for (let step = 1; ; step++) {
    let next = day + step;
    if (repeat === "semaine") next = day + 7 * step;
    if (repeat === "mois") { const at = month - 1 + step; next = days(year, at + 1, Math.min(wanted, length(year, at + 1))); }
    if (repeat === "travail" && weekday(next) >= 5) continue;
    if (next * DAY + minute > now) return next * DAY + minute;
  }
}

class Reader {
  constructor(sentence) {
    this.words = [...sentence.matchAll(/[0-9]+|\p{L}+|\S/gu)].map((found) => ({ text: found[0].toLowerCase().normalize("NFD").replace(/\p{M}/gu, ""), from: found.index, to: found.index + found[0].length, used: false }));
  }
  word(at) { const word = this.words[at]; return word && !word.used ? word.text : ""; }
  whole(at, low, high) { const text = this.word(at); return /^[0-9]+$/.test(text) && Number(text) >= low && Number(text) <= high ? Number(text) : null; }
  number(at) { return NUMBERS[this.word(at)] ?? this.whole(at, 0, 9999); }
  is(at, pattern) {
    for (const wanted of pattern.split(" ")) if (!wanted.split("|").includes(this.word(at++)) ) return null;
    return at;
  }
  take(from, to) { for (const word of this.words.slice(from, to)) word.used = true; }
  /** The first place where `read` understands something: [what, where it ends]. */
  find(read) {
    for (let at = 0; at < this.words.length; at++) {
      const found = read(at);
      if (found) { this.take(at, found[1]); return found[0]; }
    }
    return null;
  }
}

function hour(reader, at) {
  const start = reader.is(at, "a|vers|pour") ?? at;
  const noon = reader.is(start, "midi");
  if (noon !== null) return [720, noon];
  const night = start > at ? reader.is(start, "minuit") : null;
  if (night !== null) return [DAY, night];
  const value = reader.whole(start, 0, 23);
  const sign = value === null ? null : reader.is(start + 1, "h|heure|heures|:");
  if (sign === null) return null;
  const minutes = reader.whole(sign, 0, 59);
  if (reader.word(start + 1) === ":" && minutes === null) return null;
  return [value * 60 + (minutes ?? 0), sign + (minutes === null ? 0 : 1)];
}

function calendar(reader, at, today) {
  let start = reader.is(at, "le|au") ?? at;
  if (start > at && WEEK.includes(reader.word(start))) start++;
  const first = reader.is(start, "1 er");
  const day = first === null ? reader.whole(start, 1, 31) : 1;
  if (day === null) return null;
  const end = first ?? start + 1;
  const [year, month] = date(today);
  const valid = (year, month) => (day <= length(year, month) ? days(year, month, day) : null);
  const coming = (month) => { for (let next = year; next < year + 9; next++) { const found = valid(next, month); if (found !== null && found >= today) return found; } return null; };
  const named = MONTHS.indexOf(reader.word(end));
  if (named >= 0) {
    const written = reader.whole(end + 1, 2000, 2199);
    const found = written === null ? coming(named + 1) : valid(written, named + 1);
    return found === null ? null : [found, end + (written === null ? 1 : 2)];
  }
  if (reader.word(end) === "/") {
    const other = reader.whole(end + 1, 1, 12);
    if (other === null) return null;
    if (reader.word(end + 2) === "/") {
      const written = reader.whole(end + 3, 0, 9999);
      const found = written === null ? null : valid(written < 100 ? 2000 + written : written, other);
      return found === null ? null : [found, end + 4];
    }
    const found = coming(other);
    return found === null ? null : [found, end + 2];
  }
  if (start === at || !["", ",", ".", "a", "vers", "pour", "au"].includes(reader.word(end))) return null;
  for (let step = 0; step < 12; step++) {
    const found = valid(year + Math.floor((month - 1 + step) / 12), (month - 1 + step) % 12 + 1);
    if (found !== null && found >= today) return [found, end];
  }
  return null;
}

const pick = (list, read) => { for (const one of list) { const found = read(one); if (found) return found; } return null; };

/** { text, due, repeat } */
export function understand(sentence, now) {
  const reader = new Reader(sentence);
  const [today, minute] = [dayOf(now), now - dayOf(now) * DAY];
  const next = (wanted) => today + ((wanted - weekday(today) - 1 + 7) % 7) + 1;
  const named = (word) => WEEK.indexOf(word.replace(/s$/, ""));
  let [day, time, exact] = [null, null, null];

  let repeat = reader.find((at) => {
    const each = reader.is(at, "chaque") ?? reader.is(at, "tous|toutes les");
    return each === null ? null : pick([["jour", "jour|jours"], ["semaine", "semaine|semaines"], ["mois", "mois"]], ([name, words]) => { const end = reader.is(each, words); return end === null ? null : [name, end]; });
  }) ?? "";
  if (reader.find((at) => { const end = reader.is(at, "en semaine"); return end === null ? null : [true, end]; })) repeat = "travail";
  const turn = reader.find((at) => {
    const each = reader.is(at, "chaque") ?? reader.is(at, "tous les");
    const found = each === null ? -1 : named(reader.word(each));
    return found < 0 ? null : [found, each + 1];
  });
  if (turn !== null) [repeat, day] = ["semaine", turn === weekday(today) ? today : next(turn)];

  const found = reader.find((at) => {
    const start = reader.is(at, "dans|d'ici");
    if (start === null) return null;
    const half = reader.is(start, "une demi - heure") ?? reader.is(start, "une demi heure");
    if (half !== null) return [{ minutes: 30 }, half];
    const count = reader.number(start);
    if (count === null) return null;
    return pick([["minute|minutes|min|mn", 1, "minutes"], ["heure|heures|h", 60, "minutes"], ["jour|jours", 1, "days"], ["semaine|semaines", 7, "days"], ["mois", 0, "days"]], ([words, size, kind]) => {
      const end = reader.is(start + 1, words);
      if (end === null) return null;
      const more = size === 60 ? reader.whole(end, 0, Infinity) : null;
      if (more !== null) return [{ minutes: count * 60 + more }, end + 1];
      if (size) return [{ [kind]: count * size }, end];
      const [year, month, number] = date(today);
      return [{ days: days(year, month + count, Math.min(number, length(year, month + count))) - today }, end];
    });
  });
  if (found) { if (found.minutes === undefined) day = today + found.days; else exact = now + found.minutes; }

  if (day === null && exact === null) day = reader.find((at) => pick([["apres - demain", 2], ["apres demain", 2], ["demain", 1], ["aujourd ' hui", 0], ["aujourd ’ hui", 0]], ([words, more]) => { const end = reader.is(at, words); return end === null ? null : [today + more, end]; }));
  if (day === null && exact === null) day = reader.find((at) => calendar(reader, at, today));
  if (day === null && exact === null) {
    day = reader.find((at) => {
      const start = reader.is(at, "ce") ?? at;
      const found = reader.word(start).endsWith("dis") ? -1 : named(reader.word(start));
      return found < 0 ? null : [next(found), reader.is(start + 1, "prochain") ?? start + 1];
    });
  }
  if (exact === null) {
    time = reader.find((at) => hour(reader, at));
    const part = reader.find((at) => pick([["ce soir", 19, true], ["ce matin", 9, true], ["cet apres - midi", 14, true], ["cet apres midi", 14, true], ["ce midi", 12, true], ["matin", 9, false], ["soir", 19, false], ["apres - midi", 14, false]], ([words, hour, now]) => { const end = reader.is(at, words); return end === null ? null : [{ hour, now }, end]; }));
    if (part) {
      time = time === null ? part.hour * 60 : part.hour >= 14 && time < 720 ? time + 720 : time;
      if (part.now && day === null) day = today;
    }
  }

  let due = exact;
  if (due === null && day !== null) due = day * DAY + (time ?? 540);
  else if (due === null && time !== null) due = (today + (time <= minute ? 1 : 0)) * DAY + time;
  else if (due === null && repeat) due = (today + (minute >= 540 ? 1 : 0)) * DAY + 540;
  if (due !== null && due <= now) due = repeat ? after(repeat, due, now) : time === null && dayOf(due) === today ? now + 60 : due;
  if (due !== null && repeat === "travail" && weekday(dayOf(due)) >= 5) due = after(repeat, due, now);

  // What is left is the task.
  const first = Math.max(0, reader.words.findIndex((word) => !word.used));
  for (const pattern of ["rappelle|rappel - moi de|d", "rappelle moi de|d", "rappelle - moi", "rappelle moi", "pense a", "il faut", "n ' oublie pas de|d", "n ’ oublie pas de|d"]) {
    const end = reader.is(first, pattern);
    if (end === null) continue;
    reader.take(first, ["'", "’"].includes(reader.word(end)) ? end + 1 : end);
    break;
  }
  const kept = [];
  for (const word of reader.words.filter((word) => !word.used)) {
    const last = kept.at(-1);
    if (last && !sentence.slice(last[1], word.from).trim()) last[1] = word.to; else kept.push([word.from, word.to]);
  }
  let text = kept.map(([from, to]) => sentence.slice(from, to).trim()).join(" ").replace(/^[\s,;:\-.]+|[\s,;:\-.]+$/g, "");
  if (due !== null) for (const lonely of [" le", " à", " a", " pour", " vers", " avant", " au"]) if (text.endsWith(lonely)) text = text.slice(0, -lonely.length).trimEnd();
  return { text: text.charAt(0).toUpperCase() + text.slice(1), due, repeat };
}
