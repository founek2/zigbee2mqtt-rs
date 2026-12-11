'use strict';
// zigbee-herdsman-converters as NODE_PATH resolves it (scripts/hc-setup.sh): its version, its
// device files and their definitions, and a stand-in for the zigbee-herdsman device that
// functions of a definition (exposes, endpoint names) may inspect.
const fs = require('node:fs');
const path = require('node:path');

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

/**
 * The definition of a zigbee2mqtt model, or of a white label model: `{def, file, whiteLabel}`.
 * A definition's own model wins over a white label of the same name in any file
 * (SR-ZG9001K8-DIM is sunricher.ts's definition and a white label in nue_3a.ts / vesternet.ts).
 */
function findByModel(model) {
  let whiteLabelMatch;
  for (const { file, def } of allDefinitions()) {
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
function stubDevice(fields) {
  if (fields.isDummyDevice) return fields;
  return {
    ieeeAddr: '0x00158d0001234567',
    ...fields,
    endpoints: [],
    getEndpoint: () => undefined,
    isDeviceType: () => true,
    customClusters: {},
  };
}

/** A value as JSON has it (expose objects to plain data). */
function plain(x) {
  return JSON.parse(JSON.stringify(x));
}

/** The TypeScript source of a device file (`src/devices/tuya.ts`) and its URL at this version. */
function sourceOf(file) {
  const ts = `src/devices/${file.replace(/\.js$/, '.ts')}`;
  return {
    file: ts,
    url: `https://github.com/Koenkk/zigbee-herdsman-converters/blob/v${version}/${ts}`,
  };
}

module.exports = {
  allDefinitions,
  definitionsOf,
  deviceFiles,
  distFiles,
  devicesDir,
  findByModel,
  loadDeviceFile,
  plain,
  requireDist,
  sourceOf,
  stubDevice,
  version,
};
