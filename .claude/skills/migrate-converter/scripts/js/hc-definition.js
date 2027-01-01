#!/usr/bin/env node
'use strict';
// Prints a zigbee-herdsman-converters definition the way zigbee2mqtt publishes it in
// `bridge/devices` (exposes incl. linkquality, options) and its custom clusters as
// `bridge/definitions` has them, plus what is needed to port it (and to compare a port: the
// fromZigbee `(cluster, type)` pairs and the toZigbee keys).
//
//   node hc-definition.js <model> [--model-id <zigbee modelID>] [--manufacturer <name>]
//                         [--app-version <n>] [--sw-build-id <version>] [--dummy]
//                         [--external <file.js>]
//   node hc-definition.js --batch [--external <file.js>]
//
// --batch loads herdsman-converters once, then reads one request per stdin line, a JSON array
// of the arguments above (`["SNZB-02LD", "--manufacturer", "eWeLink"]`), and prints one JSON
// line per request: the definition, or `{"error": ..}`.
//
// <model> is the zigbee2mqtt model ("SNZB-02LD") or a white label model ("HG08007"). --dummy
// computes function exposes for zigbee2mqtt's dummy device (`{isDummyDevice: true}`, as in
// `bridge/definitions`) instead of a device built from the other options.
// --external takes the definition from a zigbee2mqtt external converter instead, for a device
// zigbee2mqtt doesn't have. It runs the file: read it first.
// Needs zigbee-herdsman-converters resolvable from NODE_PATH (see hc-setup.sh).

// only the result goes to stdout, not what a definition's file prints
console.log = console.info = console.debug = console.error;
const hc = require('zigbee-herdsman-converters');
const { parse } = require('./lib/args');
const {
  customClustersOf,
  findByModel,
  plain,
  searched,
  sourceOf,
  stubDevice,
  useExternal,
  version,
} = require('./lib/herdsman');

const USAGE =
  'usage: node hc-definition.js <model> [--model-id ID] [--manufacturer NAME] ' +
  '[--app-version N] [--sw-build-id VERSION] [--dummy] [--external FILE] | ' +
  '--batch [--external FILE]';
const OPTIONS = {
  'model-id': { type: 'string' },
  manufacturer: { type: 'string' },
  'app-version': { type: 'string' },
  'sw-build-id': { type: 'string' },
  dummy: { type: 'boolean' },
};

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

/** A converter's `convert` with an empty body (`fz.ignore_*`, `m.ignoreClusterReport`). */
const doesNothing = (convert) =>
  /^[^{]*=>\s*\{\s*\}$|^[^{]*\{\s*\}$/.test(String(convert));

/** The definition of `model` for the device `opts` describes (see the usage). */
function describe(model, opts) {
  const found = findByModel(model);
  if (!found) {
    throw new Error(`model '${model}' not found in ${searched()}`);
  }
  const { def: raw, file, whiteLabel } = found;
  const def = hc.prepareDefinition(raw);
  const firstFingerprint = whiteLabel?.fingerprint?.[0];
  const fields = opts.dummy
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
      };
  const device = stubDevice(fields);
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
    version: def.version,
    exposes_are_dynamic: typeof def.exposes === 'function',
    meta: raw.meta,
    from_zigbee_clusters: [...new Set(def.fromZigbee.map((c) => c.cluster))],
    // a converter without keys takes any key (zigbee2mqtt's publish.ts): Tuya's datapoints
    // converter, whose keys are the datapoints of `meta.tuyaDatapoints` it can write (a
    // converter with `to`; the others throw "No datapoint defined")
    to_zigbee_keys: [
      ...new Set(
        def.toZigbee.flatMap(
          (c) =>
            c.key ??
            (def.meta?.tuyaDatapoints ?? [])
              .filter((dp) => dp[1] && dp[2]?.to)
              .map((dp) => dp[1]),
        ),
      ),
    ].filter((k) => !GENERIC_KEYS.has(k)),
    // the (cluster, message type) pairs the fromZigbee converters take
    // (`fz.ignore_*` and `ignoreClusterReport`, whose convert does nothing, left out)
    from_zigbee: def.fromZigbee
      .filter((c) => !doesNothing(c.convert))
      .flatMap((c) => [c.type].flat().map((t) => [String(c.cluster), t])),
    // those of the converters that do nothing: a port may keep them (as a no-op closure)
    from_zigbee_ignored: def.fromZigbee
      .filter((c) => doesNothing(c.convert))
      .flatMap((c) => [c.type].flat().map((t) => [String(c.cluster), t])),
    // as zigbee2mqtt publishes them in `bridge/definitions`
    custom_clusters: plain(customClustersOf(raw, fields)),
    exposes: plain([...exposes, linkquality()]),
    options: plain(def.options ?? []),
  };
  return out;
}

const EXTERNAL = { external: { type: 'string' } };

/** `--external`, when given; a file that doesn't load ends the run. */
function takeExternal(file) {
  if (file === undefined) return;
  try {
    useExternal(file);
  } catch (e) {
    console.error(`${file}: ${e.message}`);
    process.exit(1);
  }
}

if (process.argv.includes('--batch')) {
  const { parseArgs } = require('node:util');
  const { values } = parse(
    { batch: { type: 'boolean' }, ...EXTERNAL },
    USAGE,
    ({ positionals }) => positionals.length === 0,
  );
  takeExternal(values.external);
  const lines = require('node:readline').createInterface({
    input: process.stdin,
  });
  lines.on('line', (line) => {
    let answer;
    try {
      const { values, positionals } = parseArgs({
        args: JSON.parse(line),
        options: OPTIONS,
        allowPositionals: true,
      });
      if (positionals.length !== 1) throw new Error(USAGE);
      answer = describe(positionals[0], values);
    } catch (e) {
      answer = { error: e.message };
    }
    process.stdout.write(`${JSON.stringify(answer)}\n`);
  });
} else {
  const { values, positionals } = parse(
    { ...OPTIONS, ...EXTERNAL },
    USAGE,
    ({ positionals }) => positionals.length === 1,
  );
  takeExternal(values.external);
  try {
    const definition = describe(positionals[0], values);
    process.stdout.write(`${JSON.stringify(definition, null, 2)}\n`);
  } catch (e) {
    console.error(e.message);
    process.exit(1);
  }
}
