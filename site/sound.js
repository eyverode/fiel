// Counter sounds, computed on the fly: a banknote, a coin, the needle's ratchet and the bell of an old cash register.
let ctx, out, hiss, quiet = false;
try { quiet = localStorage.fielQuiet === '1'; } catch {}
export const muted = () => quiet;
export function mute(v) { quiet = v; try { localStorage.fielQuiet = v ? '1' : '0'; } catch {} }

function ready() {
  if (!ctx) {
    ctx = new AudioContext(); out = new GainNode(ctx, { gain: .8 }); out.connect(ctx.destination);
    hiss = new AudioBuffer({ length: ctx.sampleRate * .4, sampleRate: ctx.sampleRate });
    const d = hiss.getChannelData(0); for (let i = 0; i < d.length; i++) d[i] = Math.random() * 2 - 1;
  }
  if (ctx.state === 'suspended') ctx.resume();
}
function brush(at, len, from, to, level, q = .9) {
  const t = ctx.currentTime + .005 + at, s = new AudioBufferSourceNode(ctx, { buffer: hiss }), f = new BiquadFilterNode(ctx, { type: 'bandpass', frequency: from, Q: q }), g = new GainNode(ctx, { gain: 0 });
  f.frequency.setValueAtTime(from, t); f.frequency.exponentialRampToValueAtTime(to, t + len);
  g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(level, t + len * .25); g.gain.exponentialRampToValueAtTime(.0001, t + len);
  s.connect(f).connect(g).connect(out); s.start(t, Math.random() * .2); s.stop(t + len);
}
function ring(hz, at, len, level) {
  const t = ctx.currentTime + .005 + at, o = new OscillatorNode(ctx, { frequency: hz }), g = new GainNode(ctx, { gain: 0 });
  g.gain.setValueAtTime(0, t); g.gain.linearRampToValueAtTime(level, t + .002); g.gain.exponentialRampToValueAtTime(.0001, t + len);
  o.connect(g).connect(out); o.start(t); o.stop(t + len + .02);
}
export function play(name) {
  if (quiet) return;
  try { ready(); } catch { return; }
  if (name === 'tap') brush(0, .03, 2600, 1700, .22, 2);
  if (name === 'note') { brush(0, .13, 1500, 4800, .24); brush(.1, .05, 900, 500, .3, 1.5); }
  if (name === 'take') brush(0, .12, 4600, 1500, .2);
  if (name === 'needle') for (const at of [0, .045, .1, .17, .26]) brush(at, .016, 3400, 2600, .16, 6);
  if (name === 'bell') { brush(0, .05, 500, 240, .5, 1); for (const [hz, len, l] of [[2093, 1.5, .11], [4186 * 1.003, .8, .045], [5650, .4, .025], [2637, 1.3, .05]]) { ring(hz, .05, len, l); ring(hz, .17, len, l * .8); } }
}
