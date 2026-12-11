#!/usr/bin/env node
'use strict';
// Prints {name: preset JSON} for herdsman's expose presets taking no argument (rhaiport's
// sources.expose_presets): `node presets.js switch_ battery ...` (a trailing `_` is dropped from
// the preset's name: `switch_` is `presets.switch`). Unknown names are left out.
const { plain, requireDist } = require('./lib/herdsman');

const { presets } = requireDist('lib/exposes.js');
const out = {};
for (const name of process.argv.slice(2)) {
  try {
    const preset = presets[name.replace(/_$/, '')];
    if (preset) out[name] = plain(preset());
  } catch {
    // a preset that needs arguments
  }
}
// the one preset rhaiport uses with an argument
try {
  out['power_outage_count(false)'] = plain(presets.power_outage_count(false));
  out.power_outage_count = plain(presets.power_outage_count());
} catch {
  // not in this version
}
console.log(JSON.stringify(out));
