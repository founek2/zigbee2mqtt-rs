'use strict';
// Extends a device file defines for itself (`const lockExtend = (meta = {}, ..) => ({..})` in
// yale.js): their call sites are rewritten to go through wrapAll, named `<file>.<function>`
// (`yale.lockExtend`), so they record their arguments like the exported ones; the members of an
// object of extends are `<file>.<object>.<member>` (`heiman.heimanExtend.radarDelayTime`).
const fs = require('node:fs');
const Module = require('node:module');
const path = require('node:path');
const { definitionsOf, devicesDir } = require('../herdsman');
const { wrapAll } = require('./record');

// what the rewritten call sites call
global.__dumpLocalExtend = (prefix, k, f) => {
  const o = { [k]: f };
  wrapAll(o, prefix);
  return o[k];
};

/** The definitions of a device file, its local extends recording their calls. */
function loadRecorded(file) {
  const full = path.join(devicesDir, file);
  const src = fs.readFileSync(full, 'utf8');
  const locals = [...src.matchAll(/^(?:const|function) (\w*Extend)\b/gm)].map(
    (m) => m[1],
  );
  if (!locals.length) return definitionsOf(require(full));
  const prefix = file.replace(/\.js$/, '') + '.';
  let out = src;
  for (const k of locals) {
    out = out.replace(
      new RegExp(`(?<![\\w.$])(?<!function\\s+)${k}\\(`, 'g'),
      `__dumpLocalExtend(${JSON.stringify(prefix)}, ${JSON.stringify(k)}, ${k})(`,
    );
    out = out.replace(
      new RegExp(`(?<![\\w.$])${k}\\.(\\w+)\\(`, 'g'),
      (_, f) =>
        `__dumpLocalExtend(${JSON.stringify(prefix + k + '.')}, ${JSON.stringify(f)}, ${k}.${f})(`,
    );
  }
  const mod = new Module(full, module);
  mod.filename = full;
  mod.paths = Module._nodeModulePaths(path.dirname(full));
  mod._compile(out, full);
  return definitionsOf(mod.exports);
}

module.exports = { loadRecorded };
