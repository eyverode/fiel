// Writes docs/ (English, and Spanish in es/) from the texts below: node site/build.mjs
import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { NOTES, START, money } from './count.js';
const root = new URL('..', import.meta.url), at = p => new URL(p, root);
const REPO = 'https://github.com/eyverode/fiel', SITE = 'https://eyver.top/fiel/', GET = REPO + '/releases/latest';
const ASK = 'https://community.squareup.com/ideas/redesign-the-end-of-day-cash-closing-flow-denomination-counting-blind-counts-and-clearer-variance-136601';
const SQUARE = 'https://squareup.com/help/us/en/article/8344-start-and-end-a-cash-drawer-session', ALEGRA = 'https://blog.alegra.com/mexico/sistema-pos-mexico/';

const T = {
  en: {
    cur: 'USD', desc: 'A free Windows app for the cash register, the stock and the invoices of a small shop. Works offline, with no account.',
    skip: 'Skip to content', menu: 'Menu', close: 'Close', nav: { day: 'The day', parts: 'The app', free: 'Price', limits: 'Limits' }, code: 'Code', other: 'Español', get: 'Download', sound: 'Sound', dl: 'Download for Windows',
    h1: 'When it adds up, it shows.', lead: 'A free Windows app that keeps the cash register, the stock and the invoices of a small shop. It works without internet.',
    short: 'Short by', over: 'Over by', ok: 'No difference', done: 'It adds up.', sums: 'There should be $$. You counted $$.', hintshort: 'Put what’s missing in the drawer.', hintover: 'Take out what’s left over.', hintok: 'Green only appears when it adds up.', again: 'Count another day', add: 'Add a $$ note', less: 'Take out a $$ note', drawer: 'Cash drawer',
    dH: 'What should be in the drawer.', dP: 'Fiel works it out from what you write down during the day. Cash counts. Cards and transfers are recorded, but they never went into the drawer.', dL: 'There should be',
    rows: [['08:00', 'Opening float', 20000, 1], ['08:40', 'Sales in cash', 18500, 1], ['09:30', 'Sales by card', 34200, 0], ['11:05', 'Transfer from a customer', 12000, 0], ['11:30', 'Electricity bill', -9500, 1], ['12:20', 'Sales in cash', 7600, 1], ['13:45', 'Stock purchase', -25000, 1]], no: 'recorded, not in the drawer',
    mH: 'One evening, one drawer.', mA: 'Film: a drawer that is five thousand short is counted again until it adds up',
    pH: 'Write a sale down once.', pP: 'Take a product out of stock, tick a box, and the sale is in the register too. The same goes for a purchase, or for an invoice a customer pays.',
    parts: [['Register', 'Money in and out by cash, card, transfer or other, each with its category.'], ['Stock', 'Units, cost, price, and a warning when something runs low. It reads barcodes with a USB scanner.'], ['Count', 'Note by note and coin by coin. The needle leans with the difference, and the day closes with it written down.'], ['Invoices', 'Who owes you, how much, and since when. With partial payments, and the photo or PDF attached.'], ['Analysis', 'Each category against its monthly budget, and the cash of the next seven days.']], shot: 'Fiel window: ',
    fH: 'This month, and all the others.', fP: 'There’s no paid plan, no trial that ends, no card to enter and no account to open. The license is MIT: the version you download today stays yours, whatever happens later.', fN: 'Your records stay in a file on your computer. Fiel never connects to the internet, so a day without signal is a normal day.',
    q: '“Right now these steps live in our heads or on paper.”', qBy: `AdryanB3, asking Square for a <a href="${ASK}">better way to close the drawer</a>, September 2026.`, qA: 'In Fiel you count by notes and coins, see the difference, and close. The day is then locked in the history. If you got something wrong, you can reopen it.',
    lH: 'What it doesn’t do.', limits: ['It isn’t a point of sale and it doesn’t issue invoices. It keeps track of the ones you already have.', 'It doesn’t print the closing.', 'There’s no blind count: whoever counts can see how much there should be.', 'It doesn’t separate shifts or people.', 'There’s no phone version. To move to another computer, you copy a backup file.', 'It isn’t accounting software.', 'Changing the currency changes how amounts are written. It doesn’t convert them.', 'Windows may warn that the publisher is unknown, because the program isn’t signed. The code is public, and you can build it yourself.'],
    tH: 'Next to a point of sale', table: [['', 'Fiel', 'Square', 'Alegra POS'], ['Counting the drawer', 'Included', `<a href="${SQUARE}">With the Cash Management add-on</a>`, 'Shift closing, turned on in settings'], ['Price', 'Free', 'The add-on is paid separately', `<a href="${ALEGRA}">From MXN 199 a month in Mexico</a>`], ['Your records', 'On your computer', 'In their cloud', 'In their cloud']],
    eH: 'Count tonight.', eP: 'Unzip it, open <b>fiel.exe</b> and write down what’s in the drawer. There’s nothing to install.', eN: 'Windows 10 and 11, 64-bit. Version VERSION, SIZE. Dollars, euros, Colombian pesos or Mexican pesos.',
    story: 'In Spanish, the fiel is the needle of a balance. It’s also the word for faithful: the one that doesn’t lie about the weight.', by: 'Made by', src: 'Source code', credits: 'Font: Wix Madefor, OFL. Glass: liquid-glass.js, MIT. The names and amounts on this page are examples.', lost: 'This page is short.', back: 'Back to Fiel',
  },
  es: {
    cur: 'COP', desc: 'Una app gratis para Windows que lleva la caja, el inventario y las facturas de un negocio pequeño. Sin internet y sin cuenta.',
    skip: 'Ir al contenido', menu: 'Menú', close: 'Cerrar', nav: { day: 'El día', parts: 'La app', free: 'Precio', limits: 'Límites' }, code: 'Código', other: 'English', get: 'Descargar', sound: 'Sonido', dl: 'Descargar para Windows',
    h1: 'Cuando cuadra, se nota.', lead: 'Una app gratis para Windows que lleva la caja, el inventario y las facturas de un negocio pequeño. Funciona sin internet.',
    short: 'Faltan', over: 'Sobran', ok: 'Sin diferencia', done: 'Cuadró.', sums: 'Debería haber $$. Has contado $$.', hintshort: 'Pon en el cajón lo que falta.', hintover: 'Saca del cajón lo que sobra.', hintok: 'El verde solo sale cuando cuadra.', again: 'Contar otro día', add: 'Poner un billete de $$', less: 'Sacar un billete de $$', drawer: 'Cajón de la caja',
    dH: 'Cuánto debería haber.', dP: 'Fiel lo calcula con lo que anotas durante el día. El efectivo cuenta. Las tarjetas y las transferencias se anotan, pero nunca entraron al cajón.', dL: 'Debería haber',
    rows: [['08:00', 'Base del día', 200000, 1], ['08:40', 'Ventas en efectivo', 185000, 1], ['09:30', 'Ventas con tarjeta', 342000, 0], ['11:05', 'Transferencia de un cliente', 120000, 0], ['11:30', 'Recibo de la luz', -95000, 1], ['12:20', 'Ventas en efectivo', 76000, 1], ['13:45', 'Compra de mercancía', -250000, 1]], no: 'se anota, no está en el cajón',
    mH: 'Una noche, una caja.', mA: 'Video en inglés con subtítulos: una caja a la que le faltan cinco mil se vuelve a contar hasta que cuadra',
    pH: 'Una venta se anota una vez.', pP: 'Sacas un producto del inventario, marcas una casilla y la venta queda también en la caja. Lo mismo con una compra o con una factura que te pagan.',
    parts: [['Caja', 'Lo que entra y sale en efectivo, tarjeta, transferencia u otro medio, cada cosa con su categoría.'], ['Inventario', 'Existencias, costo, precio y un aviso cuando queda poco. Lee códigos de barras con un lector USB.'], ['Conteo', 'Billete por billete y moneda por moneda. La aguja se ladea con la diferencia y el día se cierra con ella anotada.'], ['Facturas', 'Quién te debe, cuánto y desde cuándo. Con abonos, y la foto o el PDF adjuntos.'], ['Análisis', 'Cada categoría frente a su presupuesto del mes y la caja de los próximos siete días.']], shot: 'Ventana de Fiel: ',
    fH: 'Este mes y todos los demás.', fP: 'No hay plan de pago, ni prueba que se acabe, ni tarjeta que poner, ni cuenta que abrir. La licencia es MIT: la versión que descargas hoy sigue siendo tuya, pase lo que pase después.', fN: 'Tus registros se quedan en un archivo de tu equipo. Fiel no se conecta a internet, así que un día sin señal es un día normal.',
    q: '«Ahora mismo estos pasos viven en nuestra cabeza o en un papel».', qBy: `AdryanB3, pidiendo a Square <a href="${ASK}">una forma mejor de cerrar la caja</a> (en inglés), septiembre de 2026.`, qA: 'En Fiel cuentas por billetes y monedas, ves la diferencia y cierras. El día queda bloqueado en el historial. Si te equivocaste, lo puedes reabrir.',
    lH: 'Lo que no hace.', limits: ['No es un punto de venta ni emite facturas. Lleva la cuenta de las que ya tienes.', 'No imprime el cierre.', 'No tiene conteo a ciegas: quien cuenta ve cuánto debería haber.', 'No separa turnos ni personas.', 'No hay versión para el celular. Para pasar a otro equipo se copia un archivo de respaldo.', 'No es un programa de contabilidad.', 'Cambiar la moneda cambia cómo se escriben los valores. No los convierte.', 'Windows puede avisar de que el editor es desconocido, porque el programa no está firmado. El código es público y puedes compilarlo tú.'],
    tH: 'Al lado de un punto de venta', table: [['', 'Fiel', 'Square', 'Alegra POS'], ['Contar el cajón', 'Incluido', `<a href="${SQUARE}">Con el complemento Cash Management</a>`, 'Cierre de turno, se activa en los ajustes'], ['Precio', 'Gratis', 'El complemento se paga aparte', `<a href="${ALEGRA}">Desde 199 MXN al mes en México</a>`], ['Tus registros', 'En tu equipo', 'En su nube', 'En su nube']],
    eH: 'Cuenta esta noche.', eP: 'Descomprime, abre <b>fiel.exe</b> y anota lo que hay en el cajón. No hay nada que instalar.', eN: 'Windows 10 y 11, 64 bits. Versión VERSION, SIZE. Pesos colombianos, pesos mexicanos, dólares o euros.',
    story: 'El fiel es la aguja de la balanza. Cuando los dos lados pesan lo mismo, se queda derecho.', by: 'Hecho por', src: 'Código fuente', credits: 'Letra: Wix Madefor, OFL. Vidrio: liquid-glass.js, MIT. Los nombres y valores de esta página son de ejemplo.', lost: 'A esta página le falta algo.', back: 'Volver a Fiel',
  },
};
const TRACKS = { en: 'English', zh: '简体中文', de: 'Deutsch', es: 'Español', fr: 'Français', ja: '日本語', ko: '한국어', pt: 'Português', ru: 'Русский' };
const FACTS = JSON.parse(readFileSync(at('site/facts.json'), 'utf8')), ROUTES = ['film', 'day', 'parts', 'free', 'limits', 'download'], SHOTS = ['register', 'stock', 'count', 'invoices', 'analysis'], ANGLES = [-36, -18, 0, 18, 36];
// The letters of the name; in the big one the i has room to lean
const F = 'M28.5 100H11.6V43.5Q11.6 28 27.1 28H39.8V40.9H33.5Q30.7 40.9 29.6 42.05Q28.5 43.2 28.5 46.09ZM39.8 62.4H3.7V49H39.8Z', EL = 'M122.7 83.2 130.9 93.3Q127.1 97.2 120.85 99.4Q114.6 101.6 107.4 101.6Q98.1 101.6 91.2 98.2Q84.3 94.8 80.45 88.7Q76.6 82.6 76.6 74.6Q76.6 66.5 80.3 60.35Q84 54.2 90.35 50.8Q96.7 47.4 104.5 47.4Q112.2 47.4 118.2 50.75Q124.2 54.1 127.6 60.05Q131 66 131 73.9V74.5H114.6V72.7Q114.6 68.8 113.4 66Q112.2 63.2 109.95 61.65Q107.7 60.1 104.4 60.1Q101.2 60.1 98.75 61.75Q96.3 63.4 94.9 66.5Q93.5 69.6 93.5 74.2Q93.5 79.1 95.4 82.35Q97.3 85.6 100.7 87.2Q104.1 88.8 108.5 88.8Q116.6 88.8 122.7 83.2ZM131 79.4H86.7V69.6H129.3L131 74ZM158.2 100H141.3V28H158.2Z';
const I = 'M53.55 47L62.55 47L65.45 100L50.65 100Z';
const NAME = `<svg viewBox="0 24 163.3 78" role="img" aria-label="Fiel" fill="currentColor"><path d="${F}"/><path d="${EL}"/><rect x="53.55" y="27" width="9" height="13" opacity=".45"/><path class="tiny" d="${I}"/></svg>`;
const SCALE = `<svg class="scale" viewBox="3.7 26 180 76" preserveAspectRatio="xMinYMax meet" aria-hidden="true"><path d="${F}"/><path transform="translate(24)" d="${EL}"/><rect class="dot" x="65.55" y="27" width="9" height="13"/><path class="hand" d="M65.55 47L74.55 47L77.45 100L62.65 100Z"/></svg>`;
const ticks = Array.from({ length: 25 }, (_, i) => i - 12).filter(Boolean).map(i => { const a = i * 5.2 * Math.PI / 180, p = r => `${(200 + r * Math.sin(a)).toFixed(1)} ${(300 - r * Math.cos(a)).toFixed(1)}`; return `M${p(272)}L${p(i % 4 ? 258 : 246)}`; }).join('');
const GAUGE = `<svg class="gauge" viewBox="-44 16 488 290" aria-hidden="true"><path class="ticks" d="${ticks}"/><rect class="spot" x="194" y="20" width="12" height="34"/><path class="needle" d="M195.5 62L204.5 62L211 300L189 300Z"/><circle class="base" cx="200" cy="300" r="1" opacity="0"/></svg>`;
const esc = s => s.replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');

function page(lang) {
  const t = T[lang], es = lang === 'es', up = es ? '../' : '', url = SITE + (es ? 'es/' : ''), cur = t.cur, f = s => s.replace('VERSION', FACTS.version).replace('SIZE', FACTS.size[lang]), m = v => money(v, cur);
  const other = `<a href="${es ? '../' : 'es/'}" lang="${es ? 'en' : 'es'}">${t.other}</a>`;
  const ear = `<button type="button" class="ear" data-mute aria-label="${t.sound}"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="square" aria-hidden="true"><path fill="currentColor" stroke="none" d="M4 9h4l5-4v14l-5-4H4z"/><path class="wave" d="M16.5 9v6M20 6.5v11"/><path class="cut" d="m16.5 9.5 5 5m0-5-5 5"/></svg></button>`;
  let sum = 0;
  const rows = t.rows.map(([h, n, v, cash]) => { if (cash) sum += v; return `<li data-total="${sum}"${cash ? '' : ' class="no"'}><b>${n}</b><b class="v">${v < 0 ? '−' : '+'}${m(v)}</b><small>${h}${cash ? '' : ', ' + t.no}</small></li>`; }).join('');
  if (sum !== START[cur].should) throw new Error('the day and the drawer do not match: ' + sum);
  return `<!doctype html>
<html lang="${lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; font-src 'self'; media-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'">
<title>Fiel</title>
<meta name="description" content="${esc(t.desc)}">
<meta name="theme-color" content="#f4f5f7" media="(prefers-color-scheme: light)"><meta name="theme-color" content="#0d1117" media="(prefers-color-scheme: dark)">
<meta property="og:type" content="website"><meta property="og:title" content="Fiel"><meta property="og:description" content="${esc(t.desc)}"><meta property="og:image" content="${SITE}img/og.jpg"><meta property="og:image:width" content="1200"><meta property="og:image:height" content="630"><meta property="og:url" content="${url}"><meta name="twitter:card" content="summary_large_image">
<link rel="canonical" href="${url}"><link rel="alternate" hreflang="en" href="${SITE}"><link rel="alternate" hreflang="es" href="${SITE}es/"><link rel="alternate" hreflang="x-default" href="${SITE}">
<link rel="icon" href="${up}img/icon-64.png"><link rel="apple-touch-icon" href="${up}img/apple-touch-icon.png"><link rel="preload" href="${up}fonts/WixMadeforDisplay.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="${up}style.css"><script type="module" src="${up}page.js"></script><script src="${up}autoplay.js" data-acento="#35c97f" data-icono="#ffffff" data-fondo="#0d1117" defer></script>
</head>
<body data-cur="${cur}">
<a class="skip" href="#content">${t.skip}</a>
<header class="bar"><a class="glass name" href="./">${NAME}</a>
<nav class="glass">${Object.entries(t.nav).map(([r, n]) => `<a href="${r}" data-go="${r}">${n}</a>`).join('')}<a href="${REPO}">${t.code} <b data-count></b></a>${other}${ear}</nav>
<button type="button" class="glass open" popovertarget="menu">${t.menu}</button><a class="get" href="${GET}">${t.get}</a></header>
<div id="menu" popover aria-label="${t.menu}"><button type="button" class="close" popovertarget="menu" popovertargetaction="hide">${t.close}</button><ul>${Object.entries(t.nav).map(([r, n]) => `<li><a href="${r}" data-go="${r}">${n}</a></li>`).join('')}<li><a href="${REPO}">${t.code}</a></li></ul><div class="foot">${other}${ear}</div></div>
<main id="content" tabindex="-1">
<section class="hero" data-short="${t.short}" data-over="${t.over}" data-ok="${t.ok}" data-done="${t.done}" data-sums="${t.sums}" data-hintshort="${t.hintshort}" data-hintover="${t.hintover}" data-hintok="${t.hintok}"><div class="flood"></div>
<div class="weigh">${SCALE}<div><div role="status"><p id="word">${t.short}</p><p class="figure" id="figure">${m(NOTES[cur][4])}</p><p id="sums"></p></div><p id="hint"></p></div></div>
<div class="pitch"><div><h1>${t.h1}</h1><p class="lead">${t.lead}</p></div><div class="do"><a class="get" href="${GET}">${t.dl}</a><button type="button" id="again" hidden>${t.again}</button></div></div>
<div class="tray" role="group" aria-label="${t.drawer}">${NOTES[cur].map(v => { const a = cur === 'USD' ? '$\u00a0' + v / 100 : m(v); return `<div class="slot"><button type="button" class="more" aria-label="${t.add.replace('$$', () => a)}"><span class="pile" data-face="${a}" aria-hidden="true"></span><span class="lip"><b>${a}</b><small class="many"></small></span></button><button type="button" class="less" aria-label="${t.less.replace('$$', () => a)}">−</button></div>`; }).join('')}</div></section>

<section class="day ink" data-route="day"><div class="top"><h2>${t.dH}</h2><p class="big">${t.dP}</p></div>
<div class="sum"><div class="hold"><p class="big">${t.dL}</p><output id="total">${m(sum)}</output></div><ol>${rows}</ol></div></section>

<section class="film ink" data-route="film"><h2>${t.mH}</h2><video data-sonido controls muted playsinline preload="none" width="1280" height="720" poster="${up}img/film.webp" src="${up}film-en.mp4" aria-label="${t.mA}">${Object.entries(TRACKS).map(([k, n]) => `<track kind="subtitles" srclang="${k}" label="${n}" src="${up}film-en.${k}.vtt">`).join('')}</video></section>

<section class="parts light" data-route="parts"><div class="top"><h2>${t.pH}</h2><p class="big">${t.pP}</p></div>
<div class="dial" role="tablist" aria-label="${t.nav.parts}"><i class="hand" aria-hidden="true"></i>${t.parts.map(([n], i) => `<button type="button" role="tab" id="part-${i}" aria-controls="part" aria-selected="${!i}" tabindex="${i ? -1 : 0}" style="--a:${ANGLES[i]}deg">${n}</button>`).join('')}</div>
<div id="part" role="tabpanel" aria-labelledby="part-0"><div class="shot">${SHOTS.map((s, i) => `<img${i ? '' : ' class="on"'} src="${up}img/${s}-${lang}.webp" width="1200" height="780" alt="${esc(t.shot + t.parts[i][0].toLowerCase())}" loading="lazy">`).join('')}</div><div class="says">${t.parts.map(([, p], i) => `<p class="big"${i ? ' hidden' : ''}>${p}</p>`).join('')}</div></div></section>

<section class="free" data-route="free"><p class="zero" aria-label="${m(0)}">$0</p><div><h2>${t.fH}</h2><p class="big">${t.fP}</p><p class="soft" style="margin-top:16px">${t.fN}</p></div></section>
<section class="asked"><figure><blockquote cite="${ASK}">${t.q}</blockquote><figcaption class="soft">${t.qBy}</figcaption></figure><p class="big">${t.qA}</p></section>
<section class="limits" data-route="limits"><h2>${t.lH}</h2><ul>${t.limits.map(l => `<li>${l}</li>`).join('')}</ul>
<div class="scroll" tabindex="0" role="region" aria-label="${t.tH}"><table><caption>${t.tH}</caption><thead><tr>${t.table[0].map((c, i) => i ? `<th scope="col">${c}</th>` : '<td></td>').join('')}</tr></thead><tbody>${t.table.slice(1).map(r => `<tr>${r.map((c, i) => i ? `<td>${c}</td>` : `<th scope="row">${c}</th>`).join('')}</tr>`).join('')}</tbody></table></div></section>
</main>
<section class="last ink" data-route="download"><div class="end"><div><h2>${t.eH}</h2><p class="big">${t.eP}</p><a class="get" href="${GET}">${t.dl}</a><small>${f(t.eN)}</small></div>${GAUGE}</div>
<footer><p>${t.story}</p><div><nav><a href="https://eyver.top/">${t.by} eyverode</a><a href="${REPO}">${t.src}</a></nav><p class="soft">${t.credits}</p></div></footer></section>
</body>
</html>
`;
}
mkdirSync(at('docs/es'), { recursive: true });
for (const lang of ['en', 'es']) {
  const dir = lang === 'es' ? 'docs/es/' : 'docs/';
  writeFileSync(at(dir + 'index.html'), page(lang));
  for (const r of ROUTES) writeFileSync(at(`${dir}${r}.html`), `<!doctype html>
<html lang="${lang}">
<meta charset="utf-8">
<title>Fiel</title>
<link rel="canonical" href="${SITE}${lang === 'es' ? 'es/' : ''}">
<meta property="og:title" content="Fiel"><meta property="og:image" content="${SITE}img/og.jpg">
<script>try { sessionStorage.fielRoute = '${r}' } catch {} location.replace('./')</script>
<noscript><meta http-equiv="refresh" content="0;url=./"></noscript>
</html>
`);
}
writeFileSync(at('docs/404.html'), `<!doctype html>
<html lang="en">
<meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><meta name="robots" content="noindex">
<title>Fiel</title><link rel="icon" href="/fiel/img/icon-64.png"><link rel="stylesheet" href="/fiel/style.css">
<body><section class="last ink" style="min-height:100svh;display:grid;place-content:center start;gap:24px"><h1 style="font-size:clamp(48px,9vw,140px)">${T.en.lost}</h1><p class="big">${T.es.lost}</p><a class="get" href="/fiel/" style="justify-self:start">${T.en.back}</a></section></body>
</html>
`);
for (const f of ['style.css', 'page.js', 'count.js', 'glass.js', 'sound.js', 'autoplay.js']) copyFileSync(at('site/' + f), at('docs/' + f));
console.log('docs/ written');
