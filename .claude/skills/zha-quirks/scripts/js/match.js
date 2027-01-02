#!/usr/bin/env node
'use strict';
// Which zigbee-herdsman-converters definition zigbee2mqtt picks for each device, as its
// `findByDevice` does (fingerprints first, then the zigbee model; a white label's model when its
// fingerprint matches). Reads a JSON array of `[manufacturerName, modelID]` pairs on stdin and
// prints a JSON array of the same length: `{model, vendor, white_label_of, type, loose}` or null.
//
// ZHA's names aren't always the bytes the device sends, which zigbee2mqtt compares: zigpy strips
// the NUL padding (herdsman has `"GbxAXL2\u0000"`), and quirks spell some manufacturers otherwise
// (`CentraLite` / `Centralite`). When `findByDevice` finds nothing, the device is tried
// - as a router and as an end device (`type`: a fingerprint that names one), then
// - loosely (`loose`): `"names"` with NULs and surrounding spaces ignored and the manufacturer
//   in any case, `"model"` by the model ID alone (a fingerprint of another manufacturer: the same
//   product, or only the same chip; check it).
//
//   echo '[["_TZ3210_tgvtvdoc", "TS0207"]]' | node match.js
//
// Needs NODE_PATH from the migrate-converter skill's hc-setup.sh.
console.log = console.info = console.debug = console.error;
const hc = require('zigbee-herdsman-converters');
const { allDefinitions, stubDevice } = require('../../../migrate-converter/scripts/js/lib/herdsman');

const norm = (s) => (typeof s === 'string' ? s.replace(/\u0000/g, '').trim() : s);
const normMf = (s) => (typeof s === 'string' ? norm(s).toLowerCase() : s);

let index;
/** Every definition's zigbee models and fingerprints, normalized: `[{def, model, manufacturer}]`. */
function looseIndex() {
  if (index) return index;
  index = [];
  for (const { def } of allDefinitions()) {
    for (const z of def.zigbeeModel ?? []) index.push({ def, model: norm(z), manufacturer: undefined });
    for (const f of def.fingerprint ?? []) {
      if (f.modelID === undefined) continue;
      index.push({ def, model: norm(f.modelID), manufacturer: normMf(f.manufacturerName) });
    }
  }
  return index;
}

/** A definition matching by normalized names, or by the model ID alone. */
function looseMatch(manufacturerName, modelID) {
  const model = norm(modelID);
  if (!model) return undefined;
  const mf = normMf(manufacturerName);
  const same = looseIndex().filter((e) => e.model === model);
  const names =
    same.find((e) => e.manufacturer !== undefined && e.manufacturer === mf) ??
    same.find((e) => e.manufacturer === undefined);
  if (names) return { def: names.def, loose: 'names' };
  if (same.length) return { def: same[0].def, loose: 'model' };
  return undefined;
}

async function exact(base) {
  // ZHA doesn't know the device type; a fingerprint that names one matches a device of it
  for (const type of [undefined, 'Router', 'EndDevice']) {
    const fields = type ? { ...base, type } : base;
    const def = await hc.findByDevice(stubDevice(fields)).catch(() => undefined);
    if (def) return { def, fields };
  }
  return undefined;
}

async function main() {
  const chunks = [];
  for await (const chunk of process.stdin) chunks.push(chunk);
  const pairs = JSON.parse(Buffer.concat(chunks).toString('utf8'));
  const out = [];
  for (const [manufacturerName, modelID] of pairs) {
    const base = { modelID: modelID ?? undefined, manufacturerName: manufacturerName ?? undefined };
    const found = await exact(base);
    if (found) {
      // a white label keeps its base definition's zigbee models; its own model is what matched
      const baseModel = (await hc.findDefinition(stubDevice(found.fields)).catch(() => undefined))?.model;
      out.push({
        model: found.def.model,
        vendor: found.def.vendor,
        white_label_of: baseModel && baseModel !== found.def.model ? baseModel : null,
        type: found.fields.type ?? null,
        loose: null,
      });
      continue;
    }
    const loose = looseMatch(manufacturerName, modelID);
    out.push(
      loose
        ? { model: loose.def.model, vendor: loose.def.vendor, white_label_of: null, type: null, loose: loose.loose }
        : null,
    );
  }
  process.stdout.write(`${JSON.stringify(out)}\n`);
}

main().catch((e) => {
  process.stderr.write(`${e.stack}\n`);
  process.exit(1);
});
