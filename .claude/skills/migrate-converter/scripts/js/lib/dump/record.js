'use strict';
// Recording extend calls: each wrapped function's result remembers its call (`__call`: name,
// arguments, and the m.* call a vendor wrapper returned as it is) and what it returned
// (`__snap`), so a wrapper changing the result afterwards shows as MUTATED (mutated.js).
const { distFiles, requireDist } = require('../herdsman');
const { SNAPSHOT_FIELDS, mutated } = require('./mutated');

/** Replaces the functions of `obj` by recording ones named `<prefix><key>`. */
function wrapAll(obj, prefix) {
  for (const k of Object.keys(obj)) {
    const f = obj[k];
    if (typeof f !== 'function') continue;
    obj[k] = function (...args) {
      const r = f.apply(this, args);
      if (r && typeof r === 'object') record(r, prefix + k, args);
      return r;
    };
    // the function's own source, for a definition using it as it is
    // (`onEvent: readInitialBatteryState`)
    Object.defineProperty(obj[k], '__source', {
      value: String(f),
      enumerable: false,
    });
  }
}

function record(r, name, args) {
  // a vendor wrapper returning an m.* result as it is (lumi.lumiCurtainSpeed ->
  // m.numeric({...})): that inner call describes the extend too (an object exported under
  // two names is wrapped twice: keep the first wrap's inner)
  const inner =
    r.__call && !mutated(r)
      ? r.__call.name === name
        ? r.__call.inner
        : r.__call
      : undefined;
  Object.defineProperty(r, '__call', {
    value: { name, args, inner },
    enumerable: false,
    configurable: true,
  });
  // what the call returned: a wrapper changing it afterwards (local extends replacing the
  // exposes / converters of an m.* result) makes the recorded call wrong
  const snap = {};
  for (const f of SNAPSHOT_FIELDS) {
    snap[f] = Array.isArray(r[f]) ? [...r[f]] : r[f];
  }
  snap.meta = JSON.stringify(r.meta ?? null);
  Object.defineProperty(r, '__snap', {
    value: snap,
    enumerable: false,
    configurable: true,
  });
}

/**
 * The vendor libraries' extends, named by their call: their modern extend objects
 * (lumi.lumiModernExtend, ...) and the extends exported as plain functions (ikea.ikeaBattery).
 */
function wrapVendorLibraries() {
  for (const f of distFiles('lib')) {
    let mod;
    try {
      mod = requireDist(`lib/${f}`);
    } catch {
      continue;
    }
    const name = f.replace(/\.js$/, '');
    if (name === 'tuya' || name === 'modernExtend') continue;
    for (const [k, v] of Object.entries(mod)) {
      if (
        v &&
        typeof v === 'object' &&
        /extend$/i.test(k) &&
        !Array.isArray(v)
      ) {
        wrapAll(v, `${name}.`);
      }
    }
    // device files call them through the module object (`(0, ikea_1.ikeaBattery)()`), so
    // replacing the export names them too
    const fns = {};
    for (const [k, v] of Object.entries(mod)) {
      if (typeof v === 'function' && !/^[A-Z]/.test(k)) fns[k] = v;
    }
    wrapAll(fns, `${name}.`);
    for (const k of Object.keys(fns)) {
      try {
        mod[k] = fns[k];
      } catch {
        // a getter-only export stays unnamed
      }
    }
  }
}

module.exports = { wrapAll, wrapVendorLibraries };
