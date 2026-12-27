#!/usr/bin/env node
'use strict';
// Runs herdsman-converters' own converters on messages and `/set`s, and writes what they
// publish and send: the expected values of a hand port's test.
//
//   node converter-fixture.js <spec.json> [--out <fixture.json>] [--external <file.js>]
//
// --external takes the definitions from a zigbee2mqtt external converter instead, for devices
// zigbee2mqtt doesn't have. It runs the file: read it first.
//
// The spec is a list of devices, each with messages and sets to run:
//
//   [{"model": "DCR-CO", "model_id": "TS0601", "manufacturer": "_TZE200_7bztmfm1",
//     "messages": [{"dps": [[2, 2, [0, 0, 1, 244]]]},
//                  {"cluster": "genOnOff", "type": "attributeReport", "data": {"onOff": 1},
//                   "state": {}, "options": {}, "endpoint": 1}],
//     "sets": [{"key": "state", "value": "ON", "state": {}, "options": {}}],
//     "gets": [{"key": "state"}]}]
//
// The device is the spec's `model_id` / `manufacturer`, else the definition's first fingerprint
// (or zigbee model), with the spec's `date_code` if given. A message with `dps` (`[dp, datatype, [bytes]]`) is a `commandDataReport` of
// manuSpecificTuya unless it names another type. The output is the spec with `expected` added:
// a message's payload (the results of every matching fromZigbee converter, merged in order,
// over what they `publish` and what they change in `meta.state`, as zigbee2mqtt's state gets it;
// then calibrated and rounded as zigbee2mqtt does; `undefined` values left out), a set's `{state, actions}` or `{error}`. Actions are
// `{command, name, dps}` for manuSpecificTuya commands (the datapoints as `[dp, datatype,
// [bytes]]`), `{command, name, payload}` for other commands, `{response, name, payload}` for
// `commandResponse`, `{write, attributes}`,
// A get's `expected` is `{actions}` or `{error}`.
// `{read, attributes}`, each with `options` when given, and `{publish}` for `meta.publish`.
// Optional: `device_meta` (`device.meta`) of a message or set, a message's `group_id` and `frame`
// (the bytes of the ZCL frame: `msg.meta.rawData` and its manufacturer code; the data of a
// `raw` message), a device's `buffers: true` (a list of numbers in its messages' data is a Buffer,
// as an octet string is), a set's `reads` (the answers to the reads its converter awaits,
// attribute name or ID → value, `null` for one that fails), a set's `message` (the whole `/set` payload) and `seq: true` (records the sequence number of the datapoint commands; only
// for converters that give it themselves, the others count).
// What goes on over several messages is a device's `steps` (lib/steps.js), which run one after
// another on the same device: `{"do": "configure"}`, `{"do": "set", "key", "value"}` (a key with
// an endpoint name, `state_l1`, routed to that endpoint as zigbee2mqtt does; `message` instead
// of `value` for a whole `/set` payload), `{"do": "get", "key"}`,
// `{"do": "receive", "cluster", "type", "data", "endpoint"}` (with `frame`, the bytes of the ZCL
// frame, for a `raw` message, and the `group_id` it was sent to; `dps` instead of `data`, a
// manuSpecificTuya `commandDataReport` unless it names another cluster or type), `{"do": "event", "event":
// "start" | "announce" | "joined" | "network_address" | "interviewed"}`, `{"do": "options", "options"}`
// (the user changes them), `{"do": "poll", "index"}`, `{"do": "timer",
// "index"}` (a pending timer, when its time comes) and `{"do": "exposes"}`; a pause a step
// awaits (`utils.sleep`, `new Promise((r) => setTimeout(r, ms))`) is over at once. Each step has the time
// it comes `after` the step before (ms) and the `answers` to its requests (values read,
// `{"error": "..", "status": 134}` for one that fails; without one a request succeeds), and
// `differs`, fields of what it gives that differ from herdsman on purpose (`{"exposes_changed": 1}`:
// the replay expects these instead; say why in the device's notes). Such a
// device gives its `endpoints` by ID: `{"clusters": [0], "outputs": [6], "binds": [64704], "reportings":
// [{"cluster", "attribute", "type", "min", "max", "change", "code"}], "attributes":
// {"<cluster>": {"<attribute>": value}}}` (the last are the values herdsman has cached), and
// optionally its `app_version`, `sw_build_id`, `hw_version` (what a configure looks at) and
// `device_type` (`EndDevice`, ..: a fingerprint may match on it).
// `device.interview()` is recorded as `{interview}`, a bind to a group as `{bind, group}`, to an
// endpoint of a device other than the coordinator with its `ieee` (an `unbind` likewise; as
// herdsman's, it is skipped without the binding in `endpoint.binds`, which a bind adds to); what
// a `/set` or `/get` hands to `meta.publish` is `published`; a
// step after which the device has other endpoints (`device.endpoints.splice`) records them.
// A 64-bit value is `{"bigint": "123"}`, in the spec and in what is recorded.
// Needs zigbee-herdsman-converters resolvable from NODE_PATH (see hc-setup.sh).
// The local time is UTC's, whatever the machine's zone: the replays fix theirs to UTC too
process.env.TZ = 'UTC';
const fs = require('node:fs');
const hc = require('zigbee-herdsman-converters');
const { parse } = require('./lib/args');
const {
  findByModel,
  plain,
  searched,
  stubDevice,
  useExternal,
} = require('./lib/herdsman');
const { runSteps } = require('./lib/steps');

const USAGE =
  'usage: node converter-fixture.js <spec.json> [--out <fixture.json>] [--external FILE]';

/**
 * A JSON value of what a converter returned or sent (Buffers and `Uint8Array`s as byte lists,
 * a `BigInt` as `{"bigint": "123"}`).
 */
function json(value) {
  return JSON.parse(
    // herdsman gives `BigInt` a `toJSON`, which runs before this function
    JSON.stringify(value, function replace(key, v) {
      if (typeof this[key] === 'bigint') return { bigint: String(this[key]) };
      if (v && v.type === 'Buffer' && Array.isArray(v.data)) return v.data;
      return v instanceof Uint8Array ? [...v] : v;
    }),
  );
}

/** An attribute value of the spec: `{"bigint": "123"}` is a `BigInt`. */
function bigInts(data) {
  return Object.fromEntries(
    Object.entries(data).map(([k, v]) => [
      k,
      typeof v?.bigint === 'string' ? BigInt(v.bigint) : v,
    ]),
  );
}

function definitionOf(spec) {
  const found = findByModel(spec.model);
  if (!found) {
    throw new Error(`model '${spec.model}' not found in ${searched()}`);
  }
  return hc.prepareDefinition(found.def);
}

/**
 * The spec's device, else the first of the definition's fingerprints and zigbee models that is
 * the spec's model (a white label's fingerprint is the white label).
 */
async function identify(spec, def) {
  const candidates = [
    ...(def.fingerprint ?? []).map((f) => ({
      model_id: f.modelID,
      manufacturer: f.manufacturerName,
    })),
    ...(def.zigbeeModel ?? []).map((model_id) => ({
      model_id,
      manufacturer: undefined,
    })),
  ];
  for (const c of candidates) {
    const device = {
      model_id: spec.model_id ?? c.model_id,
      manufacturer: spec.manufacturer ?? c.manufacturer,
      date_code: spec.date_code,
      endpoints: spec.endpoints,
    };
    if ((await hc.findByDevice(deviceOf(device)))?.model === spec.model)
      return device;
  }
  return {
    model_id: spec.model_id ?? candidates[0]?.model_id,
    manufacturer: spec.manufacturer,
  };
}

/** A zigbee-herdsman device: herdsman's globalStore keys it by its class name. */
class Device {}

function deviceOf(spec) {
  const device = Object.assign(
    new Device(),
    stubDevice({
      modelID: spec.model_id,
      manufacturerName: spec.manufacturer,
      dateCode: spec.date_code,
      // a fingerprint may match on them (as the device of `steps` has them)
      applicationVersion: spec.app_version,
      softwareBuildID: spec.sw_build_id,
      hardwareVersion: spec.hw_version,
      ...(spec.device_type === undefined ? {} : { type: spec.device_type }),
    }),
  );
  // the spec's endpoints (a fingerprint may list them), else endpoint 1
  device.endpoints = Object.keys(spec.endpoints ?? { 1: {} }).map((id) => new Endpoint(device, Number(id)));
  device.getEndpoint = (id) => device.endpoints.find((e) => e.ID === id);
  device.save = () => {};
  return device;
}

/**
 * An endpoint of a message: herdsman's globalStore keys it by its class name
 * (`${deviceIeeeAddress}_${ID}`). What a fromZigbee converter sends (a Tuya time sync) is dropped.
 */
class Endpoint {
  constructor(device, id) {
    this.ID = id;
    this.deviceIeeeAddress = device.ieeeAddr;
  }
  supportsInputCluster() {
    return true;
  }
  /** The attributes of the message being converted: herdsman caches them before it emits it. */
  getClusterAttributeValue(cluster, attribute) {
    return this.attributes?.[cluster]?.[attribute];
  }
  async command() {}
  async read() {}
  async write() {}
}

/** `msg.meta` of a ZCL frame: its bytes, and the manufacturer code if the header has one. */
function frameMeta(frame) {
  const rawData = Buffer.from(frame);
  const coded = (rawData[0] & 0x04) !== 0;
  return {
    rawData,
    manufacturerCode: coded ? rawData.readUInt16LE(1) : undefined,
  };
}

/** The lists of numbers in a message's data as Buffers (`buffers: true`). */
function withBuffers(data) {
  return Object.fromEntries(
    Object.entries(data).map(([k, v]) => [
      k,
      Array.isArray(v) && v.every((b) => typeof b === 'number')
        ? Buffer.from(v)
        : v,
    ]),
  );
}

/** Transaction numbers of the messages: converters drop a repeated one. */
let transactions = 0;

function messageOf(m, device, buffers) {
  const dps = m.dps?.map(([dp, datatype, data]) => ({
    dp,
    datatype,
    data: Buffer.from(data),
  }));
  const cluster = m.cluster ?? 'manuSpecificTuya';
  const type = m.type ?? 'commandDataReport';
  // a `raw` message is the frame itself
  const data =
    m.type === 'raw'
      ? Buffer.from(m.frame)
      : dps
        ? { seq: 1, dpValues: dps }
        : bigInts(buffers ? withBuffers(m.data) : m.data);
  const endpoint = new Endpoint(device, m.endpoint ?? 1);
  if (type === 'attributeReport' || type === 'readResponse')
    endpoint.attributes = { [cluster]: data };
  return {
    cluster,
    type,
    data,
    endpoint,
    device,
    groupID: m.group_id ?? 0,
    linkquality: 100,
    meta: {
      ...(m.frame ? frameMeta(m.frame) : {}),
      zclTransactionSequenceNumber: ++transactions,
    },
  };
}

async function fromZigbee(def, device, m, buffers) {
  const msg = messageOf(m, device, buffers);
  const before = m.state ?? {};
  const state = structuredClone(before);
  const meta = { state, device, deviceExposesChanged: () => {} };
  if (m.device_meta) device.meta = structuredClone(m.device_meta);
  const payload = {};
  const published = {};
  const publish = (p) => Object.assign(published, p);
  for (const c of def.fromZigbee) {
    const types = [c.type].flat();
    if (String(c.cluster) !== msg.cluster || !types.includes(msg.type))
      continue;
    let result;
    try {
      result = await c.convert(def, msg, publish, m.options ?? {}, meta);
    } catch {
      // zigbee2mqtt logs it and goes on with the next converter
    }
    if (result && typeof result === 'object') Object.assign(payload, result);
  }
  const changed = Object.entries(state).filter(
    ([k, v]) => JSON.stringify(v) !== JSON.stringify(before[k]),
  );
  const own = { ...payload };
  Object.assign(payload, Object.fromEntries(changed), published, own);
  hc.postProcessConvertedFromZigbeeMessage(
    def,
    payload,
    m.options ?? {},
    device,
  );
  return json(payload);
}

/** The endpoints by address: converters keep values on them (a sequence number). */
const endpoints = new Map();

function endpointOf(device, id) {
  const key = `${device.ieeeAddr}_${id}`;
  if (!endpoints.has(key)) endpoints.set(key, new Endpoint(device, id));
  return endpoints.get(key);
}

/**
 * The endpoint a toZigbee converter talks to, writing down what it sends; `reads` are the
 * answers to its reads, in their order (`null`: no answer).
 */
function recordingEndpoint(device, id, actions, withSeq, reads, buffers) {
  return Object.assign(endpointOf(device, id), {
    command: async (cluster, name, payload, options) => {
      const action =
        cluster === 'manuSpecificTuya' && payload?.dpValues
          ? {
              command: cluster,
              name,
              ...(withSeq ? { seq: payload.seq } : {}),
              // a table entry's datapoint `null` is written as 0
              dps: payload.dpValues.map((d) => [
                d.dp ?? 0,
                d.datatype,
                [...d.data],
              ]),
            }
          : { command: cluster, name, payload: json(payload) };
      if (options && Object.keys(options).length)
        action.options = json(options);
      actions.push(action);
    },
    write: async (cluster, attributes, options) => {
      const action = { write: cluster, attributes: json(attributes) };
      if (options && Object.keys(options).length)
        action.options = json(options);
      actions.push(action);
    },
    commandResponse: async (cluster, name, payload, options) => {
      const action = { response: cluster, name, payload: json(payload) };
      if (options && Object.keys(options).length)
        action.options = json(options);
      actions.push(action);
    },
    read: async (cluster, attributes, options) => {
      const action = { read: cluster, attributes: json(attributes) };
      if (options && Object.keys(options).length)
        action.options = json(options);
      actions.push(action);
      const answer = reads.shift();
      if (answer === null) throw new Error('read failed');
      return bigInts(buffers ? withBuffers(answer ?? {}) : (answer ?? {}));
    },
  });
}

/** A `/set`, or a `/get` (`get`). */
async function toZigbee(def, device, s, buffers, get = false) {
  const converter = def.toZigbee.find(
    (c) =>
      (!c.key || c.key.includes(s.key)) &&
      (!c.endpoints ||
        (s.endpoint_name && c.endpoints.includes(s.endpoint_name))),
  );
  // zigbee2mqtt treats a converter without the function as none
  if (!converter?.[get ? 'convertGet' : 'convertSet'])
    return { error: `no converter for '${s.key}'` };
  const actions = [];
  const id = def.endpoint?.(device)?.[s.endpoint_name] ?? 1;
  const entity = recordingEndpoint(
    device,
    id,
    actions,
    s.seq,
    [...(s.reads ?? [])],
    buffers,
  );
  // converters that send on `meta.device.endpoints[0]` or `getEndpoint(1)`
  // (a `Device`: herdsman's globalStore asks for the class)
  const target = Object.assign(new Device(), device, {
    endpoints: [entity],
    getEndpoint: () => entity,
  });
  const meta = {
    state: s.state ?? {},
    message: s.message ?? { [s.key]: s.value },
    device: target,
    mapped: def,
    options: s.options ?? {},
    endpoint_name: s.endpoint_name,
    publish: (payload) => actions.push({ publish: json(payload) }),
  };
  entity.getDevice = () => target;
  if (s.device_meta) target.meta = structuredClone(s.device_meta);
  try {
    if (get) {
      await converter.convertGet(entity, s.key, meta);
      return { actions: [...actions] };
    }
    const result = await converter.convertSet(entity, s.key, s.value, meta);
    // without what is sent later (`meta.readAfterWriteTime`, timeouts)
    return { state: json(result?.state ?? {}), actions: [...actions] };
  } catch (e) {
    return { error: e.message };
  }
}

async function run(specs) {
  const out = [];
  for (const given of specs) {
    const spec = { ...given, ...(await identify(given, definitionOf(given))) };
    const device = deviceOf(spec);
    // zigbee2mqtt's definition of the device: a white label's own model when it matches its
    // fingerprint (what converters see as `model.model` and `meta.mapped.model`)
    const def = await hc.findByDevice(device);
    if (def?.model !== spec.model) {
      throw new Error(
        `device ${spec.model_id} / ${spec.manufacturer} is '${def?.model}', not '${spec.model}'`,
      );
    }
    const messages = [];
    for (const m of spec.messages ?? []) {
      messages.push({
        ...m,
        expected: await fromZigbee(def, device, m, spec.buffers),
      });
    }
    const sets = [];
    for (const s of spec.sets ?? []) {
      sets.push({
        ...s,
        expected: await toZigbee(def, device, s, spec.buffers),
      });
    }
    const gets = [];
    for (const g of spec.gets ?? []) {
      gets.push({
        ...g,
        expected: await toZigbee(def, device, g, spec.buffers, true),
      });
    }
    const steps = await runSteps(spec, {
      json,
      values: (data) => bigInts(spec.buffers ? withBuffers(data) : data),
    });
    out.push({
      ...spec,
      messages,
      sets,
      ...(spec.gets ? { gets } : {}),
      ...(spec.steps ? { steps } : {}),
    });
  }
  return plain(out);
}

async function main() {
  const { values, positionals } = parse(
    { out: { type: 'string' }, external: { type: 'string' } },
    USAGE,
    (p) => p.positionals.length === 1,
  );
  if (values.external) {
    // keep stdout for the fixture
    console.log = console.info = console.debug = console.error;
    useExternal(values.external);
  }
  const specs = JSON.parse(fs.readFileSync(positionals[0], 'utf8'));
  // the legacy converters log at debug level; keep stdout for the fixture
  hc.setLogger?.({
    debug: () => {},
    info: () => {},
    warning: () => {},
    error: () => {},
  });
  // herdsman's `utils.sleep` doesn't keep the process alive
  const alive = setInterval(() => {}, 1000);
  const text = `${JSON.stringify(await run(specs), null, 1)}\n`;
  clearInterval(alive);
  if (values.out) fs.writeFileSync(values.out, text);
  else process.stdout.write(text);
}

main().catch((e) => {
  console.error(e);
  process.exit(1);
});
