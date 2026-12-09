// Runs zigbee2mqtt's own Home Assistant extension (dist/extension/homeassistant.js of the
// zigbee2mqtt npm package, its other modules stubbed) on the devices dumped by the Rust test
// `dump_discovery_for_comparison` and writes every message it publishes, by topic.
// Extra settings (e.g. legacy_action_sensor) can be merged in with Z2M_SETTINGS='<json>'.
//
// Usage: node devices.js <homeassistant.js> <dump.json> <out.json>
const Module = require("module");
const [haPath, oursPath, outPath] = process.argv.slice(2);
const ours = JSON.parse(require("fs").readFileSync(oursPath, "utf8"));
const BASE = "zigbee2mqtt";
const COORDINATOR = "0x00124b0011223344";
const settings = Object.assign({
    homeassistant: { enabled: true, discovery_topic: "homeassistant", status_topic: "homeassistant/status", legacy_action_sensor: false, experimental_event_entities: false },
    advanced: { output: "json", cache_state: true, last_seen: "ISO_8601" },
    mqtt: { base_topic: BASE },
    availability: { enabled: true },
    frontend: { package: "zigbee2mqtt-windfront" },
}, JSON.parse(process.env.Z2M_SETTINGS || "{}"));
const utils = {
    getZigbee2MQTTVersion: async () => ({ version: "2.14.3" }),
    deviceNotCoordinator: () => true,
    seconds: (s) => s * 1000,
    capitalize: (s) => s[0].toUpperCase() + s.slice(1),
    arrayUnique: (a) => [...new Set(a)],
    flatten: (a) => [].concat(...a),
    isAvailabilityEnabledForEntity: (e, s) => (e.options.disabled ? false : e.options.availability != null ? !!e.options.availability : s.availability.enabled),
    getScenes: () => [],
    sleep: async () => {},
    objectIsEmpty: (o) => Object.keys(o).length === 0,
    removeNullPropertiesFromObject: (o) => { for (const k of Object.keys(o)) if (o[k] == null) delete o[k]; },
};
const named = {
    isNumericExpose: (e) => e?.type === "numeric",
    isEnumExpose: (e) => e?.type === "enum",
    isBinaryExpose: (e) => e?.type === "binary",
    assertBinaryExpose: () => {}, assertNumericExpose: () => {}, assertEnumExpose: () => {},
};
const stubs = {
    "../util/logger": { __esModule: true, default: { debug() {}, info() {}, warning() {}, error() {} } },
    "../util/settings": { get: () => settings, LOG_LEVELS: ["error", "warning", "info", "debug"] },
    // zigbee2mqtt publishes with its own stringify (keys sorted)
    "../util/stringify": require(require("path").join(haPath, "../../util/stringify.js")),
    "../util/utils": { __esModule: true, default: utils, ...named },
    "./extension": { __esModule: true, default: class { constructor(zigbee, mqtt, state, publishEntityState, eventBus) { Object.assign(this, { zigbee, mqtt, state, publishEntityState, eventBus }); } } },
    "bind-decorator": { __esModule: true, default: (t, k, d) => d },
};
const load = Module._load;
Module._load = function (request, ...rest) { return request in stubs ? stubs[request] : load.call(this, request, ...rest); };
const { HomeAssistant } = require(haPath);

const devices = ours.devices.map((d) => ({
    isDevice: () => true, isGroup: () => false,
    ID: d.ieee, ieeeAddr: d.ieee, name: d.friendly_name,
    options: { ID: d.ieee },
    definition: { model: d.model, vendor: d.vendor, description: d.description, ota: d.ota || undefined },
    exposes: () => JSON.parse(JSON.stringify(d.exposes)),
    interviewed: true,
    zh: { softwareBuildID: d.sw_build_id ?? undefined, hardwareVersion: undefined, endpoints: [] },
    endpoint: () => undefined,
}));
const published = {};
const mqtt = {
    publish: async (topic, payload, opts = {}) => { published[`${opts.baseTopic ?? BASE}/${topic}`] = payload; },
    subscribe: async () => {}, unsubscribe: async () => {},
};
const zigbee = {
    getCoordinatorVersion: async () => ({ type: "zStack3x0", meta: { revision: "Z-Stack 3.x.0 20240710" } }),
    firstCoordinatorEndpoint: () => ({ deviceIeeeAddress: COORDINATOR }),
    devicesIterator: function* () { yield* devices; },
    groupsIterator: function* () {},
    devicesAndGroupsIterator: function* () { yield* devices; },
    resolveEntity: (id) => devices.find((d) => d.ID === id || d.name === id),
};
const eventBus = new Proxy({}, { get: () => () => {} });
(async () => {
    const ha = new HomeAssistant(zigbee, mqtt, {}, async () => {}, eventBus);
    await ha.start();
    await ha.discover(ha.bridge);
    for (const d of devices) await ha.discover(d);
    const out = {};
    for (const [t, p] of Object.entries(published)) out[t] = p ? JSON.parse(p) : p;
    require("fs").writeFileSync(outPath, JSON.stringify(out, null, 1));
    process.exit(0);
})();
