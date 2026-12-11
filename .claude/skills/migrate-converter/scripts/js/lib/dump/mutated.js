'use strict';
// An extend a wrapper changed after its recorded call returned (MUTATED), and what changed.
const { converterName } = require('./names');
const { ser } = require('./serialize');

// the fields of an extend's result compared with what the call returned (and `meta`)
const SNAPSHOT_FIELDS = [
  'exposes',
  'fromZigbee',
  'toZigbee',
  'configure',
  'onEvent',
  'options',
];

function same(a, b) {
  if (Array.isArray(a) !== Array.isArray(b)) return false;
  if (!Array.isArray(a)) return a === b;
  return a.length === b.length && a.every((x, i) => x === b[i]);
}

/** Whether an extend was changed after its recorded call returned. */
function mutated(e) {
  const snap = e.__snap;
  if (!snap) return false;
  if (SNAPSHOT_FIELDS.some((f) => !same(snap[f], e[f]))) return true;
  return snap.meta !== JSON.stringify(e.meta ?? null);
}

/** What a wrapper changed: converters added / removed (by name), other fields changed. */
function changes(e) {
  const snap = e.__snap;
  const out = {};
  for (const f of ['fromZigbee', 'toZigbee']) {
    const a = snap[f] ?? [];
    const b = e[f] ?? [];
    const added = b.filter((x) => !a.includes(x));
    const removed = a.filter((x) => !b.includes(x));
    if (added.length) out[`${f}_added`] = added.map(converterName);
    if (removed.length) out[`${f}_removed`] = removed.map(converterName);
  }
  for (const f of ['exposes', 'configure', 'onEvent', 'options']) {
    if (!same(snap[f], e[f])) out[`${f}_changed`] = true;
  }
  if (snap.meta !== JSON.stringify(e.meta ?? null)) {
    out.meta = ser(e.meta ?? null);
  }
  if (e.ota !== undefined) out.ota = !!e.ota;
  return out;
}

module.exports = { SNAPSHOT_FIELDS, changes, mutated };
