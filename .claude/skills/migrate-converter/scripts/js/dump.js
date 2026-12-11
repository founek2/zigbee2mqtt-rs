// Dumps herdsman's Tuya definitions with recorded extend calls, converter names and configure
// sources, plus kind (light / switch / ... by the exposes) and dp (built on Tuya datapoints):
//   node dump.js > tuya_defs.json        (needs NODE_PATH from hc-setup.sh)
const path = require("path");
const pkg = path.dirname(require.resolve("zigbee-herdsman-converters/package.json"));
const lib = (p) => require(path.join(pkg, "dist", p));
const tuya = lib("lib/tuya.js");
const m = lib("lib/modernExtend.js");
const fz = lib("converters/fromZigbee.js");
const tz = lib("converters/toZigbee.js");
const hc = require("zigbee-herdsman-converters");
const fs = require("fs");

function wrapAll(obj, prefix) {
  for (const k of Object.keys(obj)) {
    const f = obj[k];
    if (typeof f !== "function") continue;
    obj[k] = function (...args) {
      const r = f.apply(this, args);
      if (r && typeof r === "object") {
        // a vendor wrapper returning an m.* result as it is (lumi.lumiCurtainSpeed ->
        // m.numeric({...})): that inner call describes the extend too
        // (an object exported under two names is wrapped twice: keep the first wrap's inner)
        const inner = r.__call && !mutated(r) ? (r.__call.name === prefix + k ? r.__call.inner : r.__call) : undefined;
        Object.defineProperty(r, "__call", { value: { name: prefix + k, args, inner }, enumerable: false, configurable: true });
        // what the call returned: a wrapper changing it afterwards (local extends replacing the
        // exposes / converters of an m.* result) makes the recorded call wrong
        const snap = {};
        for (const f of ["exposes", "fromZigbee", "toZigbee", "configure", "onEvent", "options"]) snap[f] = Array.isArray(r[f]) ? [...r[f]] : r[f];
        snap.meta = JSON.stringify(r.meta ?? null);
        Object.defineProperty(r, "__snap", { value: snap, enumerable: false, configurable: true });
      }
      return r;
    };
    // the function's own source, for a definition using it as it is (`onEvent: readInitialBatteryState`)
    Object.defineProperty(obj[k], "__source", { value: String(f), enumerable: false });
  }
}
wrapAll(tuya.modernExtend, "tuya.");
wrapAll(m, "m.");

// value converters: the named ones by identity, factories (valueConverterBasic.*, and the
// function-valued valueConverter.* such as static / phaseVariant2WithPhase) by their call
const vcNames = new Map();
for (const [k, v] of Object.entries(tuya.valueConverter)) if (v && typeof v === "object") vcNames.set(v, k);
wrapAll(tuya.valueConverterBasic, "basic.");
wrapAll(tuya.valueConverter, "");

const names = new Map();
for (const [mod, prefix] of [[fz, "fz."], [tz, "tz."], [tuya.fz, "tuya.fz."], [tuya.tz, "tuya.tz."]]) {
  for (const [k, v] of Object.entries(mod)) if (v && typeof v === "object" && !names.has(v)) names.set(v, prefix + k);
}
for (const f of fs.readdirSync(path.join(pkg, "dist/lib")).filter((f) => f.endsWith(".js"))) {
  let mod;
  try { mod = lib(`lib/${f}`); } catch (e) { continue; }
  const lname = f.replace(/\.js$/, "");
  for (const [k, v] of Object.entries(mod)) {
    if (!v || typeof v !== "object" || Array.isArray(v)) continue;
    for (const [ck, c] of Object.entries(v)) {
      if (c && typeof c === "object" && (c.convert || c.convertSet || c.convertGet) && !names.has(c)) names.set(c, `${lname}.${k}.${ck}`);
    }
  }
}
const conv = (c) => names.get(c) ?? (c && (c.cluster || c.key) ? "LOCAL:" + JSON.stringify({ cluster: c.cluster, type: c.type, key: c.key, src: String(c.convert || c.convertSet || "") + (c.convertGet ? "\nGET " + String(c.convertGet) : "") }) : "UNKNOWN");

function ser(v) {
  if (v === tuya.skip.stateOnAndBrightnessPresent) return { skip: "state_on_and_brightness_present" };
  if (typeof v === "function") return { fn: v.toString() };
  if (Array.isArray(v)) return v.map(ser);
  if (v instanceof tuya.Enum) return { tuya_enum: v.valueOf() };
  if (v && typeof v === "object" && vcNames.has(v)) return { vc: vcNames.get(v) };
  if (v && typeof v === "object" && v.__call && !v.__call.name.includes(".") ) return { vc_call: v.__call.name, args: ser(v.__call.args) };
  if (v && typeof v === "object" && v.__call && v.__call.name.startsWith("basic.")) return { vc_call: v.__call.name, args: ser(v.__call.args) };
  if (v && typeof v === "object") {
    if (v.constructor && /Numeric|Binary|Enum|Composite|Text|List|Switch|Light|Cover|Climate|Lock|Fan/.test(v.constructor.name)) return { expose: JSON.parse(JSON.stringify(v)) };
    const o = {};
    for (const [k, x] of Object.entries(v)) o[k] = ser(x);
    return o;
  }
  return v;
}

// vendor libraries' modern extend objects (lumi.lumiModernExtend, ...): named by their call
for (const f of fs.readdirSync(path.join(pkg, "dist/lib")).filter((f) => f.endsWith(".js"))) {
  let mod;
  try { mod = lib(`lib/${f}`); } catch (e) { continue; }
  const name = f.replace(/\.js$/, "");
  if (name === "tuya" || name === "modernExtend") continue;
  for (const [k, v] of Object.entries(mod)) {
    if (v && typeof v === "object" && /extend$/i.test(k) && !Array.isArray(v)) wrapAll(v, `${name}.`);
  }
  // extends exported as plain functions (ikea.ikeaBattery): device files call them through the
  // module object (`(0, ikea_1.ikeaBattery)()`), so replacing the export names them too
  const fns = {};
  for (const [k, v] of Object.entries(mod)) if (typeof v === "function" && !/^[A-Z]/.test(k)) fns[k] = v;
  wrapAll(fns, `${name}.`);
  for (const k of Object.keys(fns)) {
    try { mod[k] = fns[k]; } catch (e) { /* a getter-only export stays unnamed */ }
  }
}

// extends a device file defines for itself (`const lockExtend = (meta = {}, ..) => ({..})` in
// yale.js): their call sites are rewritten to go through wrapAll, named `<file>.<function>`
// (`yale.lockExtend`), so they record their arguments like the exported ones; the members of an
// object of extends are `<file>.<object>.<member>`
const Module = require("module");
global.__dumpLocalExtend = (prefix, k, f) => {
  const o = { [k]: f };
  wrapAll(o, prefix);
  return o[k];
};
function requireDeviceFile(file) {
  const full = path.join(pkg, "dist/devices", file);
  const src = fs.readFileSync(full, "utf8");
  const locals = [...src.matchAll(/^(?:const|function) (\w*Extend)\b/gm)].map((m) => m[1]);
  if (!locals.length) return require(full);
  let out = src;
  const prefix = file.replace(/\.js$/, "") + ".";
  for (const k of locals) {
    out = out.replace(new RegExp(`(?<![\\w.$])(?<!function\\s+)${k}\\(`, "g"), `__dumpLocalExtend(${JSON.stringify(prefix)}, ${JSON.stringify(k)}, ${k})(`);
    // an object of extends (`const heimanExtend = { radarDelayTime: (args) => .. }`):
    // `heimanExtend.radarDelayTime(` is named `heiman.heimanExtend.radarDelayTime`
    out = out.replace(new RegExp(`(?<![\\w.$])${k}\\.(\\w+)\\(`, "g"), (_, f) => `__dumpLocalExtend(${JSON.stringify(prefix + k + ".")}, ${JSON.stringify(f)}, ${k}.${f})(`);
  }
  const mod = new Module(full, module);
  mod.filename = full;
  mod.paths = Module._nodeModulePaths(path.dirname(full));
  mod._compile(out, full);
  return mod.exports;
}

// DUMP_FILES=all: every device file (each definition gets its `file`); default devices/tuya.js
const files = process.env.DUMP_FILES === "all"
  ? fs.readdirSync(path.join(pkg, "dist/devices")).filter((f) => f.endsWith(".js") && f !== "index.js")
  : ["tuya.js"];
const defs = [];
for (const f of files) {
  let ds;
  try { ds = requireDeviceFile(f).definitions || []; } catch (e) { continue; }
  for (const d of ds) defs.push([f, d]);
}
/// Whether an extend was changed after its recorded call returned.
function mutated(e) {
  const snap = e.__snap;
  if (!snap) return false;
  for (const f of ["exposes", "fromZigbee", "toZigbee", "configure", "onEvent", "options"]) {
    const a = snap[f], b = e[f];
    if (Array.isArray(a) !== Array.isArray(b)) return true;
    if (Array.isArray(a) && (a.length !== b.length || a.some((x, i) => x !== b[i]))) return true;
    if (!Array.isArray(a) && a !== b) return true;
  }
  return snap.meta !== JSON.stringify(e.meta ?? null);
}

/// What a wrapper changed in an extend: converters added / removed (by name), other fields changed.
function changes(e) {
  const snap = e.__snap, out = {};
  for (const f of ["fromZigbee", "toZigbee"]) {
    const a = snap[f] ?? [], b = e[f] ?? [];
    const added = b.filter((x) => !a.includes(x)), removed = a.filter((x) => !b.includes(x));
    if (added.length) out[`${f}_added`] = added.map(conv);
    if (removed.length) out[`${f}_removed`] = removed.map(conv);
  }
  for (const f of ["exposes", "configure", "onEvent", "options"]) {
    const a = snap[f], b = e[f];
    const same = Array.isArray(a) && Array.isArray(b) ? a.length === b.length && a.every((x, i) => x === b[i]) : a === b;
    if (!same) out[`${f}_changed`] = true;
  }
  if (snap.meta !== JSON.stringify(e.meta ?? null)) out.meta = ser(e.meta ?? null);
  if (e.ota !== undefined) out.ota = !!e.ota;
  return out;
}

const out = [];
for (const [file, d] of defs) {
  let prepared;
  try { prepared = hc.prepareDefinition(d); } catch (e) { prepared = null; }
  let exposes = null;
  if (Array.isArray(d.exposes)) exposes = d.exposes.map((e) => JSON.parse(JSON.stringify(e)));
  else if (typeof d.exposes === "function") exposes = { fn: d.exposes.toString() };
  let ex = [];
  try { ex = prepared ? (typeof prepared.exposes === "function" ? prepared.exposes(undefined, {}) : prepared.exposes) : []; } catch (e) { ex = []; }
  const types = new Set((ex || []).map((x) => x && x.type));
  const kind = ["climate", "cover", "light", "lock", "fan"].find((t) => types.has(t)) || (types.has("switch") ? "switch" : "sensor/other");
  // datapoint converters, a dp* extend, tuyaBase({dp: true}) or a TS0601 fingerprint
  const dp = (d.fromZigbee ?? []).some((c) => c === tuya.fz.datapoints) ||
    (d.extend ?? []).some((e) => e.__call && (/^tuya\.dp/.test(e.__call.name) || (e.__call.name === "tuya.tuyaBase" && e.__call.args[0]?.dp))) ||
    (d.fingerprint ?? []).some((f) => f.modelID === "TS0601");
  out.push({
    model: d.model, file, kind, dp, vendor: d.vendor, description: d.description,
    zigbee_model: d.zigbeeModel ?? [], fingerprint: d.fingerprint ?? [],
    white_label: (d.whiteLabel ?? []).map((w) => ({ vendor: w.vendor, model: w.model, description: w.description, fingerprint: w.fingerprint })),
    ota: !!(prepared && prepared.ota),
    meta: ser(d.meta ?? null),
    endpoint: d.endpoint ? d.endpoint.toString() : null,
    exposes,
    from_zigbee: (d.fromZigbee ?? []).map(conv),
    to_zigbee: (d.toZigbee ?? []).map(conv),
    extend: (d.extend ?? []).map((e) => (e.__call ? (mutated(e) ? { name: `MUTATED ${e.__call.name}`, args: ser(e.__call.args), diff: changes(e) } : { name: e.__call.name, args: ser(e.__call.args), ...(e.__call.inner ? { inner: { name: e.__call.inner.name, args: ser(e.__call.inner.args) } } : {}) }) : { name: "UNKNOWN" })),
    configure: d.configure ? (Array.isArray(d.configure) ? d.configure.map(String) : d.configure.toString()) : null,
    on_event: d.onEvent ? (d.onEvent.__source ?? String(d.onEvent)) : null,
    options: d.options ? d.options.map((o) => JSON.parse(JSON.stringify(o))) : null,
  });
}
console.log(JSON.stringify(out));
