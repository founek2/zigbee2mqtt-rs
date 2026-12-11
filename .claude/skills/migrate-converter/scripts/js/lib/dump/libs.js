'use strict';
// The herdsman-converters modules the dump records and names things by.
const { requireDist } = require('../herdsman');

module.exports = {
  tuya: requireDist('lib/tuya.js'),
  modernExtend: requireDist('lib/modernExtend.js'),
  fz: requireDist('converters/fromZigbee.js'),
  tz: requireDist('converters/toZigbee.js'),
};
