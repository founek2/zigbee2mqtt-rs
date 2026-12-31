# zigbee2mqtt-rs: guide for writing code

A Rust reimplementation of zigbee2mqtt. Its behaviour (topics, payloads, error messages,
`database.db` and `configuration.yaml` formats) must match zigbee2mqtt / zigbee-herdsman, so
read the TypeScript you are porting before you write the Rust.

* **Device support** (definitions, converters, extends, vendor code; also for a device zigbee2mqtt
  doesn't have): use the `migrate-converter` skill. Its `references/native-code.md` covers the Rust under `crates/devices/src/`.
* **Everything else** (adapters, the core and the application, the extensions, the bridge
  API, transports): follow this file.

## 1. Layers

Dependencies only point down the list (`src/lib.rs` documents the same order). Each layer is a crate of the workspace, so the compiler enforces it; the root package only wires them together (`src/runtime.rs`, `main.rs`) and holds the binaries:

| Layer | Holds | Never |
|---|---|---|
| `crates/protocol` (`protocol::`) | pure ZCL / ZDO / OTA codecs, install codes, shared types (`protocol::types`), JavaScript semantics (`protocol::js`) | I/O, async, state |
| `crates/model` (`model::`) | typed `database.db` records (`model::database`, unknown fields kept in `extra`), shared helpers (`model::util`) | logic beyond record access |
| `crates/adapter` (`adapter::`) | the `Adapter` trait, EZSP and ZNP, `coordinator_backup.json` | Zigbee device logic, zigbee2mqtt names |
| `crates/devices/` (`devices::`, Rust in `crates/devices/src/`, scripts in `crates/devices/definitions/<brand>/`) | definitions, converters, `Action`s (data describing work) | executing actions, I/O |
| `crates/zigbee` (`zigbee::`) | `Zigbee` (zigbee-herdsman's part): the device database, interview, configure, requests, incoming frames and their converters, executing actions, group membership, timers, network scan, the coordinator backup | the application or anything above (a crate of its own, so it can't): names, options and state come through the `Host` trait; MQTT topics, zigbee2mqtt payload shapes |
| `crates/app` (`app::`, settings in `app::config`) | `App` (zigbee2mqtt's part below the API): names, options, settings, device and group state, groups, `set` / `get`, remove / rename, join policy, persistence, the events and the extensions' host (`Extension`, availability, OTA); it implements `Host` | Zigbee frames, `bridge/*` names, topics (an extension emits an `AppEvent`, `crates/api` publishes it) |
| `crates/api` (`api::`) | the zigbee2mqtt `bridge/*` API and device / group topics: parse the request, call `App` (names, options, state) or `app.zigbee()` (Zigbee work), shape the response; Home Assistant discovery (`homeassistant/`, zigbee2mqtt topics; an `Extension` the host runs like those in `crates/app`); the message bus (`api::bus`), the log forwarding (`api::log_layer`) and the log's outputs (`api::log_output`: console, file, syslog, each written on a thread of its own) | Zigbee logic (frames, retries, scans, ZCL encoding) |
| `crates/transport` (`transport::`) | MQTT and WebSocket, carrying bus messages | anything topic specific beyond `base_topic` |

`crates/sim` (`zigbee_sim::`) is beside the layers, for tests only: a simulated coordinator (EZSP,
Z-Stack, deCONZ) with simulated devices. It takes its ZCL and ZDO codecs from other crates, never from
`protocol`, so that a wrong encoding shows. What it simulates, and from which documents, is in
`crates/sim/docs/`.

**Rule of thumb:** if code would be the same with a different API on top (a REST API instead of
zigbee2mqtt topics), it belongs in `crates/zigbee` or `crates/app`, not `crates/api`; Zigbee work goes in `crates/zigbee`,
what needs names, options or state in `crates/app`. Examples: the network scan is
`Zigbee::scan_network`, and `crates/api/src/networkmap/` only renders it. Bind and unbind are
`Zigbee::bind_endpoint` / `bind_group`, and `crates/api/src/requests/bind.rs` only picks clusters and
names.

## 2. One implementation per concept

The most common mistake is a second copy of an existing mechanism, written for a new case
because extending the original looked harder. Copies drift. In one past case, a group executor
copied from the device executor silently ignored timers. **Extend the existing code instead:**

| Concept | The only place | Extend it by |
|---|---|---|
| Executing `Action`s (devices **and groups**) | `crates/zigbee/src/execute/` via `Zigbee::execute_on(&Target, ..)` | a new `Target` variant, or a `device_only(..)` arm for a step that makes no sense for the new case |
| Sending a frame, and every other queued adapter call (zigbee-herdsman's adapter queue: `adapter_concurrent`, frames to one device in order, a request keeps its place until its response) | `crates/zigbee/src/request/link.rs`: `Link` through `Zigbee::link()` (`request`, `send`, `multicast`, `permit_join`, ..); `send_frame` for a ready-made answer to a device. Never the `Adapter` directly | a `Link` method |
| Requests to sleeping devices (herdsman's pending queue: `sendPolicy`, `pendingRequestTimeout`, the implicit check-in) | `crates/zigbee/src/request/pending/`: every unicast ZCL request goes through `Zigbee::zcl_exchange`; `send_pending` sends what waits | |
| ZCL read / write encoding | `crates/zigbee/src/execute/zcl/resolve.rs`: `resolve_read` / `resolve_records` (write or report) | calling them for a new destination (unicast or group multicast) |
| Cluster specific commands of herdsman's table | `protocol::zcl::specific` (structs generated by `crates/protocol/build.rs`): `cluster_command(..)` in `crates/devices/` (`light::light_command(..)` for level / color commands with herdsman-converters' `optionalParams`), `ZclRequest::command(..)` in `core/`; `zcl::encode_command` only for names known at run time (Dev console, Rhai) | |
| Name → device / group / endpoint | `crates/api/src/entity.rs`: `resolve_entity`, `device_by_name`, `group_by_name`, `device_ref`, `resolve_endpoint` | a new `Entity` variant |
| Display name of a device ("Coordinator" or its friendly name) | `Zigbee::display_name` (`App::display_name` calls it) | |
| Request routing and payload parsing | `crates/api/src/requests/router.rs`: the `Request` trait, `route::<R>` in the area's table (`BRIDGE_REQUESTS`, `DEVICE_REQUESTS`, `GROUP_REQUESTS`); `payload.rs`: `Loose<T>`, `lenient` | a `#[derive(Deserialize)]` struct per request (a `#[serde(transparent)]` newtype when two requests share a payload) |
| Response envelope (`status`, `error`, `transaction`) and the shared response shapes | `crates/api/src/requests/mod.rs`: `response`; `Empty` (`{}`), `IdResponse` (`{id}`), `Renamed`, `EntityOptionsResponse` | a `#[derive(Serialize)]` struct next to the handler for a response of its own |
| zigbee2mqtt's error texts (responses and the `set` / `get` log lines) | `crates/api/src/error.rs`: `ApiError`, the core's and the application's errors mapped by `From<CoreError>` and `ApiError::publish`, the OTA extension's by `ApiError::ota` | a variant, and a line in its test |
| Errors of the public methods of `Zigbee` and `App` | `crates/zigbee/src/error.rs`: `CoreError` / `CoreResult`; a key of a `set` / `get` that failed is a `KeyError` with the registry's `ConvertError` | a variant, for a failure a caller must tell apart |
| Errors at the adapter crate's boundary (`adapter::start`, the `Adapter` methods) and of `Config`'s public methods | `crates/adapter/src/error.rs`: `AdapterError` / `AdapterResult`; `crates/app/src/config/error.rs`: `ConfigError` / `ConfigResult` (zigbee2mqtt's `settings.ts` texts; `Invalid` is what zigbee2mqtt refuses to start with). Inside each crate `anyhow` keeps the context; a typed error travelling in an `anyhow::Error` without added context comes back at the boundary. The core takes adapter errors with `AdapterError::into_anyhow`, `App` config errors through `From<ConfigError> for CoreError` | a variant, for a failure a caller must tell apart |
| zigbee2mqtt's messages when it refuses or fails to start | `src/failure.rs` | |
| Publishing `bridge/devices`, `bridge/groups`, `bridge/definitions`, `bridge/info` (coalesced), and the `bridge/event`s / `bridge/response`s that must follow them | `crates/api/src/bridge/coalesce.rs`: `mark` + `Snapshots`, `publish_event`, `publish_response` | |
| Device / group `set` / `get` | `crates/api/src/requests/mod.rs`: `set_get` → `App::set_on` / `get_on` / `set_group` / `get_group` | |
| `ZIGBEE2MQTT_CONFIG_*` overrides of settings | `crates/app/src/config/env.rs` (`EnvField`), `#[derive(EnvOverride)]` from `crates/derive/` | the derive on a new settings struct, an `EnvField` impl for a new value type |
| Settings that are `true` / `false` or an object | `crates/app/src/config/settings.rs`: `bool_or_object` + `Toggle` | implementing `Toggle` |
| A `configuration.yaml` of an older version (zigbee2mqtt's settings migration) | `crates/app/src/config/migration/`: `migrate_if_necessary`, the steps as data in `steps.rs` | |
| Settings whose value is one of the schema's names (`log_level`, `last_seen`, `output`) | `crates/app/src/config/values.rs`: an enum plus a `names!` line (`as_str`, `FromStr`, serde, ajv's `must be equal to one of the allowed values`) | |
| Settings liveness: read a setting where it is used, so a change applies right away | `App::settings()` (a `watch` of `Arc<Settings>`, `changed()` to react), `ExtensionCx::settings()` in extensions, `config.settings()` under the lock; never a copy taken at spawn | |
| The settings reference of the documentation site (`reference/settings`) | the doc comment of each settings field, written for users, with `#[derive(SettingsDoc)]` (`crates/derive/`) on the settings struct; `zigbee2mqtt-rs print-definition --settings` writes it, `crates/app/src/config/reference.rs` builds it and checks it against zigbee2mqtt's schema | a doc comment on the new field; `#[settings_doc(own)]` for a setting zigbee2mqtt doesn't have, `unsupported("..")` on the struct for one that is read but has no effect |
| Settings only `configuration.yaml` may set, not `bridge/request/options` (one of ours naming something on the machine, `frontend.package_dir`) | `#[derive(FileOnly)]` (`crates/derive/`), `crates/app/src/config/file_only.rs`; `Config::apply_options` refuses them | `#[file_only]` on the field |
| `restart_required` of `bridge/request/options`, `device/options`, `group/options` | `#[derive(RequiresRestart)]` (`crates/derive/`), checked against zigbee2mqtt's schema in `crates/app/src/config/restart.rs` | `#[restart]` on a field or struct that is read only at start (a flag on a struct covers its fields), a line in that test. `Config` returns the flag in `Changed { paths, restart }` and keeps it in `restart_required()` |
| An application (with its core) or a bridge for tests | `crates/zigbee/src/test_support.rs`: `test_core` (a core with a `TestHost`, which keeps what the core publishes; the core's tests use it), `crates/app/src/test_support.rs`: `controller_with`, `controller_in`, `on_adapter` on a simulated coordinator from `adapter::test_support` (the adapter's `test-support` feature: `znp::start`, `ezsp::start`; end-to-end tests in `crates/app/src/sim_tests/`, the whole binary in `tests/simulated_devices.rs`); `crates/api/src/bridge/test_support.rs`: `test_bridge` | |
| Converter context | `Meta::new(..).with_endpoint(..)`; in the core, `self.host().converter_context(target.entity()).meta(def, dev)` (options, state and the converters' store, which `App` reads under one lock; a group's for a group target) | |
| Bindings and configured reportings in the database | `EndpointRecord::record_bind` / `record_reporting` | |
| Device or group key (cached state, timers, scene owners) | `types::EntityId` | |
| Timers | `crates/zigbee/src/timers.rs`, keyed by `Target::entity()` (an `EntityId`) | |
| Writing a file (atomically, through `<path>.tmp`) | `model::util::FileWrite`: `write_async` from async code, `write` at startup | |
| Persisting `configuration.yaml`, state, database | `crates/app/src/persist.rs`: each store has `take_dirty` / `mark_dirty` (the database's through `Zigbee::take_dirty` / `mark_dirty`) | a `Store` variant |
| Changing a device or group record in `database.db` | `Database::update(ieee, Change, ..)` / `update_group`, `Zigbee::update_device(ieee, Change, ..)`: `Change::Structural` where herdsman calls `save()`, `Change::Volatile` for `last_seen` and the attribute cache. Readers get `Arc<DeviceRecord>` snapshots (`Zigbee::device`); `DeviceRecord` isn't `Clone`, and `update` copies a record only while a snapshot of it is held | |
| The adapter's byte stream (serial or `tcp://`) | `crates/adapter/src/port.rs`: `Port` | |
| The namespace of a log line (`bridge/logging`, console, file, syslog) and its level (`log_namespaced_levels`) | `crates/api/src/log_layer/`: `namespace_of`, the module path with the crate `zigbee2mqtt_rs_<name>` as `z2m::<name>` (`z2m::transport::mqtt`); `ns = ".."` on a line overrides it. The known namespaces are each crate's `LOG_MODULES` (`zigbee2mqtt_rs_derive::log_modules!()` in its `lib.rs`), collected by `log_modules()` in `src/runtime.rs` | a new crate that logs calls `log_modules!()` and is added to `log_modules()` |
| `/proc` readings | `crates/api/src/sysinfo.rs` | |
| JavaScript coercion, number formatting | `crates/protocol/src/js/mod.rs`, `crates/devices/src/number.rs` | |
| Serializing a published payload as zigbee2mqtt does (`stringify`: keys sorted, JavaScript numbers) | `crates/api/src/bus.rs`: `Bus::publish` sorts JSON through `js::stable_stringify`; `publish_verbatim` for the topics zigbee2mqtt writes with `JSON.stringify` (`bridge/state`, `bridge/health`, availability) | |
| Rendering `bridge/devices`, `bridge/groups`, `bridge/definitions` | `crates/api/src/bridge/snapshots.rs`, compared with zigbee2mqtt's by `snapshot_tests.rs` (the `bridge-snapshots` skill) | |
| Node `Buffer` reads / writes with its `RangeError`s (`writeUInt16BE`, ..) | `crates/protocol/src/js/buffer.rs`: `read_int`, `write_int`, `int_bytes` (`number_bytes` for an `f64`), `checked_int`, `read_big_int64`; Rhai `buffer::*` | |
| Typed reads / writes of converter payloads and JSON objects | `crates/devices/src/payload.rs`: `Fields` (`get_f64`, `get_str`, `get_bool`, `get_on_off`, ..), `PayloadExt::set` | a `get_*` method on `Fields` |
| The definition index (model, zigbee models, fingerprints) read from a script's text | `crates/devices/src/registry/literal.rs`: the build indexes the bundled scripts with it (`build.rs`); a directory's scripts (`--devices`, external definitions) are evaluated (`registry/loader.rs`). `index_read_from_text_matches_the_evaluated_scripts` compares both | |
| Rhai code shared by a vendor's scripts (`fzLocal` / `tzLocal` used by several definitions) | `crates/devices/definitions/<vendor>/base/<name>.rhai`, `import "<name>";` (`script/imports.rs`) | a function in the base module |
| `"ON"` / `"OFF"` values | `types::OnOff` (`FromStr` in any case, `as_str`, `From<bool>`, `Into<Json>`) | |

Before writing a helper, search for it:

```bash
grep -rn "pub fn\|pub(crate) fn\|pub(super) fn" crates/zigbee/src crates/app/src crates/api/src crates/model/src/util.rs
```

If what you need exists but is private to another module, move it to the nearest common parent
and make it `pub(super)` / `pub(crate)`. Don't copy it. If an existing function almost fits,
generalise it (take a `&Target` instead of an IEEE address, an enum instead of a bool) and
update its callers in the same change.

## 3. Types over JSON

* **Requests:** parse into a struct with `payload::parse`. Don't chain
  `p.get("x").and_then(Json::as_str)`. Flags that zigbee2mqtt reads loosely (`!!payload.force`)
  use `#[serde(deserialize_with = "lenient")]`. A string-or-number field is `Loose<String>`.
  A payload that may be a bare ID uses `parse_or(p, "id")`.
* **Records:** a structure that is stored or passed between layers gets a type (`BindRecord`,
  `ReportingRecord`, `Scan`, `GroupInfo`). `Json` is only for values whose shape really is
  open: converter payloads, device options, and fields kept verbatim for round-tripping.
* **Open payloads:** read them through `Fields` (`state.get_f64("brightness")`,
  `msg.data.get_on_off("state")`) and write with `p.set(key, value)`, not
  `.get(k).and_then(Json::as_f64)` chains or `json!` maps built by hand. Keys stay string
  literals, as in herdsman-converters, so a key greps to both sources.
* **IDs are typed below the text boundary:** an IEEE address is `types::Ieee` (`Copy`) from
  `adapter/` up to `crates/api`, not a `&str` or `String`. Parse text where it enters: a name from a
  request or topic with `Ieee::parse_exact` (zigbee2mqtt compares names as strings, so
  `0X00124B..` is not a device), a value from a file with `FromStr` / serde. A key that is a
  device or a group is `types::EntityId`. `configuration.yaml` keys, `passlist` and
  `blocklist` stay strings, as in zigbee2mqtt.
* **Closed sets are enums, not strings or bools:** `Verb`, `MapType`, `Target`, `Entity`,
  `BindTarget`, `OnOff`. Implement `FromStr` / `as_str` when the value comes from or goes to text.
* **Database:** a new field on a herdsman record needs its exact JSON name (`#[serde(rename)]`),
  and the round-trip test in `crates/model/src/database/mod.rs` must keep passing. A list that could hold a
  malformed entry is read with `known_records`: drop the entry and log a warning instead of
  failing the whole device.

## 4. The core and the application

* `Zigbee` (`crates/zigbee`) and `App` (`crates/app`) each own their mutable state behind one private,
  non-reentrant `parking_lot` mutex (the only mutex type; `clippy.toml` rejects
  `std::sync::Mutex`). The two locks are never held together. Read through
  `app.read(|v| ..)` (config, states) and `app.zigbee().read(|v| ..)` (database, permit join);
  a value that needs both is read in two steps. Change state only through intent-level methods
  (`rename_device`, `set_group_options`, ...): they set the dirty flags and emit events. The
  core emits a `CoreEvent` (or a `Changed` notice) through `Host::emit` / `Host::changed`, the
  only host methods it may call under its lock (they only queue); `App` emits an `AppEvent`.
  Subscribers get both, in order, as one `Event` from the application's `EventHub`.
* The state under each lock is split into aggregates whose methods are synchronous and take no
  lock. `Zigbee`: `db` (`Database`) and `session` (`Session`: interview and configure progress,
  permit join, the last joined device). `App`: `config` (`Config`: names, options, settings) and
  `states` (`StateCache`: device and group state, the converters' store, `elapsed`). New state
  goes into the aggregate it belongs to, with a unit test there, not into a loose field.
* The core never names the application. What it needs from above (friendly names, device
  options, state, publishing state, the join policy, a device that joined or left) goes through
  the `Host` trait (`crates/zigbee/src/host.rs`), which `App` implements. The core calls the host only
  outside its own lock, and the host never calls back into the core under the application's
  lock.
* Never call a `Zigbee` or `App` method from inside a `read` closure, or while holding a lock.
  It deadlocks. Collect the values you need first, then call.
* Never hold a lock across an `.await`.
* Each component spawns through its `model::tasks::Tasks` (the core and `App` share one; each
  extension, the bridge, its requests, the frontend and MQTT have their own), never a bare
  `tokio::spawn`, so `Running::stop` can cancel it and wait for it in zigbee2mqtt's order.
  `spawn` ends when the component is cancelled; `spawn_to_end` (a request in flight, a
  transport that disconnects on its own) is only waited for.
* Public methods return `CoreResult<T>`. A failure a caller must tell apart is a `CoreError`
  variant (`DeviceNotFound`, `Unsupported`, `Keys`); anything else is `CoreError::Other` with
  herdsman's text, `anyhow` context included. No zigbee2mqtt wording here: lookups by name
  (`resolve_device`, `resolve_group`) return `Option`, and `crates/api` words the error with the name
  the request gave.
* A device that leaves or is removed is forgotten in one place, `App::forget`: it clears the
  application's aggregates (`StateCache::forget`), then calls `Zigbee::forget` (database record
  and memberships, `Session::forget`, timers, the generated definition). New per-device state
  is cleared there, through its aggregate's `forget`, and checked in
  `app::tests::forget_leaves_nothing_behind` (and the core's part in `zigbee::tests::forget_leaves_nothing_behind`). New per-group state, timers included, must be
  cleared in `App::remove_group` (`Zigbee::forget_group` for the core's part).
* Neither knows about topics. To make the bridge republish something, emit an event or call
  `notify_devices_changed`, never the bus.
* Extensions and `crates/api` get notified through `App::subscribe(name)` (an extension through
  `Extensions::start`). Don't add callbacks into the core or `crates/app`. Each subscriber has a
  bounded queue (`crates/app/src/events/queue.rs`), so emitting
  never waits and may happen under a lock. A subscriber that falls behind gets repeated
  notifications once and, beyond 256 queued events, only an entity's latest state; a new event
  variant must be placed in one of those classes (`Kind::of`). No unbounded channel outside
  the log path and the adapter.
* Files are never written under a lock. A store builds its `FileWrite`s in `take_dirty`, and
  `App::persist` writes them after releasing the locks. A `Config` change or a structural
  database change wakes the persistence, so it is written right away.

## 5. The runtime is single threaded

`main` runs Tokio's `current_thread` runtime. Everything shares one thread, including the
adapter's ASH / ZNP acknowledgements, which time out within about a second. So on async paths:

* No blocking I/O: no `std::fs`, no blocking HTTP (`ureq`), no `std::thread::sleep`. Use
  `tokio::fs`, `FileWrite::write_async`, or `tokio::task::spawn_blocking`. Plain `std::fs` is
  fine at startup, before the adapter runs, and in tests.
* No long CPU work (large serialisation loops, compiling many scripts) without
  `spawn_blocking`.
* Never `block_in_place` or `Handle::block_on`; they panic on this runtime.
* Tests use `#[tokio::test]` (also single threaded), never `flavor = "multi_thread"`. A test
  that waits for a timer, a timeout or a pause (zigbee2mqtt's intervals, retries) runs on a
  paused clock, `#[tokio::test(start_paused = true)]`, so it takes no real time; assert the
  timing with `tokio::time::Instant`. Real waits belong only where the time passes in another
  process (`tests/websocket_api.rs`, `tests/simulated_devices.rs`).
* A fixed pause between steps (herdsman's `wait(..)`) or a polling interval is scaled with
  `protocol::pace::Pace`: `self.pace().of(PAUSE)` in the core, `ExtensionCx::pause` in an
  extension, the `pace` an adapter is started with. Users get zigbee2mqtt's lengths; the tests
  that start the program pass `--pause-scale 0.02`. Timeouts aren't scaled.
* Spawn through the component's `Tasks` (section 4), not `tokio::spawn`; only the adapter's
  own tasks and the log path are untracked.

## 6. The bridge API (`crates/api`)

A new `bridge/request/<area>/<name>`:

1. Add a line `("<area>/<name>", route::<Payload>)` to the area's table (`BRIDGE_REQUESTS`,
   `DEVICE_REQUESTS` or `GROUP_REQUESTS`) in `crates/api/src/requests/`. A new area gets a new file
   and table there.
2. Write the handler as `impl Request for Payload` (`router.rs`): the payload is a
   `#[derive(Deserialize)]` struct, parsed before `handle` runs (`BARE` names the field a bare
   string or number fills, where zigbee2mqtt allows one); `async fn handle(self, b: &Bridge)
   -> Result<Self::Response>` (`requests::Result`, whose error is `ApiError`) resolves entities
   through `entity.rs`, makes one or two calls to `App` or `app.zigbee()`, and returns the
   response data: a `#[derive(Serialize)]` struct, or a shared one from `requests/mod.rs`.
   Values zigbee2mqtt leaves `undefined` (an echoed key the request didn't give) are `Option`s
   with `skip_serializing_if`.
3. Keep error messages exactly as zigbee2mqtt words them (`Device '{x}' does not exist`,
   `Invalid payload`), as `ApiError` variants in `crates/api/src/error.rs`, grouped by the zigbee2mqtt
   file they come from. The frontend and users' scripts match on them. The one intended
   exception: an error thrown by a device script (Rhai `throw`) keeps Rhai's wrapper
   (`Runtime error: <message> @ '<file>' (line …)`), which points to the script. Pass it on as
   it is; don't strip it.
4. If the handler needs Zigbee work that doesn't exist yet, add a `Zigbee` method in
   `crates/zigbee` (or an `App` method in `crates/app` when it needs names, options or state). Handlers
   stay short (under ~60 lines). A long one usually hides core logic.
5. Add a test: unit tests next to pure helpers, and an end-to-end case in
   `tests/websocket_api.rs` for new request / response shapes. Each of those tests starts the
   server binary and runs on the real clock: test timing and retries in-process on a paused
   clock instead, and give a request that waits seconds (the network map) a test of its own, so
   it runs in parallel with the others.
   A change to `bridge/info`, `bridge/devices`, `bridge/groups` or `bridge/definitions` must
   keep `bridge_snapshots_match_zigbee2mqtt` passing (the `bridge-snapshots` skill).

## 7. Adapters (`crates/adapter`)

* Everything the rest of the program needs from a coordinator goes through the `Adapter` trait.
  Incoming traffic arrives as `AdapterEvent`s.
* Adapters don't queue: herdsman's adapter queue is the core's `Link`. An adapter's send future
  covers what herdsman runs inside `queue.execute`, except the response wait (send retries, a
  pause after a group frame), so it runs within the core's job. What herdsman does when the
  response doesn't come is `Adapter::recover_unanswered`, which `Link::request` calls. A failed
  delivery the coordinator reports only after it accepted the frame (EmberZNet) is the
  `Delivery` that `send_unicast` returns: `Link::request` then stops waiting. Nothing outside
  the `adapter` crate may name EZSP or ZNP types (the root package doesn't depend on `rsezsp`
  or `zigbee-znp`).
* A lost port (serial device unplugged, TCP connection closed) is `AdapterEvent::Disconnected`,
  sent once before the adapter stops. The app then stops with an error, like zigbee2mqtt, and
  its supervisor restarts it. `NetworkDown` is for a stack that reports its network down while
  the port still works. Don't add reconnect loops inside an adapter.
* Each family mirrors its zigbee-herdsman adapter: `ezsp/` (`startup.rs`, `actor.rs`,
  `commands.rs`) and `znp/` (`startup/`, `nv.rs`). Shared behaviour goes in the crate's `lib.rs` or
  `backup.rs`, not into one family for the other to copy.
* Startup decisions that can destroy a network (form, restore) follow herdsman's strategy
  exactly and are covered by the `sim_tests.rs` of the family.
* When the simulator (`crates/sim`) refuses or lacks something a test needs, extend it there, from
  the protocol's document. Don't add a workaround for it to an adapter, and don't weaken the test.

## 8. Size, visibility, lints

* Files stay under ~500 lines and functions under ~80. When a file grows past that, turn
  `x.rs` into `x/mod.rs` plus one file per concern. `mod.rs` keeps the types and the public
  API, and the submodules are named by what they hold (`groups/{members,sync,set_get}.rs`).
* Use the smallest visibility that compiles. Struct fields are private by default; expose
  methods, not fields (`MqttStats`).
* No `unwrap()` outside tests; `expect` only for real invariants, with the reason. Narrowing
  casts use `try_from`. `#[expect(..)]` always carries a `reason`. Log with `tracing`, never
  `println!`.
* A changed behaviour gets a test that pins zigbee2mqtt's behaviour, using values taken from
  its source or tests, not from your own output.

## 9. Before you're done

```bash
cargo fmt --check
cargo clippy --workspace --all-targets    # 0 warnings
cargo nextest run --workspace             # every test in its own process, binaries in parallel
cargo test --workspace --doc              # the doctests, which nextest doesn't run
```

Run the tests with nextest (`cargo install cargo-nextest`): `.config/nextest.toml` limits how
many servers of `tests/websocket_api.rs` and `tests/simulated_devices.rs` start at once. One crate
or test while iterating:
`cargo nextest run -p zigbee2mqtt-rs-devices <name filter>`. Plain `cargo test` runs the test
binaries one after another and is several times slower.

When you need test coverage, use cargo-llvm-cov (`cargo install cargo-llvm-cov`), not
cargo-tarpaulin, which doesn't seem to be maintained: `cargo llvm-cov nextest --workspace`.
Coverage shows what isn't tested; it isn't a target, test what is essential.

Then review your diff against section 2. Did you add a function, struct or `match` that does
what an existing one does for a different case (device vs group, MQTT vs WebSocket, bind vs
unbind)? If so, merge them before finishing.

## 10. Commit messages

Conventional commits, `type(scope): what changed` (`feat`, `fix`, `perf`, `docs`, `refactor`,
`test`, `ci`, `chore`; `!` or `BREAKING CHANGE:` for a breaking change). The subjects become the
release notes: the rules are in [CONTRIBUTING.md](CONTRIBUTING.md#commit-messages).
