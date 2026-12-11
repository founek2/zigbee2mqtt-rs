'use strict';
// The command line of a helper: node's parseArgs, strict, with the usage on a mistake.
const { parseArgs } = require('node:util');

/**
 * `{values, positionals}` of process.argv for `options` (parseArgs' form); an unknown option, a
 * missing value or a check failing (`check(parsed)` returns false) prints `usage` and exits 2.
 */
function parse(options, usage, check = () => true) {
  let parsed;
  try {
    parsed = parseArgs({
      args: process.argv.slice(2),
      options,
      allowPositionals: true,
    });
  } catch (e) {
    fail(`${e.message}\n${usage}`);
  }
  if (!check(parsed)) fail(usage);
  return parsed;
}

function fail(message) {
  console.error(message);
  process.exit(2);
}

module.exports = { parse };
