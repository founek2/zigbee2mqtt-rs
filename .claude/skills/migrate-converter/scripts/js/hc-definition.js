#!/usr/bin/env node
// Prints a zigbee-herdsman-converters definition the way zigbee2mqtt publishes it in
// `bridge/devices` (exposes incl. linkquality, options), plus what is needed to port it.
//
//   node hc-definition.js <model> [--model-id <zigbee modelID>] [--manufacturer <name>] [--app-version <n>]
//                         [--sw-build-id <version>] [--dummy]
//
// --dummy computes function exposes for zigbee2mqtt's dummy device (`{isDummyDevice: true}`, as in
// `bridge/definitions`) instead of a device built from the other options.
//
// <model> is the zigbee2mqtt model ("SNZB-02LD") or a white label model ("HG08007").
// Needs zigbee-herdsman-converters resolvable from NODE_PATH (see hc-setup.sh).
const fs = require("node:fs");
const path = require("node:path");

const args = process.argv.slice(2);
const model = args[0];
const opt = (name) => {
    const i = args.indexOf(name);
    return i >= 0 ? args[i + 1] : undefined;
};
if (!model) {
    console.error("usage: node hc-definition.js <model> [--model-id ID] [--manufacturer NAME]");
    process.exit(2);
}

const pkgDir = path.dirname(require.resolve("zigbee-herdsman-converters/package.json"));
const hc = require("zigbee-herdsman-converters");
const version = require(path.join(pkgDir, "package.json")).version;
const devicesDir = path.join(pkgDir, "dist", "devices");

// A definition's own model wins over a white label of the same name in any file (SR-ZG9001K8-DIM is
// sunricher.ts's definition and a white label in nue_3a.ts / vesternet.ts).
let found;
let whiteLabelMatch;
for (const file of fs.readdirSync(devicesDir).filter((f) => f.endsWith(".js") && f !== "index.js")) {
    const mod = require(path.join(devicesDir, file));
    const defs = mod.definitions ?? mod.default ?? [];
    if (!Array.isArray(defs)) continue;
    for (const def of defs) {
        if (def.model === model && !found) found = { def, file };
        const wl = (def.whiteLabel ?? []).find((w) => w.model === model);
        if (wl && !whiteLabelMatch) whiteLabelMatch = { def, file, whiteLabel: wl };
    }
    if (found) break;
}
found = found ?? whiteLabelMatch;
if (!found) {
    console.error(`model '${model}' not found in zigbee-herdsman-converters ${version}`);
    process.exit(1);
}

const { def: raw, file, whiteLabel } = found;
const def = hc.prepareDefinition(raw);
// a stand-in for the zigbee-herdsman device that function exposes may inspect
const appVersion = opt("--app-version");
const device = args.includes("--dummy") ? { isDummyDevice: true } : {
    ieeeAddr: "0x00158d0001234567",
    modelID: opt("--model-id") ?? whiteLabel?.fingerprint?.[0]?.modelID ?? raw.zigbeeModel?.[0] ?? raw.fingerprint?.[0]?.modelID,
    manufacturerName: opt("--manufacturer") ?? whiteLabel?.fingerprint?.[0]?.manufacturerName ?? raw.fingerprint?.[0]?.manufacturerName,
    applicationVersion: appVersion === undefined ? undefined : Number(appVersion),
    softwareBuildID: opt("--sw-build-id"),
    endpoints: [],
    getEndpoint: () => undefined,
    isDeviceType: () => true,
    customClusters: {},
};
let exposes = typeof def.exposes === "function" ? def.exposes(device, {}) : def.exposes;
// zigbee2mqtt's Device.exposes() appends LINKQUALITY
const linkquality = new hc.Numeric("linkquality", hc.access.STATE)
    .withUnit("lqi")
    .withDescription("Link quality (signal strength)")
    .withValueMin(0)
    .withValueMax(255)
    .withCategory("diagnostic");
exposes = [...exposes, linkquality];
// toZigbee converters prepareDefinition adds to every definition
const GENERIC_KEYS = new Set(["scene_store", "scene_recall", "scene_add", "scene_remove", "scene_remove_all", "scene_rename", "read", "write", "command", "reset", "zclcommand"]);
const plain = (x) => JSON.parse(JSON.stringify(x));
const wlSource = whiteLabel && {
    vendor: whiteLabel.vendor ?? raw.vendor,
    model: whiteLabel.model,
    description: whiteLabel.description ?? raw.description,
    fingerprint: whiteLabel.fingerprint,
};
const out = {
    herdsman_converters: version,
    source_file: `src/devices/${file.replace(/\.js$/, ".ts")}`,
    source_url: `https://github.com/Koenkk/zigbee-herdsman-converters/blob/v${version}/src/devices/${file.replace(/\.js$/, ".ts")}`,
    model: wlSource?.model ?? raw.model,
    vendor: wlSource?.vendor ?? raw.vendor,
    description: wlSource?.description ?? raw.description,
    white_label_of: whiteLabel ? raw.model : undefined,
    // the base definition's matching data (a white label fingerprint may only name the manufacturer)
    base_zigbee_model: whiteLabel ? raw.zigbeeModel : undefined,
    base_fingerprint: whiteLabel ? raw.fingerprint : undefined,
    zigbee_model: raw.zigbeeModel,
    fingerprint: wlSource?.fingerprint ?? raw.fingerprint,
    white_label: whiteLabel ? undefined : raw.whiteLabel,
    ota: def.ota ? (def.ota === true ? true : def.ota) : undefined,
    exposes_are_dynamic: typeof def.exposes === "function",
    meta: raw.meta,
    from_zigbee_clusters: [...new Set(def.fromZigbee.map((c) => c.cluster))],
    to_zigbee_keys: [...new Set(def.toZigbee.flatMap((c) => c.key))].filter((k) => !GENERIC_KEYS.has(k)),
    exposes: plain(exposes),
    options: plain(def.options ?? []),
};
console.log(JSON.stringify(out, null, 2));
