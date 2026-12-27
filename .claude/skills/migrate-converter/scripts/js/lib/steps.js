'use strict';
// The `steps` of a converter-fixture spec: messages, `/set`s, events and polls one after
// another on one device, whose state, options, `device.meta` and answers the next step finds.
const hc = require('zigbee-herdsman-converters');
const { Zcl } = require('zigbee-herdsman');
const { requireDist } = require('./herdsman');

const EVENTS = {
  start: { type: 'start' },
  announce: { type: 'deviceAnnounce' },
  joined: { type: 'deviceJoined' },
  network_address: { type: 'deviceNetworkAddressChanged' },
  interviewed: { type: 'deviceInterview', status: 'successful' },
};

/** The time of the first step (the replay starts its clock there too). */
const START = 2_000_000_000_000;
// each received frame has a transaction sequence number of its own: herdsman's store of seen
// transactions is global, and every device of a spec has the same IEEE address
let transactions = 0;

// `node:crypto`'s random values count up from 0 for each device (0, 1, 2, .. as bytes;
// `randomInt` the next 4 bytes, big endian, modulo `max`), as the replay's `seed_random`
// gives scripts: encrypted frames are then the same in both runs.
const nodeCrypto = require('node:crypto');
let seeded = 0;
const seededBytes = (n) =>
  Buffer.from(Array.from({ length: n }, () => {
    const b = seeded;
    seeded = (seeded + 1) & 0xff;
    return b;
  }));
nodeCrypto.randomBytes = (n) => seededBytes(n);
nodeCrypto.randomInt = (max) => seededBytes(4).readUInt32BE() % max;

/** herdsman's globalStore keys a device and an endpoint by their class names. */
class Device {}

class Endpoint {
  constructor(device, id, spec, { send, saved }) {
    this.ID = id;
    this.deviceIeeeAddress = device.ieeeAddr;
    this.getDevice = () => device;
    this.send = (action, options) =>
      send({
        endpoint: id,
        ...action,
        ...(options && Object.keys(options).length ? { options } : {}),
      });
    this.inputClusters = spec.clusters ?? [];
    this.outputClusters = spec.outputs ?? [];
    this.attributes = spec.attributes ?? {};
    this.saved = saved;
    this.cluster = (ID) => ({ ID, name: clusterName(device, ID) });
    this.binds = (spec.binds ?? []).map((ID) => ({
      cluster: this.cluster(ID),
      target: { ID: 1 },
    }));
    this.configuredReportings = (spec.reportings ?? []).map((r) => ({
      cluster: this.cluster(r.cluster),
      attribute: {
        ID: r.attribute,
        name: attributeName(device, r.cluster, r.attribute),
        type: r.type,
        manufacturerCode: r.code,
      },
      minimumReportInterval: r.min,
      maximumReportInterval: r.max,
      reportableChange: r.change,
    }));
  }
  supportsInputCluster(cluster) {
    return this.getInputClusters().some((c) => c.ID === cluster || c.name === cluster);
  }
  getInputClusters() {
    return this.inputClusters.map(this.cluster);
  }
  supportsOutputCluster(cluster) {
    return this.getOutputClusters().some((c) => c.ID === cluster || c.name === cluster);
  }
  getOutputClusters() {
    return this.outputClusters.map(this.cluster);
  }
  save() {}
  saveClusterAttributeKeyValue(cluster, values) {
    this.cache(cluster, values);
    // several calls in a row are as one
    const last = this.saved.at(-1);
    if (last?.endpoint === this.ID && last.cluster === cluster) Object.assign(last.attributes, values);
    else this.saved.push({ endpoint: this.ID, cluster, attributes: { ...values } });
  }
  cache(cluster, values) {
    this.attributes = {
      ...this.attributes,
      [cluster]: { ...this.attributes[cluster], ...values },
    };
  }
  /** herdsman's attribute cache, `endpoint.clusters[name].attributes` */
  get clusters() {
    return Object.fromEntries(Object.entries(this.attributes).map(([c, attributes]) => [c, { attributes }]));
  }
  getClusterAttributeValue(cluster, attribute) {
    return this.attributes[cluster]?.[attribute];
  }
  read(cluster, attributes, options) {
    return this.send({ read: cluster, attributes }, options);
  }
  write(cluster, attributes, options) {
    // herdsman's `Object.keys(attributes)` (a null payload throws its TypeError)
    Object.keys(attributes);
    return this.send({ write: cluster, attributes }, options);
  }
  command(cluster, name, payload, options) {
    // Tuya datapoints as `converter-fixture.js` writes them: `[dp, datatype, [bytes]]`
    if (cluster === 'manuSpecificTuya' && payload?.dpValues) {
      const dps = payload.dpValues.map((d) => [d.dp ?? 0, d.datatype, [...d.data]]);
      return this.send({ command: cluster, name, dps }, options);
    }
    return this.send({ command: cluster, name, payload: payload ?? {} }, options);
  }
  writeStructured(cluster, records, options) {
    return this.send(
      {
        write_structured: cluster,
        // the selector as [indicatorType, ...indexes]; `{}` is [0], `null` none
        records: records.map((r) => ({
          attrId: r.attrId,
          selector: r.selector == null ? null : [r.selector.indicatorType ?? 0, ...(r.selector.indexes ?? [])],
          dataType: r.dataType,
          elementData: r.elementData,
        })),
      },
      options,
    );
  }
  report(cluster, attributes, options) {
    return this.send({ send_report: cluster, attributes }, options);
  }
  readResponse(cluster, tsn, attributes, options) {
    return this.send({ read_response: cluster, tsn, attributes }, options);
  }
  async bind(cluster, target) {
    await this.send({ bind: cluster, ...bindTarget(target) });
    // once bound, herdsman adds the binding to `endpoint.binds` unless it is there
    const name = this.clusterOf(cluster).name;
    const key = bindKey(target);
    if (!this.binds.some((b) => b.cluster.name === name && bindKey(b.target) === key)) {
      this.binds.push({ cluster: this.clusterOf(cluster), target: typeof target === 'number' ? { groupID: target } : target });
    }
  }
  /** herdsman's `unbind`: skipped when `endpoint.binds` has no such binding ("no bind present"). */
  async unbind(cluster, target) {
    const name = this.clusterOf(cluster).name;
    const key = bindKey(target);
    const index = this.binds.findIndex((b) => b.cluster.name === name && bindKey(b.target) === key);
    if (index === -1) return;
    await this.send({ unbind: cluster, ...bindTarget(target) });
    this.binds.splice(index, 1);
  }
  /** `{ID, name}` of a cluster given by name or ID */
  clusterOf(cluster) {
    if (typeof cluster === 'number') return this.cluster(cluster);
    const clusters = { ...Zcl.Clusters, ...this.getDevice().customClusters };
    return { ID: clusters[cluster]?.ID, name: cluster };
  }
  addBinding(cluster, target) {
    this.send({ record_binding: cluster, target: target.ID });
  }
  readReportingConfig(cluster, items, options) {
    const attributes = items.map((i) => (typeof i.attribute === 'object' ? String(i.attribute.ID) : i.attribute));
    return this.send({ read_reporting_config: cluster, attributes }, options);
  }
  configureReporting(cluster, items, options) {
    const name = typeof cluster === 'number' ? this.cluster(cluster).name : cluster;
    const attributes = Object.entries(Zcl.Clusters[name]?.attributes ?? {});
    const attributeName = ({ ID }) =>
      attributes.find(([, a]) => a.ID === ID)?.[0] ?? String(ID);
    return this.send(
      {
        report: name,
        items: items.map((i) => [
          typeof i.attribute === 'object' ? attributeName(i.attribute) : i.attribute,
          i.minimumReportInterval,
          i.maximumReportInterval,
          i.reportableChange,
        ]),
      },
      options,
    );
  }
}

const COORDINATOR = '0x0000000000000000';

/**
 * How a bind or unbind records its target: a group's ID as `group`, an endpoint's ID other than
 * 1 as `target`, and the IEEE address of a device other than the coordinator as `ieee`.
 */
function bindTarget(target) {
  // a number is a group
  if (typeof target === 'number') return { group: target };
  if (target.groupID !== undefined) return { group: target.groupID };
  const ieee = target.deviceIeeeAddress ?? COORDINATOR;
  return { ...(target.ID === 1 ? {} : { target: target.ID }), ...(ieee === COORDINATOR ? {} : { ieee }) };
}

/** herdsman's `getBindIndex` comparison of targets */
function bindKey(target) {
  if (typeof target === 'number') return `group ${target}`;
  if (target.groupID !== undefined) return `group ${target.groupID}`;
  return `${target.deviceIeeeAddress ?? COORDINATOR}/${target.ID}`;
}

/** The name herdsman's cluster `cluster` (an ID) gives attribute `id`, else undefined. */
function attributeName(device, cluster, id) {
  const clusters = { ...Zcl.Clusters, ...device.customClusters };
  const found = Object.values(clusters).find((c) => c.ID === cluster);
  return Object.entries(found?.attributes ?? {}).find(([, a]) => a.ID === id)?.[0];
}

function clusterName(device, id) {
  const clusters = { ...Zcl.Clusters, ...device.customClusters };
  const found = Object.entries(clusters).find(([, c]) => c.ID === id);
  return found?.[0] ?? String(id);
}

/**
 * Waits for a step, firing the timers it starts while it is pending, the clock advancing by
 * each: a converter's `await new Promise((r) => setTimeout(r, ms))` (as `utils.sleep`, over at
 * once). Timers that were there before the step (polls), or that the step leaves behind once it
 * is done, aren't fired.
 */
async function settle(promise, timers, clock) {
  const before = new Set(timers());
  let done = false;
  const result = promise.finally(() => {
    done = true;
  });
  result.catch(() => {});
  for (;;) {
    for (let i = 0; i < 20 && !done; i++) await new Promise(setImmediate);
    if (done) return result;
    const timer = timers().find((t) => !before.has(t));
    if (!timer) return result;
    global.clearTimeout(timer);
    clock.now += timer.ms ?? 0;
    timer.run();
  }
}

/**
 * Runs the spec's `steps`; each gets `expected`: the `state` it gives or its `error`, the
 * `actions` sent, what is `published` besides, the attributes `saved` to the cache, and what the
 * device then has (`meta`, `sw_build_id`), each left out when empty.
 */
async function runSteps(spec, { json, values }) {
  seeded = 0;
  if (!spec.steps) return undefined;
  const clock = { now: START };
  const real = { Date, random: Math.random, setTimeout, clearTimeout };
  // `await utils.sleep(ms)` between requests is over at once (the replay doesn't wait either)
  const utils = requireDist('lib/utils.js');
  const sleep = utils.sleep;
  utils.sleep = async () => {};
  let timers = [];
  global.Date = class extends Date {
    constructor(...args) {
      super(...(args.length ? args : [clock.now]));
    }
    static now() {
      return clock.now;
    }
  };
  Math.random = () => 0;
  global.setTimeout = (run, ms) => {
    const timer = { run, ms, unref: () => timer };
    timers.push(timer);
    return timer;
  };
  global.clearTimeout = (timer) => {
    timers = timers.filter((t) => t !== timer);
  };
  try {
    return await run(spec, { json, values, clock, polls: () => timers, reset: () => { timers = []; } });
  } finally {
    utils.sleep = sleep;
    const { random, ...globals } = real;
    Object.assign(Math, { random });
    Object.assign(global, globals);
  }
}

async function run(spec, { json, values, clock, polls, reset }) {
  // each device of a spec is a new one
  requireDist('lib/store.js').clear();
  let actions = [];
  let answers = [];
  let changed = 0;
  let published = [];
  const saved = [];
  const send = async (action) => {
    actions.push(json(action));
    const answer = answers.shift() ?? {};
    if (answer.error) throw new Error(answer.error);
    return values(answer);
  };
  const device = Object.assign(new Device(), {
    ieeeAddr: '0x54ef441000654321',
    modelID: spec.model_id,
    manufacturerName: spec.manufacturer,
    applicationVersion: spec.app_version,
    softwareBuildID: spec.sw_build_id,
    hardwareVersion: spec.hw_version,
    type: spec.device_type,
    // herdsman's `device.genBasic`: what the interview read of the basic cluster
    genBasic: {
      modelId: spec.model_id,
      manufacturerName: spec.manufacturer,
      appVersion: spec.app_version,
      swBuildId: spec.sw_build_id,
      hwVersion: spec.hw_version,
    },
    meta: {},
    customClusters: {},
    isDeviceType: () => true,
    addCustomCluster(name, cluster) {
      device.customClusters[name] = cluster;
    },
    // recorded like a request (an answer `{"error"}` fails it); the endpoints stay
    interview(ignoreCache) {
      return send({ interview: ignoreCache ?? false });
    },
    save() {},
  });
  // its custom clusters name those of the endpoints
  // (a hook that looks for an endpoint finds none yet)
  device.getEndpoint = () => undefined;
  const onStart = (await hc.findByDevice({ ...device, endpoints: [] })).onEvent;
  // its pauses are over at once (AirWick's `airwickDelay`), and the steps start at START
  const startedAt = clock.now;
  await settle(Promise.resolve(onStart?.({ type: 'start', data: { device, options: {}, state: {} } })), polls, clock).catch(
    (e) => console.error(`start hook failed: ${e}`),
  );
  clock.now = startedAt;
  // a poll it starts is a `poll` step, not a `timer`
  reset();
  device.endpoints = Object.entries(spec.endpoints ?? { 1: {} }).map(
    ([id, e]) => new Endpoint(device, Number(id), e, { send, saved }),
  );
  device.getEndpoint = (id) => device.endpoints.find((e) => e.ID === id);
  const endpointIds = device.endpoints.map((e) => e.ID).join();
  const modelID = device.modelID;
  const def = await hc.findByDevice(device);
  const coordinator = { type: 'Coordinator', getEndpoint: (ID) => ({ ID }) };
  let state = {};
  let options = {};
  const deviceExposesChanged = () => { changed += 1; };
  // zigbee2mqtt logs the error of a hook
  const event = async (type, data) => {
    try {
      await def.onEvent?.({ type, data: { device, options, state, deviceExposesChanged, ...data } });
    } catch {}
  };

  // zigbee2mqtt's routing of a key with an endpoint name (`state_l1`): the converter gets
  // the key without it, `endpoint_name` and that endpoint; the message loses the name too
  // (zigbee2mqtt's `^(.*?)_(<endpoint names>)$`: `state_bottom_left` is `bottom_left`'s)
  const route = (raw) => {
    const names = def.endpoint?.(device) ?? {};
    const endpoints = Object.keys(names).filter((n) => n !== 'default');
    const match = endpoints.length ? raw.match(new RegExp(`^(.*?)_(${endpoints.join('|')})$`)) : null;
    const name = match?.[2];
    return { names, name, key: name === undefined ? raw : match[1] };
  };
  const steps = {
    async configure() {
      // the coordinator's address is the replay's (`Ieee(0)`)
      const coordinatorEndpoint = { ID: 1, deviceIeeeAddress: '0x0000000000000000', getDevice: () => coordinator };
      await def.configure?.(device, coordinatorEndpoint, def);
    },
    async set({ key: raw, value, message }) {
      const { names, name, key } = route(raw);
      const strip = (m) =>
        Object.fromEntries(Object.entries(m).map(([k, v]) => [name !== undefined && k.endsWith(`_${name}`) ? k.slice(0, -name.length - 1) : k, v]));
      // zigbee2mqtt: a converter without `key` (`tuya.tz.datapoints`) takes any key
      const converter = def.toZigbee.find((c) => !c.key || c.key.includes(key));
      const meta = {
        state: { ...state },
        message: strip(message ?? { [raw]: value }),
        device,
        mapped: def,
        options,
        // zigbee2mqtt's `publish.ts` gives a `/set` and a `/get` these too
        publish: (p) => published.push(json(p)),
        deviceExposesChanged,
        ...(name === undefined ? {} : { endpoint_name: name }),
      };
      // zigbee2mqtt's endpoint of a `/set` without one: the definition's `default`, else the first
      const id = name === undefined ? names.default : names[name];
      const entity = (id === undefined ? undefined : device.getEndpoint(id)) ?? device.endpoints[0];
      const result = await converter.convertSet(entity, key, (message ?? { [raw]: value })[raw], meta);
      return result?.state ?? {};
    },
    async get({ key: raw }) {
      const { names, name, key } = route(raw);
      // zigbee2mqtt: a converter without `key` (`tuya.tz.datapoints`) takes any key
      const converter = def.toZigbee.find((c) => !c.key || c.key.includes(key));
      const meta = {
        state: { ...state },
        message: { [key]: '' },
        device,
        mapped: def,
        options,
        publish: (p) => published.push(json(p)),
        deviceExposesChanged,
        ...(name === undefined ? {} : { endpoint_name: name }),
      };
      const id = name === undefined ? names.default : names[name];
      const entity = (id === undefined ? undefined : device.getEndpoint(id)) ?? device.endpoints[0];
      await converter.convertGet(entity, key, meta);
    },
    async receive({ cluster, type, data, endpoint, frame, group_id, dps }) {
      // `frame`: the bytes of the ZCL frame (`msg.meta.rawData`, the data of a `raw` message);
      // `dps` (`[dp, datatype, [bytes]]`): a manuSpecificTuya `commandDataReport` of them
      const rawData = frame === undefined ? undefined : Buffer.from(frame);
      if (dps) {
        cluster ??= 'manuSpecificTuya';
        type ??= 'commandDataReport';
        data = { seq: 1, dpValues: dps.map(([dp, datatype, d]) => ({ dp, datatype, data: Buffer.from(d) })) };
      }
      const msg = {
        // herdsman names an unknown cluster of a raw message by its number
        cluster: type === 'raw' && /^\d+$/.test(cluster) ? Number(cluster) : cluster,
        type: type ?? 'attributeReport',
        data: type === 'raw' && rawData ? rawData : dps ? data : values(data),
        endpoint: device.getEndpoint(endpoint ?? 1),
        device,
        groupID: group_id ?? 0,
        linkquality: 100,
        meta: { ...(rawData ? { rawData } : {}), zclTransactionSequenceNumber: ++transactions },
      };
      // herdsman keeps what a device reports before its converters run
      if (['attributeReport', 'readResponse'].includes(msg.type)) msg.endpoint.cache(cluster, msg.data);
      // zigbee2mqtt's `meta.state` is the state it keeps: what a converter changes there is
      // published with the message (as `converter-fixture.js` has it)
      const before = state;
      const meta = { state: structuredClone(state), device, deviceExposesChanged };
      const payload = {};
      for (const c of def.fromZigbee) {
        if (c.cluster !== msg.cluster || ![c.type].flat().includes(msg.type)) continue;
        // zigbee2mqtt logs the error and goes on with the next converter
        const publish = (p) => published.push(json(p));
        const result = await Promise.resolve()
          .then(() => c.convert(def, msg, publish, options, meta))
          .catch(() => undefined);
        Object.assign(payload, result);
      }
      const changed = Object.entries(meta.state).filter(([k, v]) => JSON.stringify(v) !== JSON.stringify(before[k]));
      Object.assign(payload, Object.fromEntries(changed), { ...payload });
      // zigbee2mqtt rounds what is published to the exposes' precision
      hc.postProcessConvertedFromZigbeeMessage(def, payload, options, device);
      return payload;
    },
    async event({ event: name }) {
      const { type, ...data } = EVENTS[name];
      await event(type, data);
    },
    async options({ options: to }) {
      const from = options;
      options = { ...options, ...to };
      await event('deviceOptionsChanged', { from, to: options });
    },
    async poll({ index }) {
      reset();
      await event('start');
      actions = [];
      await polls()[index ?? 0].run();
    },
    async timer({ index }) {
      const timer = polls()[index ?? 0];
      global.clearTimeout(timer);
      clock.now += timer.ms;
      await timer.run();
    },
    async exposes() {
      const exposes = typeof def.exposes === 'function' ? def.exposes(device, options) : def.exposes;
      return { exposes };
    },
  };

  const out = [];
  for (const step of spec.steps) {
    clock.now += step.after ?? 0;
    answers = [...(step.answers ?? [])];
    [actions, published, changed] = [[], [], 0];
    saved.length = 0;
    const expected = {};
    try {
      const result = json((await settle(steps[step.do](step), polls, clock)) ?? {});
      Object.assign(expected, step.do === 'exposes' ? result : { state: result });
      // a copy: a converter may change `meta.state`'s values in place
      if (step.do !== 'exposes') state = { ...state, ...json(result) };
    } catch (e) {
      expected.error = e.message;
    }
    // what a converter or a hook doesn't wait for
    for (let i = 0; i < 20; i++) await new Promise(setImmediate);
    for (const p of published) state = { ...state, ...p };
    // herdsman's own marks, nothing reads them
    const { initialized, state: _, ...meta } = json(device.meta);
    out.push({
      ...step,
      expected: {
        ...expected,
        actions,
        ...(published.length ? { published } : {}),
        ...(saved.length ? { saved: json(saved) } : {}),
        ...(changed ? { exposes_changed: changed } : {}),
        meta,
        ...(device.endpoints.map((e) => e.ID).join() === endpointIds ? {} : { endpoints: device.endpoints.map((e) => e.ID) }),
        ...(device.softwareBuildID === undefined ? {} : { sw_build_id: device.softwareBuildID }),
        // a converter that sets `meta.device.modelID` (Livolo's)
        ...(device.modelID === modelID ? {} : { model_id: device.modelID }),
      },
    });
  }
  return out;
}

module.exports = { runSteps };
