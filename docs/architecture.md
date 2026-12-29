# Architecture and design

Status: proposal (December 2026, zigbee2mqtt-rs 0.8.2). This document describes how the program is
built today, evaluates the principles behind it, and proposes a target architecture with an
incremental migration path. The day-to-day coding rules stay in [CLAUDE.md](../CLAUDE.md); the API
coverage is in [api.md](reference/api.md).

Contents:

1. [Goals and constraints](#1-goals-and-constraints)
2. [The system today](#2-the-system-today)
3. [Evaluation](#3-evaluation)
4. [Target architecture](#4-target-architecture)
5. [How the features fit](#5-how-the-features-fit)
6. [Migration plan](#6-migration-plan)
7. [Rejected alternatives](#7-rejected-alternatives)
8. [Decisions and open questions](#8-decisions-and-open-questions)

## 1. Goals and constraints

**Fixed (observable from outside):**

* The MQTT topics and payloads, the frontend WebSocket API, the `bridge/request/*` names, response
  envelopes and error wording of zigbee2mqtt 2.14.3. Users' scripts and the frontend match on them.
* The file formats: `configuration.yaml` (unknown keys survive a write), `database.db`,
  `coordinator_backup.json`, zigbee2mqtt's `state.json` as an import source.
* Home Assistant discovery messages identical to zigbee2mqtt's.
* Startup decisions that can destroy a network (form, restore) exactly as zigbee-herdsman makes them.
* The footprint: 2–8 MB of memory of its own (no devices to 100), one binary, Raspberry Pi Zero class hardware.
* Device support ported 1:1 from zigbee-herdsman-converters to Rhai, so porting stays mechanical.

**Free to change:** everything internal. That covers module boundaries, who owns which state, the
event flow, when files are written, and how requests are queued. Where only timing is observable
(how often `bridge/devices` is republished, when `database.db` is written), the content must match
zigbee2mqtt, but the frequency may differ.

## 2. The system today

| Part | Rust lines | Share | Role |
|---|---:|---:|---|
| `crates/devices/` | 63,900 | 66 % | definitions model, native converters, vendor code, Rhai API |
| `crates/zigbee` | 6,200 | 6 % | `Zigbee`: database, interview, requests, incoming frames, executor |
| `crates/app` | 5,900 | 6 % | `App`: names, options, settings, state, groups, persistence, events; the extensions availability and OTA |
| `crates/adapter` | 5,700 | 6 % | `Adapter` trait, EZSP, ZNP, backup |
| `crates/api` | 8,800 | 9 % | `bridge/*` API, device / group topics, Home Assistant discovery, message bus |
| `crates/protocol` | 3,100 | 3 % | ZCL / ZDO / OTA codecs |
| `crates/app/src/config`, `crates/model` | 3,100 | 3 % | `configuration.yaml`, `database.db` |
| `crates/transport`, `src/runtime.rs` | 2,100 | 2 % | MQTT, WebSocket, wiring |
| `crates/sim` | 8,100 | tests | a simulated coordinator (EZSP, Z-Stack, deCONZ) with simulated devices, not part of the program |
| `crates/devices/definitions/*.rhai` | 91,000 Rhai | | 3,868 device definition scripts |

Around 650 tests pin zigbee2mqtt's behaviour, plus end-to-end WebSocket tests and tests on
the simulated coordinator, from the adapters up to the whole program.

```mermaid
%%{init: {"flowchart": {"wrappingWidth": 480}}}%%
flowchart TB
    Transport["<b>transport</b><br/>MQTT · WebSocket + web UI"]
    Bus[("<b>Bus</b><br/>broadcast of Published · retained cache")]
    Bridge["<b>z2m</b>: Bridge<br/>bridge/* topics · requests · device state"]
    HomeAssistant["<b>z2m</b>: Home Assistant<br/>discovery · device triggers"]
    App["<b>app</b>: App<br/>config + state · groups · persistence<br/>its own mutex · extensions: availability, OTA"]
    Zigbee["<b>core</b>: Zigbee<br/>database + session + requests · executor<br/>its own mutex"]
    Devices["<b>devices</b><br/>Registry · Rhai → Definition · converters"]
    Adapter["<b>adapter</b><br/>EZSP · ZNP"]

    Transport <-->|"Inbound / Published"| Bus
    Bus <-->|"Inbound / publish"| Bridge
    Bus <-->|"external topics / publish"| HomeAssistant
    Bridge <-->|"method calls / Event"| App
    Bridge <-->|"Zigbee work"| Zigbee
    HomeAssistant <-->|"ExtensionCx / Event"| App
    App <-->|"method calls / Host (CoreEvent)"| Zigbee
    Zigbee --> Devices
    Zigbee <-->|"sends / AdapterEvent"| Adapter
```

Each two-way arrow is labelled `down / up`: what the upper side sends down, then what comes back
up. Events go to every subscriber through its own bounded queue (step 6 of the migration): the
core emits `CoreEvent`s through `Host::emit`, the application `AppEvent`s, and the application's
`EventHub` delivers both, in order, as one `Event`. A bus message is one
`Arc<Published>` shared by the subscribers and the retained cache.

### 2.1 Layers

Dependencies point down: `protocol` → `model` → `adapter` → `devices` → `zigbee` → `app` →
`api` → `transport`, wired by `runtime.rs` ([lib.rs](../src/lib.rs)). Rule of thumb:
Zigbee logic goes to `crates/zigbee`, names, options and state to `crates/app`, zigbee2mqtt topics
and payload shapes to `crates/api`. What the core needs from the application (names, options,
state, publishing, the join policy) goes through the `Host` trait, which `App` implements. Each
layer is a crate of the workspace (step 9), so the compiler rejects a dependency that points up;
[CLAUDE.md](../CLAUDE.md) holds the rest of the rules.

### 2.2 Runtime

* Tokio `current_thread`, chosen for memory and determinism. The adapter's ASH / ZNP
  acknowledgements share the thread, so nothing may block it: file writes go to `spawn_blocking`
  and no lock is held across an `.await`.
* Tasks are spawned through `tasks::Tasks`, one per component (core and application, services,
  bridge with its requests, frontend, MQTT), so the shutdown can cancel and wait for them. Only
  the adapter's own tasks, the log forwarder and `spawn_blocking` writes are untracked.
  `Running::stop` follows zigbee2mqtt's order: requests, frontend, services, state file,
  snapshots and `bridge/state` offline, MQTT DISCONNECT, then the core (permit join off,
  coordinator backup) and the database.
* `parking_lot` mutexes only (26 mutex fields). Mutexes are cheap here because the runtime has one
  thread, so they are never contended.

### 2.3 Main flows

**Incoming frame** ([incoming/mod.rs](../src/core/incoming/mod.rs)):

1. The adapter task sends `AdapterEvent::Message` over a bounded channel.
2. The core's event loop parses the ZCL frame and hands it to a waiting request, if any.
3. It looks the device up by network address and resolves its definition.
4. It names the attributes and builds a `ZclMessage`.
5. Under the core's lock, it updates `last_seen` and the attribute cache and takes a snapshot
   (`Arc`) of the device record. From the host (`App`) it gets the device's options, state and
   the converters' store.
6. Without a lock, it runs the `fromZigbee` converters, executes responder actions in a spawned
   task, and hands the payload to the host, which merges it into the state cache.
7. The application emits `AppEvent::StateChanged`.
8. The bridge serialises the state into a `String` and publishes it on the bus, which checks
   once whether it is JSON.
9. MQTT sends it. The WebSocket embeds it as it is in `{"topic":..,"payload":..}`.

**`<device>/set`**: the transport sends an `Inbound` message to the bridge, which spawns a task per
message. `App::set_on` routes each key to its converter. The converter returns `Action`s
(data, no I/O). `Zigbee::execute_on` interprets them: ZCL requests through the adapter, timers,
reads, conditions. Finally the optimistic state is published.

**`bridge/request/*`**: string match in
[crates/api/src/requests/](../crates/api/src/requests/mod.rs), a typed payload struct, one or two calls to `App`
or `app.zigbee()`, a response built with `json!`.

### 2.4 Where state lives

| State | Owner | Guarded by |
|---|---|---|
| settings, raw YAML, env overrides | `App::inner.config` | application mutex |
| cached device / group state, `elapsed` times | `App::inner.states` | application mutex |
| devices, groups (`database.db`) | `Zigbee::inner.db` | core mutex |
| interview / configure progress, permit join, last joined device | `Zigbee::inner.session` | core mutex |
| pending requests, sequence numbers | `Zigbee::requests` | own mutexes, atomics |
| requests waiting for or holding a place (herdsman's adapter queue) | `Zigbee::link` (`Link`) | own mutex |
| timers | `Zigbee::timers` | own mutex |
| converter store (`globalStore`) | `App::inner.states`, shared with the scripts' engine | own mutex, type-erased values |
| compiled definitions, white labels, generated definitions | `Registry` | three mutexes |
| retained messages, external subscriptions and the queue to their reader, last log line | `Bus` | four mutexes |
| availability, OTA sessions, HA discovery state | each service | one to five mutexes each |
| log level of `bridge/logging` | `api::log_layer::LogLevelControl` | an atomic and the console filter's reload handle |

### 2.5 Device logic

A Rhai script is evaluated once into a native `Definition`. Exposes, extends and most converters
are Rust building blocks; only closures written in Rhai stay interpreted. At startup only an index
(model IDs, fingerprints) is built. A script is compiled the first time a paired device needs it.
This keeps the binary at one file and the memory at a few MB.

Converters are pure functions: `(message, Meta) → payload + Vec<Action>`. `Action` is a data type
for side effects. It has 27 variants, from `Zcl` and `Timer` to `Try`, `Retry`, `OnStatus`,
`IfFirmware` and `ForDevice`. One executor ([core/execute/](../src/core/execute/mod.rs))
runs them for devices and groups (`Target`).

### 2.6 Persistence and configuration

* `configuration.yaml`: the raw YAML document is the source of truth. Typed `Settings` are derived
  from it after every change, with `ZIGBEE2MQTT_CONFIG_*` applied on top. A change wakes the
  persistence task and is written right away.
* `database.db` and `state-v2.json`: dirty marks. The persistence task builds the files under the
  lock and writes them on the blocking pool through `<path>.tmp`. The database is written by
  change class (step 1 of the migration): within a second of a structural change, every 5
  minutes for `last_seen` and the attribute cache. The state is written every
  `cache_state_save_interval` seconds, and everything at shutdown.
* Settings are an `Arc<Settings>` that `Config` sends on a `watch` channel after every change
  (`Config::subscribe`, `App::settings`, `ExtensionCx::settings` for services). Consumers read
  a value where they use it (OTA, availability, health) or react to a change (the log level). Poll
  intervals restart on `device/options`.
* A changed setting sets `restart_required` (sticky until the next start) when its restart flag is
  set. The flags come from `#[derive(RequiresRestart)]` (`crates/derive/`, `#[restart]` on a
  field or struct, a flag on an object covers its fields) and are checked against zigbee2mqtt's
  schema in [config/restart.rs](../src/config/restart.rs). Only changed values count (D1 of the
  migration).
* Files referenced by `!secret`-style values are read when the configuration loads, and before a
  `bridge/request/options` that names a new one, so deriving the settings under the lock reads no
  file.

## 3. Evaluation

### 3.1 Principles that work: keep them

| Principle | Evidence | Why it is right |
|---|---|---|
| Converters as pure functions, side effects as data (`Action`) | 64k lines of device code without I/O; one executor for devices and groups | Device code can be tested without an adapter. Groups and devices share control flow (a copied group executor once dropped timers). Rhai closures stay sandboxed |
| Lazy definition compilation behind an index | `Registry::find_device`, the index the build reads from the scripts' text (`registry/literal.rs`) | The main reason the footprint is 2–8 MB, not 130 MB |
| One `Adapter` trait, one family per zigbee-herdsman adapter | `adapter/ezsp`, `adapter/znp`, simulator tests | Startup strategy can be compared line by line with herdsman; nothing outside `adapter/` names EZSP or ZNP types |
| Transport-independent bus | MQTT and WebSocket subscribe to the same `Bus` | A request behaves the same over both; `Scope` covers the rare differences |
| Raw documents preserved | `configuration.yaml` as YAML, `extra` fields on database records | The data directory still works with zigbee2mqtt; nothing users wrote is lost |
| No blocking and no I/O under the lock | `FileWrite`, `take_dirty` / `persist` split | Required on a single thread that also serves the adapter's ~1 s acknowledgements |
| Behaviour pinned by tests using values from the TypeScript sources | ~650 tests, HA discovery fixture compared with zigbee2mqtt's own extension | Compatibility is the product; this is how it is guaranteed |
| Strict lints | `unsafe_code = "forbid"`, `unwrap_used`, `cast_possible_truncation`, one mutex type | Production code holds no panics or silent truncation |

### 3.2 Problems

Each problem lists the evidence in the code and what it costs. They are ordered by impact.

**1. The controller is a god object, and the Zigbee layer knows zigbee2mqtt.**
`Controller` is implemented across 24 files with 148 methods, 75 of them public. It owns
`configuration.yaml`, friendly names, device options, the state cache, groups' optimistic state and
the zigbee2mqtt groups extension. The Zigbee layer also returns zigbee2mqtt wording:
`Device '{id}' does not exist` (`resolve_device`) and `Publish 'set' '{key}' to '{name}' failed`
(`set_on`). (The wording is out of `herdsman/` since step 3 of the migration, and step 5
split the controller into `core::Zigbee` and `app::App`.) This breaks the
documented rule that `herdsman/` holds no zigbee2mqtt names. As a
result, a second API (REST, Matter bridge) would inherit zigbee2mqtt strings, and every feature
touches the same type and the same lock.

**2. Identities are strings.** (IEEE addresses and endpoint keys are fixed by step 2 of the
migration.)
`types::Ieee(u64)` exists, but 163 functions take `ieee: &str` and events carry `String`s. Endpoints
are keyed by `"1"` strings (`BTreeMap<String, EndpointRecord>`, mirroring the JSON). Settings are
strings where zigbee2mqtt has a closed set (`last_seen: String` with `"disable"`,
`log_level: String`; enums since step 4). Live settings are a list of dotted paths. This costs an allocation and a
string compare on every lookup and every event, and a typo compiles.

**3. The file format is the in-memory model.** (The dirty marking is fixed by step 1 of the
migration.)
`DeviceRecord` is the serde struct of a `database.db` line. `Database` is a `Vec` searched linearly
by IEEE and by network address. Cached attributes are JSON maps keyed by herdsman names. Duplicate
fields survive from the file (`interview_completed` and `interview_state`). Most importantly,
`by_ieee_mut` marks the database dirty on any mutable access, even when nothing changes. Every
incoming message updates `last_seen` through it. With any traffic, the whole `database.db` is
serialised under the lock and rewritten every 10 s. zigbee-herdsman saves every 5 minutes, plus
right away on structural changes. On an SD card that means needless wear.

**4. The hot path copies a lot.**
For one incoming frame:
* a linear search by network address and a clone of the whole `DeviceRecord`, attribute cache
  included, done twice;
* `DeviceSettings` rebuilt by cloning and merging `device_options`;
* a clone of the device's whole state;
* a definition lookup (a device without a definition regenerates its definition source on every
  lookup to compare it with the cached one);
* a clone of the state to build the message;
* serialisation to `String`, cloned into each bus subscriber;
* on the WebSocket, the payload parsed back into JSON for each connected client.

None of this matters at 20 devices. It shows at 200 devices on a Pi Zero, and it works against the
footprint goal.

**5. Settings are snapshots, and liveness is a hand-kept list.** (Fixed by step 4 of the
migration, apart from `log_debug_namespace_ignore`, which is not implemented.)
Services copy their settings when they are spawned. `LIVE_SETTINGS` duplicates knowledge that
zigbee2mqtt keeps in its schema (`requiresRestart`), and it lists 9 paths where zigbee2mqtt leaves
about 30 live: the OTA settings, `map_options`, `health.reset_on_check` and the namespaced log
settings need a restart here. Poll intervals (`measurement_poll_interval`) are a known gap in the
README.

**6. Concurrency is ad hoc.**
* Controller events go to each subscriber over an unbounded channel. A stalled subscriber (HA
  discovery republishing, a slow WebSocket) grows memory without limit.
* The bus is a broadcast that drops messages for a lagging subscriber without telling which ones
  (only `bridge/logging` now gives way first).
* Every `DevicesChanged` serialises the whole `bridge/devices` payload, definitions and exposes
  included. An interview emits several of them in a row.
* Requests are spawned one task each, with no limit.
* No task is supervised or cancelled: shutdown relies on a 300 ms sleep and process exit.
  (Fixed in step 6: tracked tasks and an ordered shutdown.)

**7. Errors are strings.** (Fixed for the controller's public methods and zigbee2mqtt's wording
by step 3 of the migration: `CoreError`, `ApiError`.)
`anyhow` is used throughout (about 420 `bail!` / `anyhow!`; four `thiserror` types). zigbee2mqtt's
exact wording is produced in many places, deep in the stack. Code cannot ask "was this a timeout?"
or "was the device unknown?" without matching text, and the wording is not in one place.

**8. API payloads are built by hand.**
`bridge/devices`, `bridge/info`, events and responses are `json!` literals spread over `z2m/` and
`services/`. Shapes can drift silently. Only tests that compare whole payloads catch it, and they
exist for some topics only.

**9. The `Action` language keeps growing, and it can't wait for a result.**
Each herdsman idiom became a variant (`Try`, `Retry`, `OnStatus`, `ExpectRead`, `ExpectStatus`,
`IfFirmware`, `IfDevice`, `ForDevice`, `ScaledReporting`, ...). It is turning into an interpreted
language without a design. It still cannot express "read, then decide from the value": the README
lists lights where herdsman awaits a read inside a converter, and here the cached value is used
instead.

**10. No place for per-device outbound queues.**
zigbee-herdsman queues requests for sleeping end devices and sends them on their next check-in
(`sendPolicy`, `implicitCheckin`). Here the concurrency limit is per frame for the whole adapter
(`adapter/queue.rs`), and nothing is per device. Sleepy devices miss commands, and nothing in the
architecture says where that feature would go. *(Step 10.1 moved the queue into the core
(`Link`): whole requests count against the limit and frames to one device go in order. Step
10.4 added herdsman's pending queue (`request/pending/`): requests to a sleeping device that
fail wait for it and go out when it is heard from; 10.5 answers the genPollCtrl check-in and
sends them while the device polls fast.)*

**11. "Services" are zigbee2mqtt extensions split across two layers.**
Availability publishes `<name>/availability` and HA publishes `<name>/action` and discovery topics.
These are zigbee2mqtt names, yet they live outside `z2m/`, with different access rules (`DeviceIo`
there, `Arc<Controller>` in `z2m/`). Each service repeats the same pattern by hand:
`Arc<Self>` + a mutex + a spawned event loop.

**12. Smaller Rust hygiene points.**
* Public fields on core types: `Config::settings`, `Registry::index`, every `DeviceRecord` field.
* Global state: the log layer's `OnceLock`s. (Fixed by step 4: `LogLevelControl`.)
* `assets/settings.schema.json` read relative to the working directory. (Fixed by step 4:
  `--assets`, shared with the web UI.)
* `settings_of` reads secret files with `std::fs` while holding the controller lock. (Fixed by
  step 4.)
* One 97k-line crate: a change in `herdsman/` recompiles the 64k lines of `crates/devices/`, and the
  layering can't be checked by the compiler.

### 3.3 Verdict

About 75 % of the code (`crates/devices/`, `protocol/`, `adapter/`, 72,600 lines) is sound and should
stay. The problems sit in the 22,600 lines that connect it: the controller, configuration,
persistence, events, services and the API layer. A rewrite would throw away the tested parts to fix
the glue. The recommendation is an incremental restructuring (section 6), in which each step keeps
all tests passing.

## 4. Target architecture

### 4.1 Principles

1. **Functional core, imperative shell.** Domain logic (converters, interview steps, group sync,
   availability decisions) is synchronous and free of I/O. A thin async shell does the I/O. The
   current `Action` design is the seed of this; extend it to the controller and the services.
2. **One owner per aggregate.** Each piece of state has one type that owns it and one small lock,
   or one task. No aggregate holds another's data. Reads return cheap immutable snapshots
   (`Arc<T>`), not deep clones.
3. **Parse at the boundary, types inside.** IEEE, network address, endpoint, cluster, group and
   setting values are newtypes or enums. herdsman's names and JSON shapes exist only in codecs and
   at the API.
4. **Compatibility is one module.** Topics, payload shapes, request names and error wording live in
   the API layer, as types. Lower layers return typed errors and events.
5. **Configuration is a value that changes.** Settings are an `Arc<Settings>` in a `watch` channel.
   Whether a setting needs a restart is declared on the field, and consumers re-read it.
6. **Everything bounded, with a policy per message class.** State messages coalesce to the latest
   value per topic. Notifications ("devices changed") coalesce to a version number. Log lines may be
   dropped. Requests are bounded per device.
7. **Structured concurrency.** Every long-lived task belongs to a tracker with a cancellation token.
   Shutdown follows an order, not a sleep.
8. **Layering enforced by Cargo.** Workspace crates make the dependency direction a compile error
   and speed up incremental builds.

### 4.2 Components

```mermaid
%%{init: {"flowchart": {"wrappingWidth": 480}}}%%
flowchart TB
    Transport["<b>transport</b><br/>MQTT · WebSocket + web UI"]
    Api["<b>z2m-api</b>: compatibility<br/>request router · typed DTOs · ApiError wording<br/>publisher: output modes, debounce, throttle, filters<br/>Home Assistant discovery"]
    App["<b>app</b>: API independent<br/>Entities: names, options, groups<br/>StateCache · Settings watch<br/>extensions: availability, OTA, group sync, polls"]
    Core["<b>zigbee-core</b><br/>Network: devices, groups, IEEE / NWK indexes<br/>RequestEngine: correlation, per-device queues<br/>interview · configure · Action executor"]
    Devices["<b>devices</b><br/>definitions · converters · Rhai"]
    Adapter["<b>adapter</b><br/>EZSP · ZNP"]
    Storage[("<b>storage</b><br/>database.db · state-v2.json<br/>configuration.yaml")]
    Proto["<b>protocol</b><br/>ZCL · ZDO · OTA codecs"]

    Transport <-->|messages| Api
    Api -->|requests| App
    App -.->|AppEvent| Api
    App -->|commands, Actions| Core
    Core -.->|CoreEvent| App
    Core --> Devices
    Core --> Adapter
    App --> Storage
    Core --> Storage
    Devices --> Proto
    Adapter --> Proto
```

Solid arrows are calls (the dependency direction), dotted arrows are events flowing back up.

| Component | Owns | Does not know |
|---|---|---|
| `protocol` | codecs, generated cluster tables, `Ieee` and the other shared types; used by `devices` and `adapter` | anything stateful, any adapter |
| `adapter` | coordinator I/O, startup strategy, backup | devices, names |
| `devices` | definitions, converters, Rhai engine, `Action` | I/O, settings files |
| `zigbee-core` | `Network` (devices and groups by `Ieee` / `Nwk` / `GroupId`), `RequestEngine`, interview, configure, `Action` execution; emits typed `CoreEvent`s | friendly names, `configuration.yaml`, JSON state, MQTT |
| `app` | `Entities` (names, options, group membership as the user sees it), `StateCache`, `Settings`, extensions (availability, OTA, optimistic groups, polls); emits `AppEvent`s | topics, payload shapes, zigbee2mqtt wording |
| `z2m-api` | topics, request routing, typed DTOs, `ApiError` wording, publish pipeline (output modes, debounce / throttle / filter), HA discovery | frames, retries, ZCL encoding |
| `transport` | MQTT and WebSocket connections | topics beyond `base_topic` |
| `storage` | file formats, mapping between domain types and file DTOs, write scheduling | business rules |

Planning found that `devices` uses the device records in 33 files, so the records must sit below
it: [migration.md](migration.md) D2 proposes a `model` crate for them, with the write scheduling in
`app`.

The rule of thumb from CLAUDE.md carries over with one more level. Zigbee mechanics go in
`zigbee-core`. Behaviour that would be the same under any API (names, state cache, availability,
OTA, group sync) goes in `app`. zigbee2mqtt specifics go in `z2m-api`.

### 4.3 Key designs

#### Domain types and the network model (problems 2, 3, 4)

```rust
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ieee(u64);          // Display / FromStr: "0x00124b0011223344"
pub struct Nwk(u16);
pub struct EndpointId(u8);
pub struct GroupId(u16);

pub enum InterviewState { Pending, InProgress, Successful, Failed } // one field, not two
pub enum PowerSource { Mains, Battery, Dc, /* .. */ Unknown }

pub struct Network {
    devices: HashMap<Ieee, Arc<Device>>,   // snapshots: readers clone the Arc
    by_nwk: HashMap<Nwk, Ieee>,
    groups: BTreeMap<GroupId, Arc<Group>>,
    changes: ChangeSet,                    // which stores must be written, and how urgently
}

impl Network {
    pub fn device(&self, ieee: Ieee) -> Option<Arc<Device>>;
    pub fn by_nwk(&self, nwk: Nwk) -> Option<Arc<Device>>;
    /// Copy-on-write (`Arc::make_mut`). `change` says how urgently the database must be written.
    pub fn update<R>(&mut self, ieee: Ieee, change: Change, f: impl FnOnce(&mut Device) -> R) -> Option<R>;
}

pub enum Change { Structural, Volatile }   // interview / bind vs last_seen / attribute cache
```

`storage` maps `Device` to and from the `database.db` DTO (today's `DeviceRecord`, `extra` fields
included), so the format stays byte-compatible while the model becomes typed. Converters keep
herdsman names: the `Meta` given to them names attributes at the call, not in storage.

#### Persistence by change class (problem 3)

| Store | Change | Written |
|---|---|---|
| `configuration.yaml` | any | right away, as today |
| `database.db` | `Structural` (join, interview, bind, rename of a group) | debounced, about 1 s |
| `database.db` | `Volatile` (`last_seen`, attribute cache) | every 5 minutes, like herdsman's `databaseSave` |
| `state-v2.json` | any | `cache_state_save_interval` |
| all | | at shutdown |

A store is marked dirty only by an explicit `Change`, never by taking a mutable reference.

#### Settings as a watched value (problem 5)

```rust
#[derive(EnvOverride, RequiresRestart)]  // step 4: a second derive next to EnvOverride
pub struct AdvancedSettings {
    pub log_level: LogLevel,                // live: no flag, as in zigbee2mqtt's schema
    pub last_seen: LastSeen,                // Disable | Iso8601 | Iso8601Local | Epoch
    #[restart] pub channel: u8,
    // ..
}

pub struct SettingsHandle { tx: watch::Sender<Arc<Settings>> }
```

* `bridge/request/options` computes the new `Settings` and sends it. `restart_required` comes from
  the restart flags along each changed path; as in zigbee2mqtt's schema check, a flag on an object
  covers its fields ([migration.md](migration.md), step 4 and D1). `LIVE_SETTINGS` goes away.
* Consumers hold a `watch::Receiver` and read `borrow()` where they use a value, or react to
  `changed()` (availability timers, poll intervals, the log filter).
* A test checks the `#[restart]` attributes against `requiresRestart` in zigbee2mqtt's
  `settings.schema.json`. The schema itself can't be embedded: it is GPL-3.0 and fetched at deploy
  time, so the flags are declared in Rust.

The raw YAML document stays inside the config store, where it belongs.

#### Events: typed, layered, bounded (problems 1, 6)

* `CoreEvent` (zigbee-core → app): `AttributeReport { ieee, endpoint, cluster, attrs }`,
  `Command { .. }`, `Joined`, `Announced`, `Left`, `InterviewChanged`, `DeviceChanged(Ieee)`.
  No friendly names, no JSON state.
* `AppEvent` (app → api): `StateChanged { entity, update }`, `EntityRenamed`, `EntityRemoved`,
  `Availability { entity, online }`, and so on.
* **Notifications that only say "something changed"** (devices, groups, info) become version
  counters in `watch` channels. The publisher waits for a change, waits a short moment, then
  publishes one snapshot. An interview then republishes `bridge/devices` once, not five times, and
  a slow consumer costs no memory.
* **Per-entity state** is delivered latest-value-wins when a consumer lags, so the newest state is
  never lost.
* **Discrete events** (`bridge/event`, OTA frames, request responses) go through bounded channels;
  a full channel is logged with the subscriber's name.

#### Request engine with per-device queues (problems 6, 10)

```text
RequestEngine
 ├─ Correlation    (sequence numbers, pending ZDO / ZCL responses: today's `Requests`)
 ├─ DeviceQueue    per Ieee: FIFO, at most N in flight per device,
 │                 for sleeping end devices: hold until check-in (herdsman sendPolicy)
 └─ AdapterLimit   requests in flight on the coordinator (herdsman's `concurrent`,
                   counted per request as herdsman does, not per frame)
```

Requests to one device are ordered. Commands for a sleeping device wait for its check-in instead
of timing out. `adapter_concurrent` gets herdsman's meaning (whole requests). Retries and timeouts
become typed policies instead of literals.

#### `Action`: a small core plus continuations (problem 9)

* Split the enum into a **core instruction set** that the executor implements:
  `Zcl`, `Sequence`, `Try`, `Retry`, `If(Condition)`, `Delay`, `Timer`, `CancelTimers`, `Publish`,
  `SetDeviceField`, `Fail`.
* Vendor and herdsman idioms (`ScaledReporting`, `ReadInBatches`, `EnsureIasEnrollment`,
  `IfFirmware`) become **constructors that expand into core actions** when the definition is
  compiled. The executor stops growing with every vendor.
* Add a **continuation** for data-dependent flows, keeping converters pure:

  ```rust
  Action::ReadThen(Box<ReadThen>)  // crates/devices/src/action/then.rs (step 11.2, done)
  pub struct ReadThen {
      read: ZclAction, options: ZclOptions,
      then: Continuation,   // native fn or Rhai closure: (values, &Meta) -> Result<SetResult>
      on_failure: ReadFailure, // Fail | Continue (no values)
      group: GroupRead,        // Multicast (no values) | Member
      endpoint: Option<u8>,    // the default endpoint of the continuation's actions
  }
  ```

  This covers herdsman converters that `await endpoint.read(..)` before deciding (`onLevel`,
  state after `brightness_move: stop`). It replaces the cached-value workarounds the README lists.
  The continuation returns state as well as actions, and `execute` / `execute_on` return that
  state so the `/set` publishes it like the converter's own.

#### Extensions instead of services (problem 11)

```rust
pub trait Extension: Send + 'static {
    fn name(&self) -> &'static str;
    fn on_event(&mut self, event: &AppEvent, cx: &mut Context<'_>);
    fn on_settings(&mut self, _settings: &Settings, _cx: &mut Context<'_>) {}
}
// Context: snapshots of entities / state, `execute(action)`, `publish(update)`,
// `spawn(..)` tracked under the extension, timers keyed by the extension.
```

Each extension owns its state (`&mut self`, no mutexes) and runs in one task driven by a host. The
host routes events, settings changes and timer expiries to it. Availability, OTA, optimistic group
sync and polls move to `app`. The parts that are zigbee2mqtt topics (availability topic names, HA
discovery) are rendered by `z2m-api` from `AppEvent`s.

#### The API layer: typed DTOs and one error vocabulary (problems 7, 8)

```rust
#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("Device '{0}' does not exist")]           DeviceNotFound(String),
    #[error("Invalid payload")]                        InvalidPayload,
    #[error("Publish '{verb}' '{key}' to '{name}' failed: 'Error: {cause}'")]
    PublishFailed { verb: Verb, key: String, name: String, cause: String },
    // ..
}

impl ApiError {
    pub fn from_core(e: &CoreError, names: &Entities) -> Self;   // the only place wording is chosen
}

// handlers: typed in, typed out; one adapter does parse, response envelope and transaction
async fn permit_join(api: &Api, req: PermitJoin) -> Result<PermitJoinResponse, ApiError>;
static BRIDGE_REQUESTS: &[(&str, Handler)] = &[("permit_join", handler(permit_join)), /* .. */];
```

`bridge/devices`, `bridge/info`, `bridge/groups` and events become `#[derive(Serialize)]` structs.
Snapshot tests compare them with payloads captured from zigbee2mqtt. A REST or other API would be a
sibling crate of `z2m-api`, reusing `app` as it is.

#### Bus and transports (problem 4)

```rust
pub struct Published {
    pub topic: Arc<str>,
    pub payload: Arc<RawValue>,   // serde_json `raw_value` is already enabled
    pub delivery: Delivery,       // retain, QoS, expiry
    pub scope: Scope,
}
// broadcast::Sender<Arc<Published>>: one allocation per message, not one per subscriber
```

The WebSocket writes `{"topic":..,"payload":<raw>}` by embedding the raw payload, without parsing
it. The retained cache stores the same `Arc`s.

#### Lifecycle (problem 6)

* A `TaskTracker` and a `CancellationToken` (`tokio-util`) at the root, a child token per
  component.
* Shutdown order (zigbee2mqtt's `Controller.stop`, as built in step 6):
  1. stop accepting requests and wait for those in flight (5 s); the WebSocket clients get
     `bridge/state` offline and are closed;
  2. cancel the extensions;
  3. write the state file;
  4. flush the snapshots and publish `bridge/state` offline;
  5. send what is on the bus and disconnect MQTT;
  6. permit join off, coordinator backup, the core's tasks cancelled, the database written.
* A restart (`bridge/request/restart`) runs the same sequence before `exec`.

#### Errors in general

`thiserror` enums per crate (`AdapterError`, `CoreError`, `DefinitionError`, `ConfigError`), with
`anyhow` only in `runtime.rs` / `main.rs` and for context on startup failures. A timeout, an unknown
device or a ZCL status becomes a variant that code can match on. The `OnStatus` / `Retry` actions
use the same variants.

## 5. How the features fit

| Feature (today: gap or limitation) | Where it goes |
|---|---|
| `filtered_attributes`, `filtered_cache`, `filtered_optimistic` | `z2m-api` publisher, per entity, reading device options live from `Settings` |
| `debounce`, `throttle` (done) | `App::publish_received` (`crates/app/src/receive/`): the cache is updated at once, the state events are held back, so every subscriber sees the same states |
| Commands to sleeping end devices | `zigbee-core` `DeviceQueue` (check-in delivery) |
| Settings zigbee2mqtt applies live (OTA, `map_options`, `health.reset_on_check`, logging, poll intervals) | the `Settings` watch, read where the value is used or on `changed()` |
| `log_namespaced_levels` (done), `log_debug_namespace_ignore` | the log layer, configured from the `Settings` watch (tracing targets per namespace) |
| Converters that await a read | `Action::ReadThen` |
| `meta.overrideHaDiscoveryPayload` | a definition hook returning a JSON patch, applied in `z2m-api` discovery |
| Route discovery, network address check and association table rewrite in the Z-Stack recovery | `adapter::znp::send`, once zigbee-znp has the MT commands (the retries themselves are in each adapter's send, step 10.2) |
| Green Power devices (done) | `crates/zigbee/src/green_power/`: the frame path and the sink's commands; `protocol::green_power`: codecs and crypto; `devices`: `generic_green_power()`, `ieee_addr` fingerprints |
| A second API (REST, Matter bridge) | a crate next to `z2m-api`; `app` and below unchanged |
| More devices | unchanged: Rhai scripts, `migrate-converter` skill |

## 6. Migration plan

Each step ships on its own, keeps `cargo test` green, and removes one class of problem. They are
ordered by value over risk. Step 0 is the coalescing of section 8. The detailed plan, with sub-steps,
call sites, risks and tests per step, and the decisions still needed, is in
[migration.md](migration.md).

| # | Step | Done when |
|---|---|---|
| 0 | **Coalesce `bridge/devices`, `bridge/groups`, `bridge/definitions`, `bridge/info`** (section 8) | an interview gives one `bridge/devices`; snapshots precede their `bridge/event` / `bridge/response` |
| 1 | **Persistence by change class.** `Change::{Structural, Volatile}`, no dirty flag on mutable access, volatile writes every 5 minutes | an idle network with reporting devices writes `database.db` at most every 5 minutes; a join is written within seconds |
| 2 | **`Ieee` / `Nwk` / `GroupId` newtypes end to end**, `HashMap` indexes in `Database`, numeric endpoint keys in memory (string keys only in the DTO) | no `ieee: &str` outside parsing and serialisation; the `database.db` round-trip test passes |
| 3 | **Typed errors.** `CoreError` in `herdsman/`, `ApiError` in `z2m/`; zigbee2mqtt wording only in `ApiError` | `grep "does not exist" src/herdsman` is empty |
| 4 | **Settings watch + `#[restart]`**; enums for `last_seen`, `log_level` | `LIVE_SETTINGS` deleted; every setting zigbee2mqtt leaves live applies without restart; restart flags match its schema |
| 5 | **Split the controller's state.** `Network`, `Entities` (names, options, from `Config`), `StateCache` as separate types; device snapshots as `Arc<Device>` | `Controller::inner` no longer holds `Config`; the incoming hot path clones no `DeviceRecord` |
| 6 | **Bounded, coalescing events and `Arc<Published>` with `RawValue`** | no unbounded channel outside the log layer; one `bridge/devices` publish per interview |
| 7 | **`Extension` host**; port availability, OTA, HA and group sync one at a time | no service holds `Arc<Controller>` or a mutex for its own state |
| 8 | **Typed API DTOs and the request router table** | `json!` in `z2m/` only in tests; snapshot tests for `bridge/devices`, `bridge/info`, `bridge/groups` |
| 9 | **Workspace crates**: `protocol`, `adapter`, `devices`, `core`, `app`, `z2m-api`, `transport` | the dependency direction is a compile error; a change in `z2m-api` does not rebuild `devices` |
| 10 | **`RequestEngine` with per-device queues** | a command to a sleeping end device is delivered on its next check-in |
| 11 | **Core `Action` set + continuations** | `ReadThen` used by the light converters the README lists; vendor variants expand at compile time |

Steps 1 to 4 are local changes with large payoffs and little risk. Step 5 is the pivot: once the
controller's state is split, steps 6 to 9 are mostly moving code. Steps 10 and 11 add capabilities
the current design has no place for.

## 7. Rejected alternatives

* **A multi-threaded runtime.** No workload is CPU-bound enough to need it (Rhai closures are
  short). It would cost memory (a stack per worker, contended allocator), make lock contention real
  and lose determinism. Keep `current_thread`, and `spawn_blocking` for the rare heavy work.
* **Actors for all controller state.** Every read would become a message and an `.await`, and
  snapshots harder. On one thread an uncontended mutex around a small aggregate costs almost
  nothing. Use actors only for I/O owners (adapter, MQTT, persistence) and extensions.
* **A rewrite.** Three quarters of the code is tested and correct, and the problems are in the glue.
* **SQLite or another database.** The data directory must stay usable by zigbee2mqtt, so
  `database.db` stays the format. The in-memory model can still be typed and indexed.
* **WASM or embedded JavaScript for converters.** More memory, and porting would stop being 1:1.
  Rhai with lazy compilation is the right trade.
* **Copying zigbee2mqtt's internal structure** (a herdsman controller and a zigbee2mqtt process
  talking through events). The API must match; the internals need not, and the layering in
  section 4 is simpler.

## 8. Decisions and open questions

### Decided

* **Request concurrency follows herdsman.** `adapter_concurrent` (and the family defaults: 16, or
  2 on Z-Stack older than 3.x.0) limits whole requests in flight, as herdsman's adapter queue does,
  not frames. The `RequestEngine`'s `AdapterLimit` implements that.
* **Send retries stay in the adapters.** Each family retries the way its herdsman adapter does
  (Ember on the NCP's send status, Z-Stack on `AF_DATA_CONFIRM`), inside its send future and so
  inside the request's place in the queue. Only the recovery after a missing response needs
  the core's response wait; `Link` asks the adapter (`Adapter::recover_unanswered`).
* **The converter store is keyed by `Ieee`.** herdsman's `globalStore` moves out of the `Registry`
  and lives next to the `StateCache` in `app`, as `HashMap<Ieee, ..>`. Forgetting a device then
  clears its record, state, converter store and timers in one place.
* **The crate split of section 4.2 stands**, including `protocol` as its own crate apart from
  `adapter`. `protocol` doesn't depend on any adapter: `devices` uses it in about 70 files and never
  touches `adapter/`, while `adapter` only needs a little of it (ZDO parsing, install-code hashing).
  Keeping them apart means:
  * `devices`, the 64k-line crate, builds without the adapters' dependencies (`zigbee2mqtt-rs-ezsp`,
    `zigbee-znp`, `tokio-serial`) and in parallel with them;
  * `devices` can't reach the adapter or the network by construction; its only I/O is the
    registry reading scripts;
  * the codecs can be tested and fuzzed alone.
* **`bridge/devices`, `bridge/groups`, `bridge/definitions` and `bridge/info` are coalesced.** A
  change starts a 100 ms window; when it ends, one snapshot of the current state is published.
  Changes within the window go out together. Implemented in `z2m/bridge/coalesce.rs` (step 0 of
  the migration).

  Why it is safe, checked against the sources:
  * **zigbee2mqtt 2.14.3** (`extension/bridge.js`) doesn't debounce. It publishes `bridge/devices`
    on every devices change, join, leave, interview, announce and network address change, always
    *before* the related `bridge/event`, and in request handlers before the `bridge/response`.
  * **windfront 2.15.1** (the web UI) replaces its lists with each payload (`store.setDevices`). It
    doesn't handle `bridge/event`, and no page reads the device list right after a response. The
    one thing it derives from consecutive snapshots is the "recent activity" feed (joined, left,
    network address changed). With coalescing it compares the snapshots at the edges of the
    window, so every net change still appears; only a change undone within the window (a join
    and a leave within 100 ms) never shows.
  * **Home Assistant** (core, December 2026) never reads `bridge/devices`. Its MQTT integration
    has no zigbee2mqtt-specific code. It subscribes to the discovery topics and publishes
    `homeassistant/status`, and no integration declares a zigbee2mqtt topic in its manifest
    (`homeassistant/generated/mqtt.py`). After discovery it only uses the topics named in the
    discovery configs: device state, `/set`, `<name>/availability`, and for the bridge device
    `bridge/state`, `bridge/info` (read as the latest value), `bridge/response/networkmap` and
    `bridge/request/*`.
  * Not checked: other consumers (Node-RED nodes, users' scripts). They still get a complete
    snapshot in every message.

  Rules:
  * **Fixed window.** The window starts at the first change and is not extended by later ones, so
    a steady stream of changes still publishes at least every 100 ms.
  * **zigbee2mqtt's order.** Pending snapshots are published before any `bridge/event` and before
    any `bridge/response`. An event that zigbee2mqtt precedes with `publishDevices()` (join,
    announce, interview, leave) marks the device list changed and publishes it right away, then the
    event.
  * **Nothing lost at shutdown.** Pending snapshots are published before `bridge/state` goes
    offline.

  Implementation (`z2m/bridge/coalesce.rs`):
  1. **Pending set.** Which of the four topics are stale, plus the end of the window, behind a
     small mutex on `Bridge`. `publish_stale()` takes them under the lock and publishes after
     releasing it.
  2. **One publisher task.** It replaced the plain event loop and `select!`s (biased, the end
     of the window first) over the end of the window, the outgoing responses and the controller
     events. The marks follow zigbee2mqtt's bridge extension:
     * `DevicesChanged` marks devices, info and definitions (`onDevicesChanged`). Before,
       `bridge/definitions` was only published at startup.
     * `GroupsChanged` marks groups; `ScenesChanged` marks devices and groups; `InfoChanged`
       and renames (`onEntityRenamed`) mark info.
     * `DeviceJoined`, `DeviceAnnounced`, `Interview` and `DeviceLeft` (the last one also marks
       groups and definitions) mark devices, publish the stale snapshots, then the
       `bridge/event` (`publish_event`).
  3. **Responses through the task** (`publish_response`). Before publishing a response, the task
     handles the controller events already queued (`try_recv`) and publishes the stale
     snapshots. The handler emitted its events before it returned, so the snapshot goes out
     before the response, as in zigbee2mqtt. Before, the response came first.
  4. **Shutdown.** `Running::stop` awaits `Bridge::flush()` before `publish_state(false)`. The
     flush goes through the task too, so events still queued are included. Without a running
     task (tests, or after it stopped) the caller publishes.

  Tests:
  * paused clock: three `DevicesChanged` within the window give one `bridge/devices`;
  * a steady stream of changes publishes at least every 100 ms;
  * `DeviceJoined` gives `bridge/devices` before `bridge/event`, without waiting for the window;
  * `bridge/definitions` is republished after a devices change;
  * pending snapshots are published at shutdown;
  * end to end in `tests/websocket_api.rs`: a request that changes a device (`device/options`)
    gives `bridge/devices` before its `bridge/response`.

### Open

The decisions D1 to D7 in [migration.md](migration.md#3-decisions-needed). Steps 0 to 3 need none
of them.
