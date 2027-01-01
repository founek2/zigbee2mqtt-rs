'use strict';
// One definition as dump.js writes it (rhaiport/dump.py describes the fields).
const hc = require('zigbee-herdsman-converters');
const { plain } = require('../herdsman');
const { tuya } = require('./libs');
const { changes, mutated } = require('./mutated');
const { converterName } = require('./names');
const { ser } = require('./serialize');

function dumpDefinition(file, d) {
  let prepared;
  try {
    prepared = hc.prepareDefinition(d);
  } catch {
    prepared = null;
  }
  return {
    model: d.model,
    file,
    kind: kind(prepared),
    dp: datapoints(d),
    vendor: d.vendor,
    description: d.description,
    version: d.version ?? null,
    zigbee_model: d.zigbeeModel ?? [],
    fingerprint: d.fingerprint ?? [],
    white_label: (d.whiteLabel ?? []).map((w) => ({
      vendor: w.vendor,
      model: w.model,
      description: w.description,
      fingerprint: w.fingerprint,
    })),
    ota: !!(prepared && prepared.ota),
    meta: ser(d.meta ?? null),
    endpoint: d.endpoint ? d.endpoint.toString() : null,
    exposes: exposes(d),
    from_zigbee: (d.fromZigbee ?? []).map(converterName),
    to_zigbee: (d.toZigbee ?? []).map(converterName),
    extend: (d.extend ?? []).map(extend),
    configure: d.configure
      ? Array.isArray(d.configure)
        ? d.configure.map(String)
        : d.configure.toString()
      : null,
    on_event: d.onEvent ? (d.onEvent.__source ?? String(d.onEvent)) : null,
    options: d.options ? d.options.map(plain) : null,
  };
}

/** The exposes: a list as published, or a function's source. */
function exposes(d) {
  if (Array.isArray(d.exposes)) return d.exposes.map(plain);
  if (typeof d.exposes === 'function') return { fn: d.exposes.toString() };
  return null;
}

/** light / switch / cover / climate / lock / fan / sensor/other, by the exposes. */
function kind(prepared) {
  let ex = [];
  try {
    if (prepared) {
      ex =
        typeof prepared.exposes === 'function'
          ? prepared.exposes(undefined, {})
          : prepared.exposes;
    }
  } catch {
    ex = [];
  }
  const types = new Set((ex || []).map((x) => x && x.type));
  return (
    ['climate', 'cover', 'light', 'lock', 'fan'].find((t) => types.has(t)) ||
    (types.has('switch') ? 'switch' : 'sensor/other')
  );
}

/** Built on Tuya datapoints: their converter, a dp* extend, tuyaBase({dp: true}), TS0601. */
function datapoints(d) {
  const dpExtend = (e) =>
    e.__call &&
    (e.__call.name.startsWith('tuya.dp') ||
      (e.__call.name === 'tuya.tuyaBase' && e.__call.args[0]?.dp));
  return (
    (d.fromZigbee ?? []).some((c) => c === tuya.fz.datapoints) ||
    (d.extend ?? []).some(dpExtend) ||
    (d.fingerprint ?? []).some((f) => f.modelID === 'TS0601')
  );
}

/**
 * A recorded extend: its call (with `part`, its index in the array a call returned), MUTATED
 * with the diff, or UNKNOWN with what it `adds` (an object literal in the definition).
 */
function extend(e) {
  const call = e.__call;
  if (!call) return { name: 'UNKNOWN', adds: adds(e) };
  const part = call.part === undefined ? {} : { part: call.part };
  if (mutated(e)) {
    return {
      name: `MUTATED ${call.name}`,
      args: ser(call.args),
      ...part,
      diff: changes(e),
    };
  }
  // a device file's own extend: what it adds, and its function's source
  const local =
    call.source === undefined
      ? {}
      : { adds: adds(e), ...(call.source ? { source: call.source } : {}) };
  return {
    name: call.name,
    args: ser(call.args),
    ...part,
    ...local,
    ...(call.inner
      ? { inner: { name: call.inner.name, args: ser(call.inner.args) } }
      : {}),
  };
}

/** What an unnamed extend adds: its converters, exposes, configure, onEvent and meta. */
function adds(e) {
  if (!e || typeof e !== 'object') return {};
  const fns = (x) =>
    x
      ? [x]
          .flat()
          .filter(Boolean)
          .map((f) => f.__source ?? String(f))
      : undefined;
  const out = {
    from_zigbee: e.fromZigbee?.map(converterName),
    to_zigbee: e.toZigbee?.map(converterName),
    exposes: Array.isArray(e.exposes)
      ? e.exposes.map((x) => (typeof x === 'function' ? String(x) : plain(x)))
      : fns(e.exposes),
    configure: fns(e.configure),
    on_event: fns(e.onEvent),
    meta: e.meta ? ser(e.meta) : undefined,
  };
  return Object.fromEntries(
    Object.entries(out).filter(([, v]) => v !== undefined),
  );
}

module.exports = { dumpDefinition };
