'use strict';
// Where each definition comes from: `origin` in docs/verified.yaml, `zigbee2mqtt`, `zha`, another
// source in words, or a list of them. Checked against herdsman-converters, so that a definition
// zigbee2mqtt doesn't have never says `zigbee2mqtt`, and one it has always does.
const fs = require('node:fs');

/**
 * The origins of each model of a verified.yaml text: `zigbee2mqtt`, `zha` or a text. Each entry is
 * one line; any other throws. An entry without an origin has none (an empty list).
 */
function readOrigins(text) {
  const origins = new Map();
  for (const line of text.split('\n')) {
    const entry = /^("(?:[^"\\]|\\.)*"): \{(.*)\}\s*(?:#.*)?$/.exec(line);
    if (!entry) {
      if (!line.trim() || line.startsWith('#')) continue;
      throw new Error(`verified.yaml: not a one-line entry: ${line}`);
    }
    origins.set(JSON.parse(entry[1]), originOf(entry[2]));
  }
  return origins;
}

/** The tokens of an entry's flow map: quoted texts, bare words and the characters `:,[]`. */
function tokens(map) {
  return [...map.matchAll(/\s*("(?:[^"\\]|\\.)*"|[:,[\]]|[^:,[\]"]+)/g)].map((m) => m[1].trim());
}

/** The value of the `origin` key of an entry's flow map, as a list. */
function originOf(map) {
  const t = tokens(map);
  const value = (v) => (v.startsWith('"') ? JSON.parse(v) : v);
  for (let i = 0; i + 2 < t.length; i++) {
    if (t[i] !== 'origin' || t[i + 1] !== ':' || (i > 0 && t[i - 1] !== ',')) continue;
    if (t[i + 2] !== '[') return [value(t[i + 2])];
    const list = [];
    for (let j = i + 3; j < t.length && t[j] !== ']'; j++) {
      if (t[j] !== ',') list.push(value(t[j]));
    }
    return list;
  }
  return [];
}

const strings = (list) => [...list.matchAll(/"([^"]+)"/g)].map((m) => m[1]);

/**
 * What a script matches: its zigbee models (lower case, as herdsman matches them) and its
 * `manufacturer/modelID` fingerprints.
 */
function matchesOf(script) {
  const zigbeeModels = [
    ...script.matchAll(/^ {4}zigbee_model:\s*\[([^\]]*)\]/gm),
  ].flatMap((m) => strings(m[1]).map((s) => s.toLowerCase()));
  const fingerprints = [...script.matchAll(/#\{([^{}]*)\}/g)].flatMap(
    ([, map]) => {
      const id = /\bmodel_id:\s*"([^"]+)"/.exec(map)?.[1];
      const manufacturer = /\bmanufacturer_name:\s*"([^"]+)"/.exec(map)?.[1];
      return id && manufacturer ? [`${manufacturer}/${id}`] : [];
    },
  );
  return { zigbeeModels, fingerprints };
}

/** What herdsman's definitions match: zigbee model / fingerprint → the definition's model. */
function herdsmanMatches(definitions) {
  const zigbeeModels = new Map();
  const fingerprints = new Map();
  for (const d of definitions) {
    for (const z of d.zigbeeModel ?? []) {
      zigbeeModels.set(z.toLowerCase(), d.model);
    }
    const all = [
      ...(d.fingerprint ?? []),
      ...(d.whiteLabel ?? []).flatMap((w) => w.fingerprint ?? []),
    ];
    for (const f of all) {
      if (!f.manufacturerName) continue;
      // a white label's fingerprint may leave out the modelID
      for (const id of f.modelID ? [f.modelID] : (d.zigbeeModel ?? [])) {
        fingerprints.set(`${f.manufacturerName}/${id}`, d.model);
      }
    }
  }
  return { zigbeeModels, fingerprints };
}

/**
 * The problems, one line each: a script without an `origin`; a model herdsman-converters doesn't
 * have whose origin says `zigbee2mqtt`; one it has whose origin doesn't; and a definition marked
 * as not zigbee2mqtt's whose device herdsman has by now (under another model maybe). `scripts`
 * maps our models to their files, `herdsmanModels` are its models and white labels.
 */
function checkOrigins({ scripts, verified, herdsmanModels, definitions }) {
  const origins = readOrigins(fs.readFileSync(verified, 'utf8'));
  const theirs = herdsmanMatches(definitions);
  const problems = [];
  for (const [model, script] of scripts) {
    const origin = origins.get(model) ?? [];
    if (!origin.length) {
      problems.push(`${model}: no origin in docs/verified.yaml (${script})`);
      continue;
    }
    if (origin.includes('zigbee2mqtt')) {
      if (!herdsmanModels.has(model)) {
        problems.push(
          `${model}: origin zigbee2mqtt, but zigbee-herdsman-converters doesn't have it: say where it comes from (${script})`,
        );
      }
      continue;
    }
    const ours = matchesOf(fs.readFileSync(script, 'utf8'));
    const same =
      (herdsmanModels.has(model) ? model : undefined) ??
      ours.zigbeeModels.map((z) => theirs.zigbeeModels.get(z)).find((m) => m) ??
      ours.fingerprints.map((f) => theirs.fingerprints.get(f)).find((m) => m);
    if (same) {
      problems.push(
        `${model}: origin ${origin.join(', ')}, but zigbee-herdsman-converters has the device as ${same}: compare them (${script})`,
      );
    }
  }
  return problems;
}

module.exports = { checkOrigins, herdsmanMatches, matchesOf, readOrigins };
