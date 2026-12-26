import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { normalize } from './protocol.js';
import { sample } from './demo.js';
import { rooms } from './rooms.js';
const plan = JSON.parse(await readFile(new URL('./generated/plan.json', import.meta.url)));
const layout = plan.map(({ id, displays }) => ({
  id,
  count: displays.filter((d) => d.kind === 'wall').length,
}));

test('Every room has a catalog entry and one synthetic panel per wall', () => {
  const snapshot = sample();
  const result = normalize(snapshot, layout);
  assert.deepEqual(Object.keys(rooms).sort(), layout.map((r) => r.id).sort());
  assert.deepEqual(Object.keys(snapshot.rooms).sort(), Object.keys(rooms).sort());
  for (const { id, count } of layout) {
    assert.ok(count > 0);
    assert.equal(snapshot.rooms[id].length, count);
    assert.deepEqual(result.rooms[id], snapshot.rooms[id]);
  }
});

test('A snapshot can cover one room. Measured zero survives, unrelated fields do not.', () => {
  const panel = {
    title: 'Sales',
    metric: 'Orders',
    value: 0,
    rows: [
      ['A', 1],
      ['B', 2],
      ['C', 0],
    ],
    ignored: 'not-for-display',
  };
  const result = normalize(
    { version: 1, updatedAt: new Date().toISOString(), rooms: { sales: [panel], unknown: [panel] } },
    layout,
  );
  assert.equal(result.rooms.sales[0].value, 0);
  assert.deepEqual(result.rooms.clients, [null, null]);
  assert.equal(result.rooms.unknown, undefined);
  assert.ok(!JSON.stringify(result).includes('not-for-display'));
});

test('Unknown version, invalid or stale time and malformed panels fail closed', () => {
  const data = sample();
  const now = Date.parse(data.updatedAt);
  assert.equal(normalize({ ...data, version: 2 }, layout), null);
  assert.equal(normalize({ ...data, updatedAt: 'bad' }, layout), null);
  assert.equal(normalize(data, layout, now + 120000), null);
  assert.equal(normalize(data, layout, now - 31000), null);
  data.rooms.clients[0].rows[2][1] = '1';
  data.rooms.dev[0].title = 'x'.repeat(37);
  data.rooms.sales[0].value = Infinity;
  const result = normalize(data, layout);
  assert.equal(result.rooms.clients[0], null);
  assert.equal(result.rooms.sales[0], null);
  assert.equal(result.rooms.dev[0], null);
  assert.ok(result.rooms.dev[1]);
});
