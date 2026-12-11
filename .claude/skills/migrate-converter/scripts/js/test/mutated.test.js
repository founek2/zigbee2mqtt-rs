'use strict';
// node --test test/  (needs NODE_PATH from hc-setup.sh)
const assert = require('node:assert/strict');
const { test } = require('node:test');
const { SNAPSHOT_FIELDS, mutated } = require('../lib/dump/mutated');

const recorded = (e) => {
  const snap = { meta: JSON.stringify(e.meta ?? null) };
  for (const f of SNAPSHOT_FIELDS)
    snap[f] = Array.isArray(e[f]) ? [...e[f]] : e[f];
  return { ...e, __snap: snap };
};

test('an extend without a snapshot is not mutated', () => {
  assert.equal(mutated({ exposes: [] }), false);
});

test('an unchanged extend is not mutated', () => {
  const fz = { cluster: 'genOnOff' };
  const e = recorded({ fromZigbee: [fz], exposes: [], meta: { a: 1 } });
  assert.equal(mutated(e), false);
});

test('a converter added after the call is a mutation', () => {
  const e = recorded({ fromZigbee: [] });
  e.fromZigbee.push({ cluster: 'genOnOff' });
  assert.equal(mutated(e), true);
});

test('a replaced field is a mutation', () => {
  const e = recorded({ configure: [() => {}] });
  e.configure = [() => {}];
  assert.equal(mutated(e), true);
});

test('a changed meta is a mutation', () => {
  const e = recorded({ meta: { a: 1 } });
  e.meta.a = 2;
  assert.equal(mutated(e), true);
});
