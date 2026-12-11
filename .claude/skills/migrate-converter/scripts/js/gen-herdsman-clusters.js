#!/usr/bin/env node
// Regenerates crates/protocol/src/zcl/herdsman_clusters.json: zigbee-herdsman's `Zcl.Clusters` and the
// names of herdsman-converters' `ACTIONS`, the data zigbee2mqtt publishes as `bridge/definitions`.
// zigbee2mqtt-rs builds its cluster / attribute name table from it.
//
//   export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"
//   node .claude/skills/migrate-converter/scripts/js/gen-herdsman-clusters.js
const fs = require("node:fs");
const path = require("node:path");
const {Zcl} = require("zigbee-herdsman");
const zhc = require("zigbee-herdsman-converters");
const out = path.join(__dirname, "../../../../../crates/protocol/src/zcl/herdsman_clusters.json");
fs.writeFileSync(out, JSON.stringify({clusters: Zcl.Clusters, actions: Object.keys(zhc.ACTIONS ?? {})}));
const v = (p) => require(`${p}/package.json`).version;
console.error(`${out}: zigbee-herdsman ${v("zigbee-herdsman")}, zigbee-herdsman-converters ${v("zigbee-herdsman-converters")}`);
