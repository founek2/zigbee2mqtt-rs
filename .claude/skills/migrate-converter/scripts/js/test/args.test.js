'use strict';
// node --test test/
const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const path = require('node:path');
const { test } = require('node:test');

// parse() reads process.argv and exits, so it runs in a child process
const CLI = path.join(__dirname, 'fixtures', 'args-cli.js');
const run = (...args) =>
  spawnSync(process.execPath, [CLI, ...args], {
    encoding: 'utf8',
  });

test('parses options and positionals', () => {
  const r = run('m', '--top', '30', '--flag');
  assert.equal(r.status, 0);
  assert.deepEqual(JSON.parse(r.stdout), {
    values: { top: '30', flag: true },
    positionals: ['m'],
  });
});

test('fills defaults', () => {
  assert.deepEqual(JSON.parse(run().stdout).values, { top: '15' });
});

test('an unknown option prints the usage and exits 2', () => {
  const r = run('--nope');
  assert.equal(r.status, 2);
  assert.match(r.stderr, /Unknown option '--nope'/);
  assert.match(r.stderr, /usage: x/);
});

test('a failing check prints the usage and exits 2', () => {
  const r = run('a', 'b');
  assert.equal(r.status, 2);
  assert.equal(r.stderr, 'usage: x\n');
});
