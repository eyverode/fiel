import { svgGlass } from './glass.js';
import { play, mute, muted } from './sound.js';
import { NOTES, START, sum, lean, money, evening } from './count.js';

const $ = (s, el = document) => el.querySelector(s), $$ = (s, el = document) => [...el.querySelectorAll(s)];
const calm = matchMedia('(prefers-reduced-motion: reduce)'), dark = matchMedia('(prefers-color-scheme: dark)');
const cur = document.body.dataset.cur, notes = NOTES[cur], fill = (t, ...v) => v.reduce((s, x) => s.replace('$$', x), t);

// ---------- The bar, the menu and clean addresses ----------
$$('.bar > .glass').forEach(g => svgGlass(g, { refract: 14 }));
const go = (route, behavior = calm.matches ? 'auto' : 'smooth') => {
  const to = $(`[data-route="${route}"]`);
  if (!to) return scrollTo({ top: 0, behavior });
  to.tabIndex = -1; to.scrollIntoView({ behavior }); to.focus({ preventScroll: true });
};
for (const a of $$('[data-go]')) a.addEventListener('click', e => {
  if (e.ctrlKey || e.metaKey || e.shiftKey || e.altKey) return;
  e.preventDefault(); play('tap');
  if ($('#menu').matches(':popover-open')) $('#menu').hidePopover();
  if (a.href !== location.href) history.pushState(null, '', a.href);
  go(a.dataset.go);
});
onpopstate = () => go(location.pathname.split('/').pop());
let from = '';
try { from = sessionStorage.fielRoute || ''; sessionStorage.removeItem('fielRoute'); } catch {}
if (from && $(`[data-route="${CSS.escape(from)}"]`)) { history.replaceState(null, '', from); go(from, 'instant'); }

const hush = $$('[data-mute]'), paintHush = () => hush.forEach(b => b.setAttribute('aria-pressed', !muted()));
hush.forEach(b => b.onclick = () => { mute(!muted()); paintHush(); play('note'); }); paintHush();

if (location.hostname === 'eyver.top') fetch('/stars.json').then(r => r.json()).then(({ fiel: n }) => {
  if (n > 0) for (const b of $$('[data-count]')) b.textContent = '★ ' + (n < 1000 ? n : (n / 1000).toFixed(1).replace('.0', '') + 'k');
}).catch(() => {});

// ---------- The drawer ----------
const hero = $('.hero'), say = hero.dataset, word = $('#word'), figure = $('#figure'), sums = $('#sums'), hint = $('#hint'), again = $('#again'), slots = $$('.slot');
let { should, drawer } = structuredClone(START[cur]), shown = null, frame = 0;

function roll(to) { // the figure counts to its new value
  cancelAnimationFrame(frame);
  const a = shown ?? to, start = performance.now(), unit = notes[6]; shown = to;
  if (calm.matches || a === to) { figure.textContent = money(to, cur); return; }
  const step = now => { const k = Math.min(1, (now - start) / 420), v = a + (to - a) * (1 - (1 - k) ** 3); figure.textContent = money(k < 1 ? Math.round(v / unit * 2) * unit / 2 : to, cur); if (k < 1) frame = requestAnimationFrame(step); };
  frame = requestAnimationFrame(step);
}
function weigh(first) {
  const have = sum(notes, drawer), diff = have - should, ok = !diff, was = hero.classList.contains('ok');
  const tilt = lean(diff, should);
  document.documentElement.style.setProperty('--lean', `${Math.max(-17, Math.min(17, tilt * .62)).toFixed(2)}deg`);
  document.documentElement.style.setProperty('--tiny', `${Math.max(-9, Math.min(9, tilt)).toFixed(2)}deg`);
  word.textContent = ok ? say.ok : diff < 0 ? say.short : say.over;
  if (ok) { cancelAnimationFrame(frame); figure.textContent = say.done; shown = 0; } else roll(Math.abs(diff));
  sums.textContent = fill(say.sums, money(should, cur), money(have, cur));
  hint.textContent = ok ? say.hintok : diff < 0 ? say.hintshort : say.hintover;
  again.hidden = !ok;
  slots.forEach((s, i) => {
    const pile = $('.pile', s), n = Math.min(drawer[i], 9);
    while (pile.children.length > n) pile.lastChild.remove();
    while (pile.children.length < n) { const b = document.createElement('i'); b.textContent = pile.dataset.face; b.style.setProperty('--n', pile.children.length); if (!first) b.className = 'drop'; pile.append(b); }
    $('.many', s).textContent = drawer[i] ? '× ' + drawer[i] : ''; $('.less', s).disabled = !drawer[i];
  });
  if (ok && !was) { // green comes out of the dot of the i, and only then
    const d = $('.scale .dot').getBoundingClientRect(), h = hero.getBoundingClientRect();
    hero.style.setProperty('--x', `${d.left + d.width / 2 - h.left}px`); hero.style.setProperty('--y', `${d.top + d.height / 2 - h.top}px`);
    setTimeout(() => { if (hero.classList.contains('ok')) play('bell'); }, calm.matches ? 0 : 380);
  } else if (!first && !ok) setTimeout(play, 90, 'needle');
  hero.classList.toggle('ok', ok); glassTone();
}
slots.forEach((s, i) => {
  $('.more', s).onclick = () => { if (drawer[i] < 99) { drawer[i]++; play('note'); weigh(); } };
  $('.less', s).onclick = () => { if (drawer[i]) { drawer[i]--; play('take'); weigh(); if (!drawer[i]) $('.more', s).focus({ preventScroll: true }); } };
});
again.onclick = () => { ({ should, drawer } = evening(notes)); play('take'); weigh(); $('.more', slots[4]).focus({ preventScroll: true }); };

// ---------- The glass takes the tone of what is under it ----------
function glassTone() {
  const s = $$('.hero, main > section, .last').findLast(n => n.getBoundingClientRect().top < 44);
  $('.bar').classList.toggle('dim', !!s && (s.matches('.ink') || s.matches('.ok') || (dark.matches && !s.matches('.light'))));
}
addEventListener('scroll', glassTone, { passive: true }); dark.addEventListener('change', glassTone);
weigh(true);

// ---------- The day: the expected cash adds up as you read ----------
const rows = $$('.day li'), total = $('#total'); let sofar = -1, running = 0, roll2 = 0;
function read() {
  const line = innerHeight * (innerWidth < 820 ? .72 : .66); let k = -1;
  rows.forEach((r, i) => { const on = r.getBoundingClientRect().top < line; r.classList.toggle('in', on); if (on) k = i; });
  if (k === sofar) return;
  const v = k < 0 ? 0 : +rows[k].dataset.total, a = running, start = performance.now(); sofar = k; running = v;
  cancelAnimationFrame(roll2);
  if (calm.matches || a === v) { total.textContent = money(v, cur); return; }
  const step = now => { const q = Math.min(1, (now - start) / 380); total.textContent = money(q < 1 ? Math.round((a + (v - a) * (1 - (1 - q) ** 3)) / notes[6]) * notes[6] : v, cur); if (q < 1) roll2 = requestAnimationFrame(step); };
  roll2 = requestAnimationFrame(step);
}
addEventListener('scroll', read, { passive: true }); addEventListener('resize', read); read();

// ---------- The dial: a needle from behind the window points at each part ----------
const tabs = $$('.dial button'), shots = $$('.shot img'), says = $$('.says p'), hand = $('.dial .hand'); let part = 0;
function show(i, focus) {
  if (focus) tabs[i].focus({ preventScroll: true });
  if (i === part) return;
  part = i; play('needle'); hand.style.setProperty('--at', tabs[i].style.getPropertyValue('--a'));
  tabs.forEach((t, k) => { t.setAttribute('aria-selected', k === i); t.tabIndex = k === i ? 0 : -1; });
  shots.forEach((s, k) => s.classList.toggle('on', k === i)); says.forEach((s, k) => { s.hidden = k !== i; });
  $('#part').setAttribute('aria-labelledby', tabs[i].id); tabs[i].scrollIntoView({ block: 'nearest', inline: 'center', behavior: calm.matches ? 'auto' : 'smooth' });
}
tabs.forEach((t, i) => { t.onclick = () => show(i); t.onkeydown = e => { const d = { ArrowRight: 1, ArrowDown: 1, ArrowLeft: -1, ArrowUp: -1 }[e.key]; if (d) { e.preventDefault(); show((i + d + tabs.length) % tabs.length, true); } }; });

// ---------- The end: the needle looks for the pointer, and rests on Download ----------
const last = $('.last'), needle = $('.last .needle'), get = $('.last .get');
const point = a => needle.style.setProperty('--p', `${a.toFixed(1)}deg`);
point(-22);
last.onpointermove = e => {
  if (e.pointerType !== 'mouse' || calm.matches || last.classList.contains('even')) return;
  const b = $('.last .base').getBoundingClientRect(), a = Math.atan2(e.clientX - (b.left + b.width / 2), Math.max(80, b.top + b.height / 2 - e.clientY)) * 180 / Math.PI;
  point(Math.max(-52, Math.min(52, Math.abs(a) < 5 ? 5 * Math.sign(a || 1) : a)));
};
const even = on => { last.classList.toggle('even', on); if (on) { point(0); play('needle'); } };
get.onpointerenter = () => even(true); get.onfocus = () => even(true); get.onpointerleave = get.onblur = () => { even(false); point(-22); };
new IntersectionObserver(([e]) => { if (matchMedia('(hover: none)').matches) { last.classList.toggle('even', e.isIntersecting); point(e.isIntersecting ? 0 : -22); } }, { threshold: .7 }).observe(get);
$$('a.get').forEach(a => a.addEventListener('click', () => play('bell')));
