#!/usr/bin/env node
'use strict';
// Runs herdsman-converters' generateDefinition on mock devices and writes what it generates:
// the expected values of zigbee2mqtt-rs's generated definitions (crates/devices/src/generate/).
//
//   node generate-fixture.js <spec.json> [--out <fixture.json>]
//
// The spec is a list of devices, as the mock devices of herdsman-converters'
// test/generateDefinition.test.ts:
//
//   [{"name": "a light", "model_id": "combo", "manufacturer": "vendor", "manufacturer_id": 4107,
//     "type": "Router", "meta": {"ctrlSeqeOfOper": {"1": 0}},
//     "endpoints": [{"id": 1, "profile": 260, "device": 256, "inputs": ["genOnOff"],
//                    "outputs": ["genOta"],
//                    "attributes": {"lightingColorCtrl": {"colorCapabilities": 254}}}]}]
//
// Everything but `name` and `endpoints` is optional. An attribute that isn't given is read from
// the device, and the read fails, so herdsman takes its fallback. The output is the spec with
// `expected` added: `{source, ota, exposes}`, the TypeScript source, whether the definition has
// OTA, and the exposes as bridge/devices has them (without linkquality, which zigbee2mqtt adds).
// Needs zigbee-herdsman-converters resolvable from NODE_PATH (see hc-setup.sh).
const fs = require('node:fs');
const hc = require('zigbee-herdsman-converters');
const { Zcl } = require('zigbee-herdsman');
const { parse } = require('./lib/args');
const { plain } = require('./lib/herdsman');

const USAGE = 'usage: node generate-fixture.js <spec.json> [--out <fixture.json>]';

/** A mock device as the one of herdsman-converters' tests (test/utils.ts `mockDevice`). */
function mockDevice(spec) {
  const device = {
    type: spec.type ?? 'Router',
    ieeeAddr: '0x0000000000000001',
    modelID: spec.model_id,
    manufacturerName: spec.manufacturer,
    manufacturerID: spec.manufacturer_id,
    meta: structuredClone(spec.meta ?? {}),
    customClusters: {},
    endpoints: [],
    save() {},
  };
  device.getEndpoint = (id) => device.endpoints.find((e) => e.ID === id);
  for (const e of spec.endpoints) {
    const [inputs, outputs] = [e.inputs ?? [], e.outputs ?? []];
    const attributes = e.attributes ?? {};
    device.endpoints.push({
      ID: e.id ?? 1,
      profileID: e.profile,
      deviceID: e.device,
      inputClusters: inputs.map((c) => Zcl.Utils.getCluster(c).ID),
      outputClusters: outputs.map((c) => Zcl.Utils.getCluster(c).ID),
      getInputClusters: () => inputs.map((c) => Zcl.Utils.getCluster(c)),
      getOutputClusters: () => outputs.map((c) => Zcl.Utils.getCluster(c)),
      supportsInputCluster: (c) => inputs.includes(c),
      supportsOutputCluster: (c) => outputs.includes(c),
      getClusterAttributeValue: (c, a) => attributes[c]?.[a],
      read: async () => {
        throw new Error('use-fallback');
      },
      getDevice: () => device,
      clusters: {},
      binds: [],
      configuredReportings: [],
    });
  }
  return device;
}

async function expected(spec) {
  const device = mockDevice(spec);
  const source = await hc.generateExternalDefinitionSource(device);
  const def = await hc.findByDevice(device, true);
  const exposes =
    typeof def.exposes === 'function' ? def.exposes(device, {}) : def.exposes;
  return { source, ota: Boolean(def.ota), exposes: plain(exposes) };
}

(async () => {
  const { values, positionals } = parse(
    { out: { type: 'string' } },
    USAGE,
    (p) => p.positionals.length === 1,
  );
  const specs = JSON.parse(fs.readFileSync(positionals[0], 'utf8'));
  const out = [];
  for (const spec of specs) {
    out.push({ ...spec, expected: await expected(spec) });
  }
  const text = `${JSON.stringify(out, null, 1)}\n`;
  if (values.out) fs.writeFileSync(values.out, text);
  else process.stdout.write(text);
})();
