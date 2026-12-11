'use strict';
// Names of converters (`fz.on_off`, `tuya.fz.datapoints`, `lumi.fromZigbee.lumi_basic`) and
// value converters (`tuya.valueConverter.*` by identity), so the dump refers to them as
// rhaiport's tables do; a converter without a name is dumped with its source (`LOCAL:{..}`).
const { distFiles, requireDist } = require('../herdsman');
const { fz, tuya, tz } = require('./libs');

const valueConverterNames = new Map();
const converterNames = new Map();

/** The value converters named by identity: the objects of `tuya.valueConverter`. */
function collectValueConverters() {
  for (const [k, v] of Object.entries(tuya.valueConverter)) {
    if (v && typeof v === 'object') valueConverterNames.set(v, k);
  }
}

/** herdsman's converter tables, then the converter objects of the vendor libraries. */
function collectConverters() {
  const tables = [
    [fz, 'fz.'],
    [tz, 'tz.'],
    [tuya.fz, 'tuya.fz.'],
    [tuya.tz, 'tuya.tz.'],
  ];
  for (const [mod, prefix] of tables) {
    for (const [k, v] of Object.entries(mod)) {
      if (v && typeof v === 'object' && !converterNames.has(v)) {
        converterNames.set(v, prefix + k);
      }
    }
  }
  for (const f of distFiles('lib')) {
    let mod;
    try {
      mod = requireDist(`lib/${f}`);
    } catch {
      continue;
    }
    const lib = f.replace(/\.js$/, '');
    for (const [k, v] of Object.entries(mod)) {
      if (!v || typeof v !== 'object' || Array.isArray(v)) continue;
      for (const [ck, c] of Object.entries(v)) {
        if (isConverter(c) && !converterNames.has(c)) {
          converterNames.set(c, `${lib}.${k}.${ck}`);
        }
      }
    }
  }
}

function isConverter(c) {
  return (
    c && typeof c === 'object' && (c.convert || c.convertSet || c.convertGet)
  );
}

/** A converter's name, `LOCAL:<json>` for one local to a device file, else `UNKNOWN`. */
function converterName(c) {
  const name = converterNames.get(c);
  if (name) return name;
  if (!c || !(c.cluster || c.key)) return 'UNKNOWN';
  const src =
    String(c.convert || c.convertSet || '') +
    (c.convertGet ? '\nGET ' + String(c.convertGet) : '');
  return (
    'LOCAL:' +
    JSON.stringify({ cluster: c.cluster, type: c.type, key: c.key, src })
  );
}

module.exports = {
  collectConverters,
  collectValueConverters,
  converterName,
  valueConverterNames,
};
