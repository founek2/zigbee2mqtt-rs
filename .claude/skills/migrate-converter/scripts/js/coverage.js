#!/usr/bin/env node
// How many zigbee-herdsman-converters definitions have a Rhai script in devices/ (matched by
// model), and which are still missing.
//
//   node coverage.js                      summary and the vendor files with the biggest gaps
//   node coverage.js --top 30             ... with more vendor files
//   node coverage.js --vendor tuya        the missing definitions of one vendor file
//   node coverage.js --missing            every missing definition (TSV: file, model, vendor, description)
//   node coverage.js --json               everything as JSON
//   node coverage.js --devices <dir>      scripts of another directory (repeatable; default devices/)
//
// A definition counts as ported when a script's top-level `model:` is its model. A script whose
// model is a white label of a definition is listed separately (it doesn't port the definition).
// Matching is by model only: `rhaiport compare` checks that a port's exposes are identical.
// Needs zigbee-herdsman-converters resolvable from NODE_PATH (see hc-setup.sh).
const fs = require("node:fs");
const path = require("node:path");

const args = process.argv.slice(2);
const flag = (name) => args.includes(name);
const values = (name) => args.flatMap((a, i) => (a === name && args[i + 1] ? [args[i + 1]] : []));
const top = Number(values("--top")[0] ?? 15);
const vendor = values("--vendor")[0];

const repoRoot = path.resolve(__dirname, "../../../../..");
const deviceDirs = values("--devices");
if (deviceDirs.length === 0) deviceDirs.push(path.join(repoRoot, "devices"));

// herdsman-converters definitions, per device file (`tuya`, `philips`, ...)
const pkgDir = path.dirname(require.resolve("zigbee-herdsman-converters/package.json"));
const version = require(path.join(pkgDir, "package.json")).version;
const devicesDir = path.join(pkgDir, "dist", "devices");
const definitions = [];
const whiteLabelOf = new Map();
for (const file of fs.readdirSync(devicesDir).sort()) {
    if (!file.endsWith(".js") || file === "index.js") continue;
    const mod = require(path.join(devicesDir, file));
    for (const d of mod.definitions ?? mod.default ?? []) {
        const zigbeeModel = d.zigbeeModel ?? [];
        const fingerprint = (d.fingerprint ?? []).map((f) => [f.manufacturerName, f.modelID].filter(Boolean).join("/"));
        definitions.push({
            file: file.replace(/\.js$/, ""),
            model: d.model,
            vendor: d.vendor,
            description: d.description,
            zigbee: [...zigbeeModel, ...fingerprint],
            whiteLabels: (d.whiteLabel ?? []).length,
        });
        for (const w of d.whiteLabel ?? []) whiteLabelOf.set(w.model, d.model);
    }
}

// our scripts: their top-level `model:` (4 spaces into `device(#{`)
const scripts = new Map();
const walk = (dir) => {
    for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
        const full = path.join(dir, entry.name);
        if (entry.isDirectory()) walk(full);
        else if (entry.name.endsWith(".rhai")) {
            const text = fs.readFileSync(full, "utf8");
            for (const m of text.matchAll(/^ {4}model:\s*"([^"]+)"/gm)) {
                scripts.set(m[1], path.relative(repoRoot, full));
            }
        }
    }
};
for (const dir of deviceDirs) walk(dir);

const models = new Set(definitions.map((d) => d.model));
const ported = definitions.filter((d) => scripts.has(d.model));
const missing = definitions.filter((d) => !scripts.has(d.model));
const extraScripts = [...scripts.keys()].filter((m) => !models.has(m));
const whiteLabelScripts = extraScripts
    .filter((m) => whiteLabelOf.has(m))
    .map((m) => ({ model: m, whiteLabelOf: whiteLabelOf.get(m), script: scripts.get(m) }));
const unknownScripts = extraScripts
    .filter((m) => !whiteLabelOf.has(m))
    .map((m) => ({ model: m, script: scripts.get(m) }));

const byFile = new Map();
for (const d of definitions) {
    const f = byFile.get(d.file) ?? { file: d.file, ported: 0, total: 0 };
    f.total += 1;
    if (scripts.has(d.model)) f.ported += 1;
    byFile.set(d.file, f);
}
const files = [...byFile.values()];

// Exits by returning, so a piped stdout is flushed completely.
function report() {
    if (flag("--json")) {
        console.log(
            JSON.stringify(
                {
                    version,
                    definitions: definitions.length,
                    ported: ported.length,
                    missing: missing.map(({ file, model, vendor, description, zigbee }) => ({ file, model, vendor, description, zigbee })),
                    files,
                    whiteLabelScripts,
                    unknownScripts,
                },
                null,
                1,
            ),
        );
        return;
    }

    if (flag("--missing")) {
        for (const d of missing) console.log([d.file, d.model, d.vendor, d.description].join("\t"));
        return;
    }

    if (vendor) {
        const own = definitions.filter((d) => d.file === vendor);
        if (own.length === 0) {
            console.error(`no vendor file '${vendor}' in herdsman-converters ${version} (dist/devices/<file>.js)`);
            process.exitCode = 2;
            return;
        }
        const todo = own.filter((d) => !scripts.has(d.model));
        console.log(`${vendor}: ${own.length - todo.length}/${own.length} ported, ${todo.length} missing`);
        for (const d of todo) {
            const zigbee = d.zigbee.length ? `  [${d.zigbee.slice(0, 4).join(", ")}${d.zigbee.length > 4 ? ", ..." : ""}]` : "";
            console.log(`  ${d.model}  (${d.vendor}) ${d.description}${zigbee}`);
        }
        return;
    }

    const pct = (n) => `${((100 * n) / definitions.length).toFixed(1)}%`;
    console.log(`zigbee-herdsman-converters ${version}: ${definitions.length} definitions in ${files.length} vendor files`);
    console.log(`  ported:     ${ported.length} (${pct(ported.length)})`);
    console.log(`  not ported: ${missing.length} (${pct(missing.length)})`);
    console.log(
        `  vendor files: ${files.filter((f) => f.ported === f.total).length} complete, ` +
            `${files.filter((f) => f.ported > 0 && f.ported < f.total).length} partial, ` +
            `${files.filter((f) => f.ported === 0).length} untouched`,
    );
    console.log(`our scripts: ${scripts.size} (${whiteLabelScripts.length} white labels with their own script, ${unknownScripts.length} unknown to herdsman-converters)`);
    for (const s of unknownScripts) console.log(`  unknown: ${s.model} (${s.script})`);
    console.log(`\nbiggest gaps (vendor file: ported/total, missing):`);
    for (const f of files.sort((a, b) => b.total - b.ported - (a.total - a.ported)).slice(0, top)) {
        if (f.ported === f.total) break;
        console.log(`  ${f.file.padEnd(24)} ${String(f.ported).padStart(4)}/${String(f.total).padEnd(4)} ${f.total - f.ported}`);
    }
}

report();
