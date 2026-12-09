// Generates crates/api/src/bridge/fixtures/{info,devices,groups,definitions}.json: runs zigbee2mqtt's own
// bridge extension (dist/extension/bridge.js of the zigbee2mqtt npm package) on the
// configuration.yaml and database.db dumped by the Rust test `bridge_snapshots_match_zigbee2mqtt`,
// and writes what it publishes.
//
// Real: zigbee2mqtt's settings, Zigbee, Device / Group models, event bus, bridge and onEvent
// extensions; zigbee-herdsman's database, Device / Endpoint / Group models and ZCL tables;
// zigbee-herdsman-converters' definitions. Stubbed: the logger, MQTT, and herdsman's
// `Controller` (no adapter: it loads database.db into herdsman's models). The values that are
// zigbee2mqtt-rs's own (OS, versions, coordinator firmware, network parameters, MQTT server) are
// taken from our bridge/info (info.json of the dump).
//
// The fixtures hold the payloads parsed (readable diffs); zigbee2mqtt published `stringify` of
// them (keys sorted), which the Rust test compares byte for byte with what it publishes.
//
// Usage: NODE_PATH=<deps> node snapshots.js <zigbee2mqtt package dir> <dump dir> <fixtures dir>
const Module = require("node:module");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");
const crypto = require("node:crypto");

const [pkg, dumpDir, outDir] = process.argv.slice(2);
const dist = path.join(pkg, "dist");
const ours = JSON.parse(fs.readFileSync(path.join(dumpDir, "info.json"), "utf8"));

// zigbee2mqtt reads its data directory (configuration.yaml, database.db) from here
const data = fs.mkdtempSync(path.join(os.tmpdir(), "z2m-bridge-"));
for (const file of ["configuration.yaml", "database.db"]) {
    fs.copyFileSync(path.join(dumpDir, file), path.join(data, file));
}
process.env.ZIGBEE2MQTT_DATA = data;

const herdsman = require("zigbee-herdsman");
const quiet = {debug() {}, info() {}, warning() {}, error() {}};
herdsman.setLogger(quiet);
const {Database} = require("zigbee-herdsman/dist/controller/database");
const {Entity} = require("zigbee-herdsman/dist/controller/model/entity");
const {Device} = require("zigbee-herdsman/dist/controller/model/device");
const {Group} = require("zigbee-herdsman/dist/controller/model/group");

/** herdsman's controller without an adapter: the database is loaded into its models. */
class Controller {
    constructor(options) {
        this.options = options;
    }
    async start() {
        Entity.injectDatabase(Database.open(this.options.databasePath));
        return "resumed";
    }
    on() {}
    isStopping() {
        return false;
    }
    getDevicesByType(type) {
        return Device.all().filter((d) => d.type === type);
    }
    getDevicesIterator(predicate) {
        return Device.allIterator(predicate);
    }
    getGroupsIterator(predicate) {
        return Group.allIterator(predicate);
    }
    getDeviceByIeeeAddr(ieee) {
        return Device.byIeeeAddr(ieee);
    }
    getGroupByID(id) {
        return Group.byGroupID(id);
    }
    getPermitJoin() {
        return ours.permit_join;
    }
    getPermitJoinEnd() {
        return ours.permit_join_end;
    }
    async getNetworkParameters() {
        const n = ours.network;
        return {panID: n.pan_id, extendedPanID: n.extended_pan_id, channel: n.channel};
    }
    async getCoordinatorVersion() {
        const {ieee_address, ...version} = ours.coordinator;
        return version;
    }
}

let settings;
const logger = {
    __esModule: true,
    default: {
        debug() {},
        info() {},
        warning() {},
        error() {},
        addTransport() {},
        removeTransport() {},
        getLevel: () => settings.get().advanced.log_level,
    },
};
const herdsmanStub = {...herdsman, Controller};
const stubs = {
    [path.join(dist, "util/logger.js")]: logger,
    [require.resolve("zigbee-herdsman")]: herdsmanStub,
};
const load = Module._load;
Module._load = function (request, parent, ...rest) {
    try {
        const file = Module._resolveFilename(request, parent, ...rest);
        if (file in stubs) {
            return stubs[file];
        }
    } catch {}
    return load.call(this, request, parent, ...rest);
};

settings = require(path.join(dist, "util/settings"));
// the schema is not compared (zigbee2mqtt-rs serves zigbee2mqtt's file from its assets)
settings.schemaJson = {};
const utils = require(path.join(dist, "util/utils")).default;
const {stringify} = require(path.join(dist, "util/stringify"));
utils.getZigbee2MQTTVersion = async () => ({version: ours.version, commitHash: ours.commit});
utils.getDependencyVersion = async (name) =>
    name === "zigbee-herdsman" ? ours.zigbee_herdsman : ours.zigbee_herdsman_converters;

const EventBus = require(path.join(dist, "eventBus")).default;
const Zigbee = require(path.join(dist, "zigbee")).default;
const Bridge = require(path.join(dist, "extension/bridge")).default;
const OnEvent = require(path.join(dist, "extension/onEvent")).default;

const published = {};
const mqtt = {
    info: ours.mqtt,
    async publish(topic, payload) {
        published[topic] = payload;
    },
};
const state = {get: () => ({})};
const noop = () => {};

(async () => {
    const eventBus = new EventBus();
    const zigbee = new Zigbee(eventBus);
    await zigbee.start(new AbortController().signal);
    // herdsman-converters' `start` event adds the devices' custom clusters
    const onEvent = new OnEvent(zigbee, mqtt, state, noop, eventBus, noop, noop, noop);
    await onEvent.start();
    await new Promise((resolve) => setTimeout(resolve, 100));
    const bridge = new Bridge(zigbee, mqtt, state, noop, eventBus, noop, noop, noop);
    await bridge.start();

    const info = JSON.parse(published["bridge/info"]);
    // the OS is read by the extension itself
    info.os = ours.os;
    // the data directory is a new temporary one each run
    const logDirectory = info.config.advanced.log_directory;
    if (typeof logDirectory === "string") {
        info.config.advanced.log_directory = logDirectory.replace(data, "<data>");
    }
    // herdsman's cluster table as the SHA-256 of what zigbee2mqtt publishes of it
    const definitions = JSON.parse(published["bridge/definitions"]);
    const clusters = stringify(herdsman.Zcl.Clusters);
    definitions.clusters = `sha256:${crypto.createHash("sha256").update(clusters).digest("hex")}`;
    const out = {
        info,
        devices: JSON.parse(published["bridge/devices"]),
        groups: JSON.parse(published["bridge/groups"]),
        definitions,
    };
    fs.mkdirSync(outDir, {recursive: true});
    for (const [name, payload] of Object.entries(out)) {
        fs.writeFileSync(path.join(outDir, `${name}.json`), `${JSON.stringify(payload, null, 2)}\n`);
    }
    fs.rmSync(data, {recursive: true, force: true});
    console.error(`${outDir}: ${Object.keys(out).join(", ")}`);
    process.exit(0);
})().catch((e) => {
    console.error(e);
    process.exit(1);
});
