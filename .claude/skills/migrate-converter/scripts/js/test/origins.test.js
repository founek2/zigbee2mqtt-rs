'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test } = require('node:test');
const { checkOrigins, isGeneric, readOrigins, zhaIdsOf } = require('../lib/origins');

test('readOrigins reads one origin or a list of them', () => {
  const origins = readOrigins(
    [
      '# a comment',
      '"A": {date: 2026-12-20}',
      '"B \\"x\\"": {date: 2026-12-20, origin: "a file, b.js"}',
      '"C": {date: 2026-12-20, verified: "paired, origin: unknown", origin: zigbee2mqtt}',
      '"D": {date: 2026-12-20, origin: [zigbee2mqtt, zha]}  # a comment',
      '"E": {origin: [zha, "a, b"], date: 2026-12-20}',
      '',
    ].join('\n'),
  );
  assert.deepEqual(Object.fromEntries(origins), {
    A: [],
    'B "x"': ['a file, b.js'],
    C: ['zigbee2mqtt'],
    D: ['zigbee2mqtt', 'zha'],
    E: ['zha', 'a, b'],
  });
  assert.throws(() => readOrigins('"A":\n  origin: "x"\n'), /one-line/);
});

/** The problems of one script of model `OURS`, against a herdsman with one definition. */
function problems({ script, origin, theirs }) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'origins-'));
  try {
    const file = path.join(dir, 'ours.rhai');
    const verified = path.join(dir, 'verified.yaml');
    fs.writeFileSync(file, script);
    fs.writeFileSync(
      verified,
      `"OURS": {date: 2026-12-20${origin ? `, origin: ${origin}` : ''}}\n`,
    );
    return checkOrigins({
      scripts: new Map([['OURS', file]]),
      verified,
      herdsmanModels: new Set([theirs.model]),
      definitions: [theirs],
    });
  } finally {
    fs.rmSync(dir, { recursive: true });
  }
}

const SCRIPT =
  'device(#{\n    zigbee_model: ["Acme.1"],\n' +
  '    fingerprint: [#{ model_id: "TS0601", manufacturer_name: "_TZE200_a" }],\n});\n';

const ZHA_SCRIPT =
  'device(#{\n' +
  '    // "Acme.2", "acme\\u0000": from ZHA (zhaquirks/acme/x.py, zha-quirks 2.6.0), not in zigbee2mqtt.\n' +
  '    zigbee_model: ["Acme.1", "Acme.2", "acme\\u0000"],\n' +
  '    fingerprint: [\n' +
  '        #{ model_id: "TS0601", manufacturer_name: "_TZE200_a" },\n' +
  '        // The IDs below are from ZHA (zhaquirks/acme/x.py, zha-quirks 2.6.0), not in zigbee2mqtt.\n' +
  '        #{ model_id: "TS0601", manufacturer_name: "_TZE200_b" },\n' +
  '        #{ model_id: "b\\u0000", manufacturer_name: "_TYST11_b" },  // reported\n' +
  '    ],\n' +
  '    white_label: [#{ model_id: "TS0601", manufacturer_name: "_TZE200_c" }],\n' +
  '});\n';

test('every definition needs an origin, zigbee2mqtt only where herdsman has it', () => {
  const other = { model: 'OTHER', zigbeeModel: ['other'] };
  assert.match(
    problems({ script: SCRIPT, origin: undefined, theirs: other })[0],
    /^OURS: no origin/,
  );
  for (const [script, origin] of [
    [SCRIPT, 'zigbee2mqtt'],
    [ZHA_SCRIPT, '[zigbee2mqtt, zha]'],
  ]) {
    assert.match(
      problems({ script, origin, theirs: other })[0],
      /^OURS: origin zigbee2mqtt, but zigbee-herdsman-converters doesn't have it/,
    );
    assert.deepEqual(problems({ script, origin, theirs: { model: 'OURS' } }), []);
  }
  for (const origin of ['"x"', 'zha', '[zha, "x"]']) {
    assert.deepEqual(problems({ script: SCRIPT, origin, theirs: other }), []);
  }
});

test('an origin other than zigbee2mqtt is refused once herdsman has the model or the device', () => {
  const has = [
    { model: 'OURS' },
    { model: 'NEW', zigbeeModel: ['ACME.1'] },
    {
      model: 'NEW',
      fingerprint: [{ modelID: 'TS0601', manufacturerName: '_TZE200_a' }],
    },
    {
      model: 'NEW',
      zigbeeModel: ['TS0601'],
      whiteLabel: [
        { model: 'W', fingerprint: [{ manufacturerName: '_TZE200_a' }] },
      ],
    },
  ];
  for (const theirs of has) {
    assert.match(
      problems({ script: SCRIPT, origin: 'zha', theirs })[0],
      new RegExp(`origin zha, but zigbee-herdsman-converters has the device as ${theirs.model}:`),
    );
  }
});

test('zhaIdsOf reads the IDs the "from ZHA" comments mark, NULs unescaped', () => {
  assert.deepEqual(zhaIdsOf(ZHA_SCRIPT), {
    zigbeeModels: ['acme.2', 'acme\u0000'],
    fingerprints: ['_TZE200_b/TS0601', '_TYST11_b/b\u0000'],
  });
  assert.deepEqual(zhaIdsOf(SCRIPT), { zigbeeModels: [], fingerprints: [] });
});

test('zha is in the origin exactly when the script marks IDs from ZHA', () => {
  const ours = { model: 'OURS' };
  assert.deepEqual(problems({ script: ZHA_SCRIPT, origin: '[zigbee2mqtt, zha]', theirs: ours }), []);
  assert.match(
    problems({ script: ZHA_SCRIPT, origin: 'zigbee2mqtt', theirs: ours })[0],
    /^OURS: the script has device IDs from ZHA, add zha to its origin/,
  );
  assert.match(
    problems({ script: SCRIPT, origin: '[zigbee2mqtt, zha]', theirs: ours })[0],
    /^OURS: origin zigbee2mqtt, zha, but the script marks no device ID as ZHA's/,
  );
  // a definition zigbee2mqtt doesn't have, taken whole from ZHA, needs no marks
  assert.deepEqual(problems({ script: SCRIPT, origin: 'zha', theirs: { model: 'OTHER' } }), []);
});

test('an ID marked as from ZHA is refused once herdsman has it', () => {
  const has = [
    [{ model: 'OURS', zigbeeModel: ['Acme.1', 'ACME.2'] }, '"acme.2"'],
    // herdsman's lookup drops the NUL padding the device sends
    [{ model: 'NEW', zigbeeModel: ['acme'] }, '"acme\\\\u0000"'],
    [{ model: 'NEW', fingerprint: [{ modelID: 'b\u0000', manufacturerName: '_TYST11_b' }] }, '"_TYST11_b/b\\\\u0000"'],
  ];
  for (const [theirs, id] of has) {
    const found = problems({ script: ZHA_SCRIPT, origin: '[zigbee2mqtt, zha]', theirs }).filter(
      (p) => p.includes('marked as from ZHA'),
    );
    assert.equal(found.length, 1, JSON.stringify(found));
    assert.match(found[0], new RegExp(`^OURS: ${id} is marked as from ZHA, but zigbee-herdsman-converters has it by now \\(as ${theirs.model}\\)`));
  }
});

test('a model ID of only description words or a short number is generic', () => {
  const words = new Set(['smart', 'dimmable', 'light', 'remote', 'switch', 'triple']);
  for (const id of ['Smart Dimmable Light', 'smart-light', '555853', 'Light\u0000\u0000']) {
    assert.ok(isGeneric(id, words), id);
  }
  for (const id of ['MC3100ZB', '929003528702', ' NLWO - Triple remote switch', 'Smart+ AC05347', 'wdxldoj', '']) {
    assert.ok(!isGeneric(id, words), id);
  }
});

test('a zigbee model we chose must name the device, else a fingerprint with the manufacturer', () => {
  const theirs = { model: 'OTHER', description: 'Smart dimmable light', zigbeeModel: ['other'] };
  const generic = 'device(#{\n    zigbee_model: ["Smart Dimmable Light"],\n});\n';
  assert.match(
    problems({ script: generic, origin: 'zha', theirs })[0],
    /^OURS: zigbee model "smart dimmable light" is only common words or a short number/,
  );
  const fingerprinted =
    'device(#{\n    fingerprint: [#{ model_id: "Smart Dimmable Light", manufacturer_name: "BEGA" }],\n});\n';
  assert.deepEqual(problems({ script: fingerprinted, origin: 'zha', theirs }), []);
  // in a port of zigbee2mqtt's definition, only the IDs marked from ZHA are ours
  const marked =
    'device(#{\n    // "Light": from ZHA (zhaquirks/x.py, zha-quirks 2.6.0), not in zigbee2mqtt.\n' +
    '    zigbee_model: ["Dimmable", "Light"],\n});\n';
  const found = problems({ script: marked, origin: '[zigbee2mqtt, zha]', theirs: { ...theirs, model: 'OURS' } });
  assert.deepEqual(found.map((p) => /zigbee model "(\w+)"/.exec(p)?.[1]), ['light']);
});
