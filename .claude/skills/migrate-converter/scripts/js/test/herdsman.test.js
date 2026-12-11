'use strict';
// node --test test/  (needs NODE_PATH from hc-setup.sh)
const assert = require('node:assert/strict');
const { test } = require('node:test');
const {
  definitionsOf,
  findByModel,
  sourceOf,
  stubDevice,
  version,
} = require('../lib/herdsman');

test('stubDevice keeps the dummy device as it is', () => {
  const dummy = { isDummyDevice: true };
  assert.equal(stubDevice(dummy), dummy);
});

test('stubDevice builds a device without endpoints', () => {
  const d = stubDevice({ modelID: 'TS0203', manufacturerName: '_TZ3000_x' });
  assert.equal(d.modelID, 'TS0203');
  assert.equal(d.manufacturerName, '_TZ3000_x');
  assert.equal(d.ieeeAddr, '0x00158d0001234567');
  assert.deepEqual(d.endpoints, []);
  assert.equal(d.getEndpoint(1), undefined);
  assert.equal(d.isDeviceType('Router'), true);
});

test('definitionsOf reads both export styles', () => {
  assert.deepEqual(definitionsOf({ definitions: [1] }), [1]);
  assert.deepEqual(definitionsOf({ default: [2] }), [2]);
  assert.deepEqual(definitionsOf({}), []);
});

test('findByModel finds a definition by its model', () => {
  const found = findByModel('SNZB-02LD');
  assert.equal(found.def.model, 'SNZB-02LD');
  assert.equal(found.file, 'sonoff.js');
  assert.equal(found.whiteLabel, undefined);
});

test("findByModel prefers a definition's own model over a white label", () => {
  // a definition in sunricher.ts and a white label in nue_3a.ts / vesternet.ts
  const found = findByModel('SR-ZG9001K8-DIM');
  assert.equal(found.file, 'sunricher.js');
  assert.equal(found.whiteLabel, undefined);
});

test('findByModel finds a white label', () => {
  const found = findByModel('HG08007');
  assert.equal(found.whiteLabel.model, 'HG08007');
  assert.notEqual(found.def.model, 'HG08007');
});

test('findByModel returns undefined for an unknown model', () => {
  assert.equal(findByModel('no such model'), undefined);
});

test('sourceOf points at the TypeScript of the pinned version', () => {
  assert.deepEqual(sourceOf('tuya.js'), {
    file: 'src/devices/tuya.ts',
    url: `https://github.com/Koenkk/zigbee-herdsman-converters/blob/v${version}/src/devices/tuya.ts`,
  });
});
