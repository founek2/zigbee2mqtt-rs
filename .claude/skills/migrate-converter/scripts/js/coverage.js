#!/usr/bin/env node
'use strict';
// How many zigbee-herdsman-converters definitions have a Rhai script in crates/devices/definitions/ (matched by
// model), and which are still missing.
//
//   node coverage.js                      summary and the vendor files with the biggest gaps
//   node coverage.js --top 30             ... with more vendor files
//   node coverage.js --vendor tuya        the missing definitions of one vendor file
//   node coverage.js --missing            every missing definition (TSV: file, model, vendor, description)
//   node coverage.js --json               everything as JSON
//   node coverage.js --check              whether the `origin` of each definition in docs/verified.yaml
//                                          says zigbee2mqtt exactly where herdsman has it, and zha exactly
//                                          where the script marks device IDs as ZHA's, none of them
//                                          herdsman's by now, and no zigbee model we chose is only common
//                                          words or a short number (exit code 1 if not)
//   node coverage.js --snapshot           herdsman-converters' models by vendor file as JSON, which
//                                          ci/docs-data.sh counts the documentation's coverage and the
//                                          README's badge from (needs only herdsman, not the repository)
//   node coverage.js --devices <dir>      scripts of another directory (repeatable; default crates/devices/definitions/)
//
// A definition counts as ported when a script's top-level `model:` is its model. A script whose
// model is a white label of a definition is listed separately (it doesn't port the definition).
// Matching is by model only: `rhaiport compare` checks that a port's exposes are identical.
// Needs zigbee-herdsman-converters resolvable from NODE_PATH (see hc-setup.sh).
const fs = require('node:fs');
const path = require('node:path');
const { parse } = require('./lib/args');
const { allDefinitions, version } = require('./lib/herdsman');
const { checkOrigins } = require('./lib/origins');
const repo = require('./lib/repo');

const { values: opts } = parse(
  {
    top: { type: 'string', default: '15' },
    vendor: { type: 'string' },
    missing: { type: 'boolean' },
    json: { type: 'boolean' },
    check: { type: 'boolean' },
    snapshot: { type: 'boolean' },
    verified: { type: 'string', default: repo.verified },
    devices: { type: 'string', multiple: true, default: [repo.devices] },
  },
  'usage: node coverage.js [--top N] [--vendor FILE] [--missing] [--json] [--check [--verified FILE]] [--snapshot] [--devices DIR]...',
);

/** herdsman-converters' definitions, and the base model of each white label model. */
function herdsmanDefinitions() {
  const definitions = [];
  const whiteLabelOf = new Map();
  for (const { file, def: d } of allDefinitions()) {
    const fingerprint = (d.fingerprint ?? []).map((f) =>
      [f.manufacturerName, f.modelID].filter(Boolean).join('/'),
    );
    definitions.push({
      file: file.replace(/\.js$/, ''),
      model: d.model,
      vendor: d.vendor,
      description: d.description,
      zigbee: [...(d.zigbeeModel ?? []), ...fingerprint],
      whiteLabels: (d.whiteLabel ?? []).length,
    });
    for (const w of d.whiteLabel ?? []) whiteLabelOf.set(w.model, d.model);
  }
  return { definitions, whiteLabelOf };
}

/** Our scripts' top-level `model:` (4 spaces into `device(#{`) → the script, from the repo root. */
function scriptModels(dirs, name = (file) => path.relative(repo.root, file)) {
  const scripts = new Map();
  const walk = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
      const full = path.join(dir, entry.name);
      if (entry.isDirectory()) walk(full);
      else if (entry.name.endsWith('.rhai')) {
        const text = fs.readFileSync(full, 'utf8');
        for (const m of text.matchAll(/^ {4}model:\s*"([^"]+)"/gm)) {
          scripts.set(m[1], name(full));
        }
      }
    }
  };
  for (const dir of dirs) walk(dir);
  return scripts;
}

function coverage() {
  const { definitions, whiteLabelOf } = herdsmanDefinitions();
  const scripts = scriptModels(opts.devices);
  const models = new Set(definitions.map((d) => d.model));
  const extraScripts = [...scripts.keys()].filter((m) => !models.has(m));
  const byFile = new Map();
  for (const d of definitions) {
    const f = byFile.get(d.file) ?? { file: d.file, ported: 0, total: 0 };
    f.total += 1;
    if (scripts.has(d.model)) f.ported += 1;
    byFile.set(d.file, f);
  }
  return {
    definitions,
    scripts,
    ported: definitions.filter((d) => scripts.has(d.model)),
    missing: definitions.filter((d) => !scripts.has(d.model)),
    files: [...byFile.values()],
    whiteLabelScripts: extraScripts
      .filter((m) => whiteLabelOf.has(m))
      .map((m) => ({
        model: m,
        whiteLabelOf: whiteLabelOf.get(m),
        script: scripts.get(m),
      })),
    unknownScripts: extraScripts
      .filter((m) => !whiteLabelOf.has(m))
      .map((m) => ({ model: m, script: scripts.get(m) })),
  };
}

function check() {
  const raw = [...allDefinitions()].map(({ def }) => def);
  const { definitions, whiteLabelOf } = herdsmanDefinitions();
  const problems = checkOrigins({
    scripts: scriptModels(opts.devices, (file) => file),
    verified: opts.verified,
    herdsmanModels: new Set([
      ...definitions.map((d) => d.model),
      ...whiteLabelOf.keys(),
    ]),
    definitions: raw,
  });
  for (const p of problems) console.error(p);
  if (problems.length) process.exitCode = 1;
  else console.log('origins: ok');
}

function printJson(c) {
  const missing = c.missing.map(
    ({ file, model, vendor, description, zigbee }) => ({
      file,
      model,
      vendor,
      description,
      zigbee,
    }),
  );
  const out = {
    version,
    definitions: c.definitions.length,
    ported: c.ported.length,
    missing,
    files: c.files,
    whiteLabelScripts: c.whiteLabelScripts,
    unknownScripts: c.unknownScripts,
  };
  console.log(JSON.stringify(out, null, 1));
}

function printVendor(c, vendor) {
  const own = c.definitions.filter((d) => d.file === vendor);
  if (own.length === 0) {
    console.error(
      `no vendor file '${vendor}' in herdsman-converters ${version} (dist/devices/<file>.js)`,
    );
    process.exitCode = 2;
    return;
  }
  const todo = own.filter((d) => !c.scripts.has(d.model));
  console.log(
    `${vendor}: ${own.length - todo.length}/${own.length} ported, ${todo.length} missing`,
  );
  for (const d of todo) {
    const zigbee = d.zigbee.length
      ? `  [${d.zigbee.slice(0, 4).join(', ')}${d.zigbee.length > 4 ? ', ...' : ''}]`
      : '';
    console.log(`  ${d.model}  (${d.vendor}) ${d.description}${zigbee}`);
  }
}

function printSummary(c, top) {
  const { definitions, files } = c;
  const pct = (n) => `${((100 * n) / definitions.length).toFixed(1)}%`;
  const count = (pred) => files.filter(pred).length;
  console.log(
    `zigbee-herdsman-converters ${version}: ${definitions.length} definitions in ${files.length} vendor files`,
  );
  console.log(`  ported:     ${c.ported.length} (${pct(c.ported.length)})`);
  console.log(`  not ported: ${c.missing.length} (${pct(c.missing.length)})`);
  console.log(
    `  vendor files: ${count((f) => f.ported === f.total)} complete, ` +
      `${count((f) => f.ported > 0 && f.ported < f.total)} partial, ` +
      `${count((f) => f.ported === 0)} untouched`,
  );
  console.log(
    `our scripts: ${c.scripts.size} (${c.whiteLabelScripts.length} white labels with their own script, ${c.unknownScripts.length} unknown to herdsman-converters)`,
  );
  for (const s of c.unknownScripts)
    console.log(`  unknown: ${s.model} (${s.script})`);
  console.log(`\nbiggest gaps (vendor file: ported/total, missing):`);
  const gaps = files.sort((a, b) => b.total - b.ported - (a.total - a.ported));
  for (const f of gaps.slice(0, top)) {
    if (f.ported === f.total) break;
    console.log(
      `  ${f.file.padEnd(24)} ${String(f.ported).padStart(4)}/${String(f.total).padEnd(4)} ${f.total - f.ported}`,
    );
  }
}

/**
 * `--snapshot`: `{version, files: {<file>: {vendor, models}}}` on stdout, a definition's model per
 * definition (in herdsman's order), the vendor of a file's first definition.
 */
function printSnapshot() {
  const files = {};
  for (const d of herdsmanDefinitions().definitions) {
    files[d.file] ??= { vendor: d.vendor, models: [] };
    files[d.file].models.push(d.model);
  }
  const sorted = Object.fromEntries(
    Object.keys(files)
      .sort()
      .map((f) => [f, files[f]]),
  );
  console.log(JSON.stringify({ version, files: sorted }, null, 1));
}

// Ends by returning (exitCode), so a piped stdout is flushed completely.
const c = opts.check || opts.snapshot ? undefined : coverage();
if (opts.snapshot) printSnapshot();
else if (opts.check) check();
else if (opts.json) printJson(c);
else if (opts.missing) {
  for (const d of c.missing)
    console.log([d.file, d.model, d.vendor, d.description].join('\t'));
} else if (opts.vendor) printVendor(c, opts.vendor);
else printSummary(c, Number(opts.top));
