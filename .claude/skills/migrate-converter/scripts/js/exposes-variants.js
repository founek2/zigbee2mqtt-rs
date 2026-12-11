#!/usr/bin/env node
'use strict';
// The exposes of a definition's own `exposes` function (not its extends') for each device, as a
// JSON list of lists (rhaiport/translate/exposes_fn.py):
//
//   node exposes-variants.js <device file> <model> '<devices JSON>'
//
// A device is `{isDummyDevice: true}` or `{modelID, manufacturerName, applicationVersion}`.
const { parse } = require('./lib/args');
const { loadDeviceFile, plain, stubDevice } = require('./lib/herdsman');

const { positionals } = parse(
  {},
  "usage: node exposes-variants.js <device file> <model> '<devices JSON>'",
  ({ positionals }) => positionals.length === 3,
);
const [file, model, devicesJson] = positionals;
const def = loadDeviceFile(file).find((d) => d.model === model);
if (!def || typeof def.exposes !== 'function') {
  console.error(`${model}: no exposes function in ${file}`);
  process.exit(1);
}
const devices = JSON.parse(devicesJson);
console.log(
  JSON.stringify(devices.map((d) => plain(def.exposes(stubDevice(d), {})))),
);
