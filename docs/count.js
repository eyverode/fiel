// The arithmetic of the drawer, the same as the app's: whole numbers, and a needle that never stands straight if something is off.
export const NOTES = { COP: [100000, 50000, 20000, 10000, 5000, 2000, 1000], USD: [10000, 5000, 2000, 1000, 500, 200, 100] };
export const START = { COP: { should: 116000, drawer: [0, 2, 0, 1, 0, 0, 1] }, USD: { should: 11600, drawer: [0, 2, 0, 1, 0, 0, 1] } };
export const sum = (notes, drawer) => notes.reduce((a, v, i) => a + v * drawer[i], 0);
/** Degrees, as in src/aguja.rs: negative if short, positive if over. */
export function lean(diff, should) {
  if (!diff) return 0;
  return Math.sign(diff) * Math.min(58, 6 + Math.sqrt(Math.abs(diff) / Math.max(1, Math.abs(should))) * 80);
}
const group = (n, sep) => String(n).replace(/\B(?=(\d{3})+$)/g, sep);
export function money(v, cur) {
  const a = Math.abs(v), t = cur === 'COP' ? group(a, '.') : `${group(Math.floor(a / 100), ',')}.${String(a % 100).padStart(2, '0')}`;
  return `$\u00a0${t}`;
}
/** Another evening: some notes in the drawer, and one or two too many or too few. */
export function evening(notes, random = Math.random) {
  const right = notes.map((_, i) => i ? Math.floor(random() * 4) : Math.floor(random() * 2)), drawer = [...right];
  if (sum(notes, right) < notes[3]) right[1] = drawer[1] = 1;
  const should = sum(notes, right), k = 2 + Math.floor(random() * 4);
  if (drawer[k] && random() < .5) drawer[k]--; else drawer[k]++;
  if (random() < .4) { const j = drawer.findIndex((n, i) => n && i !== k); if (j >= 0) drawer[j]--; }
  if (sum(notes, drawer) === should) drawer[6]++;
  return { should, drawer };
}
