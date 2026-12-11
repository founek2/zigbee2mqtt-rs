#!/usr/bin/env node
'use strict';
// Dumps herdsman's definitions with recorded extend calls, converter names and configure
// sources, plus kind (light / switch / ... by the exposes) and dp (built on Tuya datapoints),
// for rhaiport (scripts/rhaiport/README.md):
//
//   node dump.js > tuya_defs.json                    the definitions of devices/tuya.js
//   DUMP_FILES=all node dump.js > all_defs.json      every device file
//
// Needs NODE_PATH from hc-setup.sh.
const { deviceFiles } = require('./lib/herdsman');
const { dumpDefinition } = require('./lib/dump/definition');
const { modernExtend, tuya } = require('./lib/dump/libs');
const { loadRecorded } = require('./lib/dump/local');
const names = require('./lib/dump/names');
const { wrapAll, wrapVendorLibraries } = require('./lib/dump/record');

// the order matters: value converters are named by identity before their factories are wrapped
wrapAll(tuya.modernExtend, 'tuya.');
wrapAll(modernExtend, 'm.');
names.collectValueConverters();
wrapAll(tuya.valueConverterBasic, 'basic.');
wrapAll(tuya.valueConverter, '');
names.collectConverters();
wrapVendorLibraries();

const files = process.env.DUMP_FILES === 'all' ? deviceFiles() : ['tuya.js'];
const out = [];
for (const file of files) {
  let defs;
  try {
    defs = loadRecorded(file);
  } catch {
    continue;
  }
  for (const d of defs) out.push(dumpDefinition(file, d));
}
console.log(JSON.stringify(out));
