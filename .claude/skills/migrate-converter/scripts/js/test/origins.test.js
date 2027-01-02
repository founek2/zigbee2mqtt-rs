'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test } = require('node:test');
const { checkOrigins, readOrigins } = require('../lib/origins');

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

test('every definition needs an origin, zigbee2mqtt only where herdsman has it', () => {
  const other = { model: 'OTHER', zigbeeModel: ['other'] };
  assert.match(
    problems({ script: SCRIPT, origin: undefined, theirs: other })[0],
    /^OURS: no origin/,
  );
  for (const origin of ['zigbee2mqtt', '[zigbee2mqtt, zha]']) {
    assert.match(
      problems({ script: SCRIPT, origin, theirs: other })[0],
      /^OURS: origin zigbee2mqtt, but zigbee-herdsman-converters doesn't have it/,
    );
    assert.deepEqual(problems({ script: SCRIPT, origin, theirs: { model: 'OURS' } }), []);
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
