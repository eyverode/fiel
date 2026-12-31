// node --test site/
import test from 'node:test'; import assert from 'node:assert/strict';
import { NOTES, START, sum, lean, money, evening } from './count.js';
test('the needle follows src/aguja.rs', () => {
  assert.equal(lean(0, 684500), 0); assert.ok(lean(-5000, 684500) < -6 && lean(-5000, 684500) > -20);
  assert.ok(lean(-50000, 684500) < lean(-5000, 684500)); assert.ok(lean(5000, 684500) > 0); assert.equal(lean(-9e15, 0), -58);
});
test('money reads as in the app', () => { assert.equal(money(116000, 'COP'), '$\u00a0116.000'); assert.equal(money(-11605, 'USD'), '$\u00a0116.05'); assert.equal(money(123456700, 'USD'), '$\u00a01,234,567.00'); });
test('the first drawer is short by one note', () => { for (const c of ['COP', 'USD']) assert.equal(START[c].should - sum(NOTES[c], START[c].drawer), NOTES[c][4]); });
test('no evening starts balanced, and all can be', () => { for (let i = 0; i < 5000; i++) { const e = evening(NOTES.COP), d = sum(NOTES.COP, e.drawer); assert.notEqual(d, e.should); assert.ok(e.should > 0 && d >= 0 && e.should % 1000 === 0 && e.drawer.every(n => n >= 0)); } });
