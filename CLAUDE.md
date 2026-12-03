# zigbee2mqtt-rs: guide for writing code

A Rust reimplementation of zigbee2mqtt. Its behaviour (topics, payloads, error messages,
`database.db` and `configuration.yaml` formats) must match zigbee2mqtt / zigbee-herdsman, so
read the TypeScript you are porting before you write the Rust.

* **Device support** (definitions, converters, extends, vendor code): use the
  `migrate-converter` skill. Its `references/native-code.md` covers the Rust under `src/devices/`.
* **Everything else** (adapters, herdsman, the bridge API, services, transports): follow this
  file.

## 1. Layers

Dependencies only point down the list (`src/lib.rs` documents the same order):

| Layer | Holds | Never |
|---|---|---|
| `protocol/`, `types.rs` | pure ZCL / ZDO / OTA codecs, shared enums | I/O, async, state |
| `database.rs` | typed `database.db` records (unknown fields kept in `extra`) | logic beyond record access |
| `adapter/` | the `Adapter` trait, EZSP and ZNP, `coordinator_backup.json` | Zigbee device logic, zigbee2mqtt names |
| `devices/` | definitions, converters, `Action`s (data describing work) | executing actions, I/O |
| `herdsman/` | `Controller`: the device database, interview, requests, executing actions, groups, state, network scan | MQTT topics, zigbee2mqtt payload shapes, `bridge/*` names |
| `services/` | availability, OTA, Home Assistant discovery | using `Controller` directly: go through the `DeviceIo` trait |
| `z2m/` | the zigbee2mqtt `bridge/*` API and device / group topics: parse the request, call the controller, shape the response | Zigbee logic (frames, retries, scans, ZCL encoding) |
| `transport/` | MQTT and WebSocket, carrying bus messages | anything topic specific beyond `base_topic` |

**Rule of thumb:** if code would be the same with a different API on top (a REST API instead of
zigbee2mqtt topics), it belongs in `herdsman/`, not `z2m/`. Examples: the network scan is
`Controller::scan_network`, and `z2m/networkmap/` only renders it. Bind and unbind are
`Controller::bind_endpoint` / `bind_group`, and `z2m/requests/bind.rs` only picks clusters and
names.

## 2. One implementation per concept

The most common mistake is a second copy of an existing mechanism, written for a new case
because extending the original looked harder. Copies drift. In one past case, a group executor
copied from the device executor silently ignored timers. **Extend the existing code instead:**

| Concept | The only place | Extend it by |
|---|---|---|
| Executing `Action`s (devices **and groups**) | `herdsman/execute/` via `Controller::execute_on(&Target, ..)` | a new `Target` variant, or a `device_only(..)` arm for a step that makes no sense for the new case |
| ZCL read / write encoding | `execute/zcl.rs`: `resolve_read` / `resolve_write` | calling them for a new destination (unicast or group multicast) |
| Name → device / group / endpoint | `z2m/entity.rs`: `resolve_entity`, `device_ref`, `resolve_endpoint` | a new `Entity` variant |
| Display name of a device ("Coordinator" or its friendly name) | `Controller::display_name` | |
| Request payload parsing | `z2m/requests/payload.rs`: `parse`, `parse_or`, `Loose<T>`, `lenient` | a `#[derive(Deserialize)]` struct per request |
| Response envelope (`status`, `error`, `transaction`) | `z2m/requests/mod.rs`: `response` | |
| Device / group `set` / `get` | `z2m/requests/mod.rs`: `set_get` → `Controller::set_on` / `get_on` / `set_group` / `get_group` | |
| Settings that are `true` / `false` or an object | `config/settings.rs`: `bool_or_object` + `Toggle` | implementing `Toggle` |
| Converter context | `Meta::new(..).with_endpoint(..)` | |
| Bindings and configured reportings in the database | `EndpointRecord::record_bind` / `record_reporting` | |
| Timers | `herdsman/timers.rs`, keyed by `Target::timer_owner()` | |
| Writing a file (atomically, through `<path>.tmp`) | `util::FileWrite`: `write_async` from async code, `write` at startup | |
| Persisting `configuration.yaml`, state, database | `herdsman/persist.rs`: each store has `take_dirty` / `mark_dirty` | a `Store` variant |
| The adapter's byte stream (serial or `tcp://`) | `adapter/port.rs`: `Port` | |
| `/proc` readings | `sysinfo.rs` | |
| JavaScript coercion, number formatting | `js.rs`, `devices/number.rs` | |

Before writing a helper, search for it:

```bash
grep -rn "pub fn\|pub(crate) fn\|pub(super) fn" src/herdsman src/z2m src/config src/util.rs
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
* **Closed sets are enums, not strings or bools:** `Verb`, `MapType`, `Target`, `Entity`,
  `BindTarget`. Implement `FromStr` / `as_str` when the value comes from or goes to text.
* **Database:** a new field on a herdsman record needs its exact JSON name (`#[serde(rename)]`),
  and the round-trip test in `database.rs` must keep passing. A list that could hold a
  malformed entry is read with `known_records`: drop the entry and log a warning instead of
  failing the whole device.

## 4. The controller

* `Controller` owns all mutable state behind one private, non-reentrant `parking_lot` mutex
  (the only mutex type; `clippy.toml` rejects `std::sync::Mutex`). Read through
  `controller.read(|v| ..)`. Change state only through intent-level methods (`rename`,
  `set_group_option`, ...): they set the dirty flags and emit `ControllerEvent`s.
* Never call a `Controller` method from inside a `read` closure, or while holding the lock in
  `herdsman/`. It deadlocks. Collect the values you need first, then call.
* Never hold the lock across an `.await`.
* New per-device state in the controller must be cleared in `Controller::forget_device`. New
  per-group state, timers included, must be cleared in `remove_group`.
* The controller doesn't know about topics. To make the bridge republish something, emit an
  event or call `notify_devices_changed`, never the bus.
* Services and `z2m/` get notified through `Controller::subscribe`. Don't add callbacks into
  `herdsman/`.
* Files are never written under the lock. A store builds its `FileWrite`s in `take_dirty`, and
  `Controller::persist` writes them after releasing the lock. A `Config` change wakes the
  persistence, so it is written right away.

## 5. The runtime is single threaded

`main` runs Tokio's `current_thread` runtime. Everything shares one thread, including the
adapter's ASH / ZNP acknowledgements, which time out within about a second. So on async paths:

* No blocking I/O: no `std::fs`, no blocking HTTP (`ureq`), no `std::thread::sleep`. Use
  `tokio::fs`, `FileWrite::write_async`, or `tokio::task::spawn_blocking`. Plain `std::fs` is
  fine at startup, before the adapter runs, and in tests.
* No long CPU work (large serialisation loops, compiling many scripts) without
  `spawn_blocking`.
* Never `block_in_place` or `Handle::block_on`; they panic on this runtime.
* Tests use `#[tokio::test]` (also single threaded), never `flavor = "multi_thread"`.

## 6. The bridge API (`z2m/`)

A new `bridge/request/<area>/<name>`:

1. Route it in the area's dispatcher: `bridge_request`, `device_request` or `group_request`
   in `z2m/requests/`. A new area gets a new file in `z2m/requests/`.
2. Write the handler as `async fn x_request(&self, p: &Json) -> Result<Json>`: a typed payload,
   entity resolution through `entity.rs`, one or two controller calls, then the response
   data.
3. Keep error messages exactly as zigbee2mqtt words them (`Device '{x}' does not exist`,
   `Invalid payload`). The frontend and users' scripts match on them.
4. If the handler needs Zigbee work that doesn't exist yet, add a `Controller` method in
   `herdsman/`. Handlers stay short (under ~60 lines). A long one usually hides herdsman logic.
5. Add a test: unit tests next to pure helpers, and an end-to-end case in
   `tests/websocket_api.rs` for new request / response shapes.

## 7. Adapters (`adapter/`)

* Everything the rest of the program needs from a coordinator goes through the `Adapter` trait.
  Incoming traffic arrives as `AdapterEvent`s. Nothing outside `adapter/` may name EZSP or ZNP
  types.
* A lost port (serial device unplugged, TCP connection closed) is `AdapterEvent::Disconnected`,
  sent once before the adapter stops. The app then stops with an error, like zigbee2mqtt, and
  its supervisor restarts it. `NetworkDown` is for a stack that reports its network down while
  the port still works. Don't add reconnect loops inside an adapter.
* Each family mirrors its zigbee-herdsman adapter: `ezsp/` (`startup.rs`, `actor.rs`,
  `commands.rs`) and `znp/` (`startup/`, `nv.rs`). Shared behaviour goes in `adapter/mod.rs` or
  `backup.rs`, not into one family for the other to copy.
* Startup decisions that can destroy a network (form, restore) follow herdsman's strategy
  exactly and are covered by the `sim_tests.rs` of the family.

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
cargo clippy --all-targets    # 0 warnings
cargo test
```

Then review your diff against section 2. Did you add a function, struct or `match` that does
what an existing one does for a different case (device vs group, MQTT vs WebSocket, bind vs
unbind)? If so, merge them before finishing.
