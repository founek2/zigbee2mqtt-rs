'use strict';
// zigbee-herdsman-converters as NODE_PATH resolves it (scripts/hc-setup.sh): its version, its
// device files and their definitions, and a stand-in for the zigbee-herdsman device that
// functions of a definition (exposes, endpoint names) may inspect.
const fs = require('node:fs');
const { registerHooks } = require('node:module');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const pkgDir = path.dirname(
  require.resolve('zigbee-herdsman-converters/package.json'),
);
const version = require(path.join(pkgDir, 'package.json')).version;
const distDir = path.join(pkgDir, 'dist');
const devicesDir = path.join(distDir, 'devices');

/** A module of herdsman-converters' dist (`lib/tuya.js`). */
function requireDist(rel) {
  return require(path.join(distDir, rel));
}

/** The `.js` files of a dist directory, sorted. */
function distFiles(dir) {
  return fs
    .readdirSync(path.join(distDir, dir))
    .filter((f) => f.endsWith('.js') && f !== 'index.js')
    .sort();
}

/** The device files (`tuya.js`, `philips.js`, ...). */
function deviceFiles() {
  return distFiles('devices');
}

/** The definitions a loaded device file exports. */
function definitionsOf(mod) {
  const defs = mod.definitions ?? mod.default ?? [];
  return Array.isArray(defs) ? defs : [];
}

/** The definitions of a device file. */
function loadDeviceFile(file) {
  return definitionsOf(require(path.join(devicesDir, file)));
}

/** Every definition with its device file, in file order. */
function* allDefinitions() {
  for (const file of deviceFiles()) {
    for (const def of loadDeviceFile(file)) yield { file, def };
  }
}

/** The external converter in use: `{file, defs}`. */
let external;

/**
 * Takes the definitions of a zigbee2mqtt external converter (`module.exports = ..` or `export
 * default ..`, one definition or an array) instead of herdsman-converters' own: `findByModel`
 * then finds only those. What the file imports from zigbee-herdsman(-converters) is the
 * installed one. This RUNS the file: read it first.
 */
function useExternal(file) {
  const full = path.resolve(file);
  // an ES module's imports don't look into NODE_PATH
  const parentURL = pathToFileURL(path.join(pkgDir, 'package.json')).href;
  const hooks = registerHooks({
    resolve(specifier, context, next) {
      return /^zigbee-herdsman(-converters)?(\/|$)/.test(specifier)
        ? next(specifier, { ...context, parentURL })
        : next(specifier, context);
    },
  });
  let mod;
  try {
    mod = require(full);
  } finally {
    hooks.deregister();
  }
  const defs = [mod.default ?? mod].flat();
  if (!defs.length || defs.some((d) => !d?.model)) {
    throw new Error(`${file} exports no definition (one, or an array of them)`);
  }
  // `findByDevice` finds them before herdsman's own, as in zigbee2mqtt
  const { addExternalDefinition } = require('zigbee-herdsman-converters');
  for (const def of defs) addExternalDefinition({ ...def });
  external = { file, defs };
}

/** Where `findByModel` looks, for messages. */
function searched() {
  return external?.file ?? `zigbee-herdsman-converters ${version}`;
}

/**
 * The definition of a zigbee2mqtt model, or of a white label model: `{def, file, whiteLabel}`.
 * A definition's own model wins over a white label of the same name in any file
 * (SR-ZG9001K8-DIM is sunricher.ts's definition and a white label in nue_3a.ts / vesternet.ts).
 */
function findByModel(model) {
  let whiteLabelMatch;
  const definitions = external
    ? external.defs.map((def) => ({ file: external.file, def }))
    : allDefinitions();
  for (const { file, def } of definitions) {
    if (def.model === model) return { def, file, whiteLabel: undefined };
    const whiteLabel = (def.whiteLabel ?? []).find((w) => w.model === model);
    if (whiteLabel && !whiteLabelMatch) {
      whiteLabelMatch = { def, file, whiteLabel };
    }
  }
  return whiteLabelMatch;
}

/**
 * A zigbee-herdsman device with these fields (`modelID`, `manufacturerName`,
 * `applicationVersion`, `softwareBuildID`), no endpoints; zigbee2mqtt's dummy device
 * (`{isDummyDevice: true}`, as in `bridge/definitions`) as it is.
 */
/** A class named as zigbee-herdsman's, which `utils.isDevice` (the globalStore's key) checks. */
class Device {}

function stubDevice(fields) {
  if (fields.isDummyDevice) return fields;
  return Object.assign(new Device(), {
    ieeeAddr: '0x00158d0001234567',
    ...fields,
    endpoints: [],
    // zigbee-herdsman's Device always has one (`{}` for a new device)
    meta: {},
    getEndpoint: () => undefined,
    isDeviceType: () => true,
    customClusters: {},
  });
}

/**
 * The custom clusters a definition adds to a device (`device.customClusters`, which zigbee2mqtt
 * publishes in `bridge/definitions`): each `onEvent` hook of the definition and of its extends
 * runs once with a `start` event (as zigbee2mqtt does at startup), on a device whose
 * `addCustomCluster` is zigbee-herdsman's own. Timers are not started, nothing is printed, and a hook that
 * fails is skipped: only what a hook adds synchronously counts (`deviceAddCustomCluster`'s does).
 */
function customClustersOf(raw, fields) {
  const { Device } = require('zigbee-herdsman/dist/controller/model/device');
  const device = {
    ...stubDevice(fields.isDummyDevice ? {} : fields),
    _customClusters: {},
    get customClusters() {
      return this._customClusters;
    },
  };
  device.addCustomCluster = Device.prototype.addCustomCluster.bind(device);
  const hooks = [
    raw.onEvent,
    ...(raw.extend ?? []).flatMap((e) => e.onEvent ?? []),
  ];
  const event = {
    type: 'start',
    data: { device, options: {}, state: {}, deviceExposesChanged: () => {} },
  };
  // nothing a hook starts or prints may reach the batch protocol on stdout
  const timers = { setTimeout, setInterval };
  const write = process.stdout.write;
  globalThis.setTimeout = globalThis.setInterval = () => ({
    unref() {},
    ref() {},
  });
  process.stdout.write = () => true;
  try {
    for (const hook of hooks.filter((h) => typeof h === 'function')) {
      try {
        Promise.resolve(hook(event)).catch(() => {});
      } catch {
        // a hook that needs a real device
      }
    }
  } finally {
    Object.assign(globalThis, timers);
    process.stdout.write = write;
  }
  return device._customClusters;
}

/** A value as JSON has it (expose objects to plain data). */
function plain(x) {
  return JSON.parse(JSON.stringify(x));
}

/**
 * The TypeScript source of a device file (`src/devices/tuya.ts`) and its URL at this version; an
 * external converter itself.
 */
function sourceOf(file) {
  if (external) return { file, url: undefined };
  const ts = `src/devices/${file.replace(/\.js$/, '.ts')}`;
  return {
    file: ts,
    url: `https://github.com/Koenkk/zigbee-herdsman-converters/blob/v${version}/${ts}`,
  };
}

module.exports = {
  allDefinitions,
  customClustersOf,
  definitionsOf,
  deviceFiles,
  distFiles,
  devicesDir,
  findByModel,
  loadDeviceFile,
  plain,
  requireDist,
  searched,
  sourceOf,
  stubDevice,
  useExternal,
  version,
};
