const test = require('node:test');
const assert = require('node:assert/strict');
const load = require('./load');

const { tourPlace } = load(['dom.js', 'tutorial.js'], 'tourPlace', { $: () => null, document: { querySelector: () => null, querySelectorAll: () => [], addEventListener() {} } });
const card = { width: 340, height: 180 };
const view = { width: 1100, height: 700 };
const place = (x, y, width, height) => ({ ...tourPlace({ x, y, width, height }, card, view) });

test('the tutorial card goes under the lit part, else beside it, and stays on the screen', () => {
  assert.deepEqual(place(100, 100, 300, 80), { x: 100, y: 194, side: 'below' });
  assert.deepEqual(place(100, 600, 300, 80), { x: 100, y: 406, side: 'above' });
  assert.deepEqual(place(20, 10, 300, 680), { x: 334, y: 12, side: 'right' });
  assert.deepEqual(place(700, 10, 390, 680), { x: 346, y: 12, side: 'left' });
  assert.deepEqual(place(2, 2, 1096, 696), { x: 12, y: 508, side: null });
  assert.equal(place(1000, 100, 90, 30).x, 748);
});

test('with no room beside the lit part, the card covers as few of its buttons as it can', () => {
  const whole = { x: 2, y: 2, width: 1096, height: 696 };
  const bottomLeft = { x: 40, y: 600, width: 100, height: 32 };
  assert.deepEqual({ ...tourPlace(whole, card, view, [bottomLeft]) }, { x: 748, y: 12, side: null });
});

test('with nothing to point at, the tutorial card is in the middle', () => {
  assert.deepEqual({ ...tourPlace(null, card, view) }, { x: 380, y: 260, side: null });
});
