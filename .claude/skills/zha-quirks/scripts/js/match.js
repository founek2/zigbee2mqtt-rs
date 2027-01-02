#!/usr/bin/env node
'use strict';
// Which zigbee-herdsman-converters definition zigbee2mqtt picks for each device, as its
// `findByDevice` does (fingerprints first, then the zigbee model; a white label's model when its
// fingerprint matches). Reads a JSON array of `[manufacturerName, modelID]` pairs on stdin and
// prints a JSON array of the same length: `{model, vendor, white_label_of, type}` or null.
// `type` is the device type ("Router" / "EndDevice") the definition's fingerprint needed, tried
// when the device alone matches nothing (ZHA's quirks don't name one).
//
//   echo '[["_TZ3210_tgvtvdoc", "TS0207"]]' | node match.js
//
// Needs NODE_PATH from the migrate-converter skill's hc-setup.sh.
console.log = console.info = console.debug = console.error;
const hc = require('zigbee-herdsman-converters');
const { stubDevice } = require('../../../migrate-converter/scripts/js/lib/herdsman');

async function main() {
  const chunks = [];
  for await (const chunk of process.stdin) chunks.push(chunk);
  const pairs = JSON.parse(Buffer.concat(chunks).toString('utf8'));
  const out = [];
  for (const [manufacturerName, modelID] of pairs) {
    const base = { modelID: modelID ?? undefined, manufacturerName: manufacturerName ?? undefined };
    // ZHA doesn't know the device type; a fingerprint that names one matches a device of it
    let fields;
    let def;
    for (const type of [undefined, 'Router', 'EndDevice']) {
      fields = type ? { ...base, type } : base;
      def = await hc.findByDevice(stubDevice(fields)).catch(() => undefined);
      if (def) break;
    }
    if (!def) {
      out.push(null);
      continue;
    }
    // a white label keeps its base definition's zigbee models; its own model is what matched
    const baseModel = (await hc.findDefinition(stubDevice(fields)).catch(() => undefined))?.model;
    out.push({
      model: def.model,
      vendor: def.vendor,
      white_label_of: baseModel && baseModel !== def.model ? baseModel : null,
      type: fields.type ?? null,
    });
  }
  process.stdout.write(`${JSON.stringify(out)}\n`);
}

main().catch((e) => {
  process.stderr.write(`${e.stack}\n`);
  process.exit(1);
});
