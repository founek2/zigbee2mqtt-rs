// Generates crates/api/src/homeassistant/fixtures/groups_zigbee2mqtt.json: runs zigbee2mqtt's own
// Home Assistant extension (dist/extension/homeassistant.js of the zigbee2mqtt npm package) on the
// devices and groups dumped by the Rust test `groups_match_zigbee2mqtt`, with zigbee2mqtt's other
// modules stubbed, and writes the discovery messages it publishes.
//
// Usage: node groups.js <homeassistant.js> <dump.json> <groups_zigbee2mqtt.json>
const Module = require("module");
const fs = require("fs");
const [haPath, oursPath, outPath] = process.argv.slice(2);
const ours = JSON.parse(fs.readFileSync(oursPath, "utf8"));
const BASE = "zigbee2mqtt";
const COORDINATOR = "0x00124b0011223344";
const settings = Object.assign({
    homeassistant: { enabled: true, discovery_topic: "homeassistant", status_topic: "homeassistant/status", legacy_action_sensor: false, experimental_event_entities: false },
    advanced: { output: "json", cache_state: true, last_seen: "ISO_8601" },
    mqtt: { base_topic: BASE },
    availability: { enabled: true },
    frontend: { package: "zigbee2mqtt-windfront", url: "http://z2m.local" },
}, JSON.parse(process.env.Z2M_SETTINGS || "{}"));
const utils = {
    getZigbee2MQTTVersion: async () => ({ version: "2.14.3" }),
    deviceNotCoordinator: () => true,
    seconds: (s) => s * 1000,
    capitalize: (s) => s[0].toUpperCase() + s.slice(1),
    arrayUnique: (a) => [...new Set(a)],
    flatten: (a) => [].concat(...a),
    isAvailabilityEnabledForEntity: function f(e, s) {
        if (e.isDevice() && e.options.disabled) return false;
        if (e.isGroup()) { for (const m of e.membersDevices()) if (!f(m, s)) return false; return true; }
        return e.options.availability != null ? !!e.options.availability : s.availability.enabled;
    },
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
    zh: { softwareBuildID: d.sw_build_id ?? undefined, hardwareVersion: undefined, endpoints: d.ep_list.map((ID) => ({ ID, deviceIeeeAddress: d.ieee })) },
    endpoint(key) {
        const get = (id) => this.zh.endpoints.find((e) => e.ID === id);
        if (!key) key = "default";
        else if (!Number.isNaN(Number(key))) return get(Number(key));
        const map = Object.fromEntries(d.endpoint_map);
        if (d.endpoint_map.length && map[key]) return get(map[key]);
        return key === "default" ? this.zh.endpoints[0] : undefined;
    },
}));
const groups = ours.groups.map((g) => ({
    isDevice: () => false, isGroup: () => true,
    ID: g.id, name: g.friendly_name,
    options: { ID: g.id, friendly_name: g.friendly_name },
    zh: { members: g.members.map(([ieee, ID]) => ({ ID, deviceIeeeAddress: ieee, getDevice: () => ({ ieeeAddr: ieee }) })) },
    *membersDevices() { for (const m of this.zh.members) { const d = devices.find((x) => x.ieeeAddr === m.deviceIeeeAddress); if (d) yield d; } },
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
    groupsIterator: function* () { yield* groups; },
    devicesAndGroupsIterator: function* () { yield* devices; yield* groups; },
    resolveEntity: (id) => typeof id === "object" ? devices.find((d) => d.ieeeAddr === id.ieeeAddr) : devices.find((d) => d.ID === id || d.name === id) ?? groups.find((g) => String(g.ID) === String(id)),
};
const eventBus = new Proxy({}, { get: () => () => {} });
(async () => {
    const ha = new HomeAssistant(zigbee, mqtt, {}, async () => {}, eventBus);
    await ha.start();
    await ha.discover(ha.bridge);
    for (const d of devices) await ha.discover(d);
    for (const g of groups) await ha.discover(g);
    const messages = {};
    for (const t of Object.keys(published).sort()) {
        if (t.startsWith("homeassistant/")) messages[t] = JSON.parse(published[t]);
    }
    const version = require(require("path").join(haPath, "../../../package.json")).version;
    const fixture = {
        _comment: `Generated with zigbee2mqtt ${version} by the ha-discovery skill (.claude/skills/ha-discovery)`,
        messages,
    };
    fs.writeFileSync(outPath, `${JSON.stringify(fixture, null, 1)}\n`);
    process.exit(0);
})();
