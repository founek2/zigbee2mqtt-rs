'use strict';
// Where each definition comes from: `origin` in docs/verified.yaml, `zigbee2mqtt`, `zha`, another
// source in words, or a list of them. Checked against herdsman-converters, so that a definition
// zigbee2mqtt doesn't have never says `zigbee2mqtt`, and one it has always does; and against the
// script's device IDs marked as ZHA's (the zha-quirks skill), so that `zha` is there exactly when
// the script has some, and none of them is herdsman's by now. A zigbee model we add ourselves (a
// definition zigbee2mqtt doesn't have, an ID from ZHA) must name the device: only common words
// or a short number match other makers' devices too, those need a fingerprint with the
// manufacturer.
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

/** A Rhai string literal's text (`"a\\u0000"` is `a` and a NUL), as the device sends it. */
function unquote(literal) {
  try {
    return JSON.parse(literal);
  } catch {
    return literal.slice(1, -1);
  }
}

const QUOTED = /"(?:[^"\\]|\\.)+"/g;
const strings = (list) => [...list.matchAll(QUOTED)].map((m) => unquote(m[0]));

/** A fingerprint's `manufacturer/modelID`, from the text of its map; undefined without both. */
function fingerprintOf(map) {
  const id = /\bmodel_id:\s*("(?:[^"\\]|\\.)+")/.exec(map)?.[1];
  const manufacturer = /\bmanufacturer_name:\s*("(?:[^"\\]|\\.)+")/.exec(map)?.[1];
  return id && manufacturer ? `${unquote(manufacturer)}/${unquote(id)}` : undefined;
}

/**
 * What a script matches: its zigbee models (lower case, as herdsman matches them) and its
 * `manufacturer/modelID` fingerprints.
 */
function matchesOf(script) {
  const zigbeeModels = [
    ...script.matchAll(/^ {4}zigbee_model:\s*\[([^\]]*)\]/gm),
  ].flatMap((m) => strings(m[1]).map((s) => s.toLowerCase()));
  const fingerprints = [...script.matchAll(/#\{([^{}]*)\}/g)].flatMap(
    ([, map]) => fingerprintOf(map) ?? [],
  );
  return { zigbeeModels, fingerprints };
}

/**
 * The device IDs a script marks as ZHA's, as the zha-quirks skill writes them: the zigbee models
 * of a `// "a", "b": from ZHA (..)` line (lower case), and the fingerprints below a
 * `// The IDs below are from ZHA (..)` line, up to the first line that isn't one.
 */
function zhaIdsOf(script) {
  const zigbeeModels = [];
  const fingerprints = [];
  let below = false;
  for (const line of script.split('\n')) {
    const inline = /^\s*\/\/\s*(".*):\s*from ZHA \(/.exec(line);
    if (inline) {
      zigbeeModels.push(...strings(inline[1]).map((s) => s.toLowerCase()));
      below = false;
    } else if (/^\s*\/\/\s*The IDs below are from ZHA \(/.test(line)) {
      below = true;
    } else if (below) {
      const map = /^\s*#\{([^{}]*)\},?\s*(?:\/\/.*)?$/.exec(line)?.[1];
      const fingerprint = map && fingerprintOf(map);
      if (fingerprint) fingerprints.push(fingerprint);
      else below = false;
    }
  }
  return { zigbeeModels, fingerprints };
}

/** The words of herdsman's device descriptions, lower case ("smart", "dimmable", "light", ..). */
function deviceWords(definitions) {
  const words = new Set();
  for (const d of definitions) {
    for (const w of (d.description ?? '').toLowerCase().split(/[^a-z]+/)) {
      if (w) words.add(w);
    }
  }
  return words;
}

/**
 * Whether a model ID says nothing of its maker: only words of device descriptions (`words`) and
 * numbers of fewer than 8 digits ("Smart Dimmable Light", "555853"), but not a part number
 * ("MC3100ZB", "929003528702") or a name of its own ("NLWO - Triple remote switch").
 */
function isGeneric(modelId, words) {
  const tokens = modelId
    .replace(/\0[\s\S]*$/, '')
    .toLowerCase()
    .split(/[\s\-_+./()]+/)
    .filter(Boolean);
  return tokens.length > 0 && tokens.every((t) => words.has(t) || /^\d{1,7}$/.test(t));
}

/** herdsman's definition a device of zigbee model `z` (lower case) gets: as sent, else without its
 * NUL padding (`getFromLookup`). */
function herdsmanByZigbeeModel(theirs, z) {
  return (
    theirs.zigbeeModels.get(z) ??
    theirs.zigbeeModels.get(z.replace(/\0[\s\S]*$/, '').trim())
  );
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
  const words = deviceWords(definitions);
  const problems = [];
  for (const [model, script] of scripts) {
    const origin = origins.get(model) ?? [];
    if (!origin.length) {
      problems.push(`${model}: no origin in docs/verified.yaml (${script})`);
      continue;
    }
    const text = fs.readFileSync(script, 'utf8');
    problems.push(...zhaProblems({ model, script, text, origin, theirs }));
    // the zigbee models we chose: all of a definition zigbee2mqtt doesn't have, the ones from ZHA
    const ours = origin.includes('zigbee2mqtt') ? zhaIdsOf(text).zigbeeModels : matchesOf(text).zigbeeModels;
    for (const z of ours.filter((z) => isGeneric(z, words))) {
      problems.push(
        `${model}: zigbee model ${JSON.stringify(z)} is only common words or a short number, other makers' devices may report it too: match it by a fingerprint with the manufacturer (${script})`,
      );
    }
    if (origin.includes('zigbee2mqtt')) {
      if (!herdsmanModels.has(model)) {
        problems.push(
          `${model}: origin zigbee2mqtt, but zigbee-herdsman-converters doesn't have it: say where it comes from (${script})`,
        );
      }
      continue;
    }
    const matches = matchesOf(text);
    const same =
      (herdsmanModels.has(model) ? model : undefined) ??
      matches.zigbeeModels.map((z) => herdsmanByZigbeeModel(theirs, z)).find((m) => m) ??
      matches.fingerprints.map((f) => theirs.fingerprints.get(f)).find((m) => m);
    if (same) {
      problems.push(
        `${model}: origin ${origin.join(', ')}, but zigbee-herdsman-converters has the device as ${same}: compare them (${script})`,
      );
    }
  }
  return problems;
}

/**
 * The problems of the device IDs a script marks as ZHA's: marked ones without `zha` in the
 * origin, `[zigbee2mqtt, zha]` with none marked, and a marked one herdsman has by now.
 */
function zhaProblems({ model, script, text, origin, theirs }) {
  const zha = zhaIdsOf(text);
  const marked = zha.zigbeeModels.length + zha.fingerprints.length > 0;
  if (marked && !origin.includes('zha')) {
    return [`${model}: the script has device IDs from ZHA, add zha to its origin (${script})`];
  }
  if (!marked && origin.includes('zha') && origin.includes('zigbee2mqtt')) {
    return [
      `${model}: origin ${origin.join(', ')}, but the script marks no device ID as ZHA's ("from ZHA" comments, the zha-quirks skill) (${script})`,
    ];
  }
  const known = [
    ...zha.zigbeeModels.map((z) => [z, herdsmanByZigbeeModel(theirs, z)]),
    ...zha.fingerprints.map((f) => [f, theirs.fingerprints.get(f)]),
  ].filter(([, m]) => m);
  return known.map(
    ([id, m]) =>
      `${model}: ${JSON.stringify(id)} is marked as from ZHA, but zigbee-herdsman-converters has it by now (as ${m}): take it from there (${script})`,
  );
}

module.exports = { checkOrigins, herdsmanMatches, isGeneric, matchesOf, readOrigins, zhaIdsOf };
