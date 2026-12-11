'use strict';
// A command line for test/args.test.js: prints what lib/args.js parsed.
const { parse } = require('../../lib/args');

const r = parse(
  { top: { type: 'string', default: '15' }, flag: { type: 'boolean' } },
  'usage: x',
  ({ positionals }) => positionals.length <= 1,
);
console.log(JSON.stringify({ values: r.values, positionals: r.positionals }));
