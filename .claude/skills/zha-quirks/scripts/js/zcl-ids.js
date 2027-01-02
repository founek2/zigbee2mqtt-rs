#!/usr/bin/env node
'use strict';
// zigbee-herdsman's ZCL clusters by name: `{name: {id, attributes: {name: id}}}`, to turn the
// names in herdsman-converters' definitions into the IDs ZHA's quirks use.
//
//   node zcl-ids.js > zcl.json
//
// Needs NODE_PATH from the migrate-converter skill's hc-setup.sh.
const { Clusters } = require('zigbee-herdsman/dist/zspec/zcl/definition/cluster');

const out = {};
for (const [name, cluster] of Object.entries(Clusters)) {
  const attributes = {};
  for (const [attr, def] of Object.entries(cluster.attributes ?? {})) attributes[attr] = def.ID;
  out[name] = { id: cluster.ID, attributes };
}
process.stdout.write(`${JSON.stringify(out)}\n`);
