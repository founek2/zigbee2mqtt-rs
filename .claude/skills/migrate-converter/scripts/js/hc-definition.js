#!/usr/bin/env node
'use strict';
// Prints a zigbee-herdsman-converters definition the way zigbee2mqtt publishes it in
// `bridge/devices` (exposes incl. linkquality, options), plus what is needed to port it.
//
//   node hc-definition.js <model> [--model-id <zigbee modelID>] [--manufacturer <name>]
//                         [--app-version <n>] [--sw-build-id <version>] [--dummy]
//
// <model> is the zigbee2mqtt model ("SNZB-02LD") or a white label model ("HG08007"). --dummy
// computes function exposes for zigbee2mqtt's dummy device (`{isDummyDevice: true}`, as in
// `bridge/definitions`) instead of a device built from the other options.
// Needs zigbee-herdsman-converters resolvable from NODE_PATH (see hc-setup.sh).
const hc = require('zigbee-herdsman-converters');
const { parse } = require('./lib/args');
const {
  findByModel,
  plain,
  sourceOf,
  stubDevice,
  version,
} = require('./lib/herdsman');

const USAGE =
  'usage: node hc-definition.js <model> [--model-id ID] [--manufacturer NAME] ' +
  '[--app-version N] [--sw-build-id VERSION] [--dummy]';
const { values: opts, positionals } = parse(
  {
    'model-id': { type: 'string' },
    manufacturer: { type: 'string' },
    'app-version': { type: 'string' },
    'sw-build-id': { type: 'string' },
    dummy: { type: 'boolean' },
  },
  USAGE,
  ({ positionals }) => positionals.length === 1,
);
const model = positionals[0];

// toZigbee converters prepareDefinition adds to every definition
const GENERIC_KEYS = new Set([
  'scene_store',
  'scene_recall',
  'scene_add',
  'scene_remove',
  'scene_remove_all',
  'scene_rename',
  'read',
  'write',
  'command',
  'reset',
  'zclcommand',
]);

// zigbee2mqtt's Device.exposes() appends LINKQUALITY
const linkquality = () =>
  new hc.Numeric('linkquality', hc.access.STATE)
    .withUnit('lqi')
    .withDescription('Link quality (signal strength)')
    .withValueMin(0)
    .withValueMax(255)
    .withCategory('diagnostic');

const found = findByModel(model);
if (!found) {
  console.error(
    `model '${model}' not found in zigbee-herdsman-converters ${version}`,
  );
  process.exit(1);
}
const { def: raw, file, whiteLabel } = found;
const def = hc.prepareDefinition(raw);
const firstFingerprint = whiteLabel?.fingerprint?.[0];
const device = stubDevice(
  opts.dummy
    ? { isDummyDevice: true }
    : {
        modelID:
          opts['model-id'] ??
          firstFingerprint?.modelID ??
          raw.zigbeeModel?.[0] ??
          raw.fingerprint?.[0]?.modelID,
        manufacturerName:
          opts.manufacturer ??
          firstFingerprint?.manufacturerName ??
          raw.fingerprint?.[0]?.manufacturerName,
        applicationVersion:
          opts['app-version'] === undefined
            ? undefined
            : Number(opts['app-version']),
        softwareBuildID: opts['sw-build-id'],
      },
);
const exposes =
  typeof def.exposes === 'function' ? def.exposes(device, {}) : def.exposes;
const wl = whiteLabel && {
  vendor: whiteLabel.vendor ?? raw.vendor,
  model: whiteLabel.model,
  description: whiteLabel.description ?? raw.description,
  fingerprint: whiteLabel.fingerprint,
};
const source = sourceOf(file);
const out = {
  herdsman_converters: version,
  source_file: source.file,
  source_url: source.url,
  model: wl?.model ?? raw.model,
  vendor: wl?.vendor ?? raw.vendor,
  description: wl?.description ?? raw.description,
  white_label_of: whiteLabel ? raw.model : undefined,
  // the base definition's matching data (a white label fingerprint may only name the
  // manufacturer)
  base_zigbee_model: whiteLabel ? raw.zigbeeModel : undefined,
  base_fingerprint: whiteLabel ? raw.fingerprint : undefined,
  zigbee_model: raw.zigbeeModel,
  fingerprint: wl?.fingerprint ?? raw.fingerprint,
  white_label: whiteLabel ? undefined : raw.whiteLabel,
  ota: def.ota ? (def.ota === true ? true : def.ota) : undefined,
  exposes_are_dynamic: typeof def.exposes === 'function',
  meta: raw.meta,
  from_zigbee_clusters: [...new Set(def.fromZigbee.map((c) => c.cluster))],
  to_zigbee_keys: [...new Set(def.toZigbee.flatMap((c) => c.key))].filter(
    (k) => !GENERIC_KEYS.has(k),
  ),
  exposes: plain([...exposes, linkquality()]),
  options: plain(def.options ?? []),
};
console.log(JSON.stringify(out, null, 2));
