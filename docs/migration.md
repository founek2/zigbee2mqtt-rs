# Migration plan

Status: plan (December 2026, zigbee2mqtt-rs 0.8.2). This is the detailed version of
[architecture.md, section 6](architecture.md#6-migration-plan). For each step it lists PR-sized
sub-steps, the call sites known today, what must stay compatible, the risks, the tests and the
documents to update. Counts and line numbers come from grep at the time of writing and will drift.

Contents:

1. [Ground rules](#1-ground-rules)
2. [Order and dependencies](#2-order-and-dependencies)
3. [Decisions needed](#3-decisions-needed)
4. [Steps](#4-steps): [0](#step-0-coalesce-bridge-snapshots) ·
   [1](#step-1-persistence-by-change-class) · [2](#step-2-identity-types) ·
   [3](#step-3-typed-errors) · [4](#step-4-settings-as-a-watched-value) ·
   [5](#step-5-split-the-controller) · [6](#step-6-bounded-events-shared-payloads-lifecycle) ·
   [7](#step-7-extensions) · [8](#step-8-typed-api) · [9](#step-9-workspace-crates) ·
   [10](#step-10-request-engine) · [11](#step-11-action-core-and-continuations)
5. [Coverage check](#5-coverage-check)

## 1. Ground rules

Every PR:

1. Passes `cargo fmt --check`, `cargo clippy --all-targets` (0 warnings) and `cargo test`.
2. **Either moves code or changes it, not both.** File splits, renames and crate extraction go in
   their own PR, so the diff reviews as a move.
3. Changes observable behaviour only where its step says so. Each such change gets a test pinned
   to values from the zigbee2mqtt / herdsman sources, and the README's known gaps are updated in
   the same PR.
4. Leaves the file formats as they are: the round-trip test in `database/mod.rs`,
   `config/tests.rs` (unknown keys survive, environment variables are not written) and the
   `state.json` import keep passing.
5. Updates CLAUDE.md, the skills (`.claude/skills/*`) and `docs/` in the same PR as the rule or
   path they describe.
6. **Replaces, doesn't add.** When a step brings a new mechanism, the old one is deleted within
   the same step. A shim may live between two PRs of one step. It is listed in the step, and the
   step's "done when" includes removing it.

## 2. Order and dependencies

```text
0 coalescing ──────────────────────────────┐
1 persistence ─┐                           ▼
2 identities ──┼──► 5 split controller ──► 6 events ──► 7 extensions ──► 9 crates
3 errors ──────┤                           └──────────► 8 typed API ────┘
4 settings ────┘                     5 ──► 10 request engine ──► 11 actions
9.0 cycle breakers: any time (small, independent PRs)
```

| Step | Needs | PRs (rough) | Risk | Observable change |
|---|---|---:|---|---|
| 0 coalescing | | 2 | low | fewer `bridge/devices` messages; z2m's order (snapshot before event / response); `bridge/definitions` republished |
| 1 persistence | | 2 | low | `database.db` written less often |
| 2 identities | 1 | 5 | medium (wide) | none, except endpoint order in `database.db` for endpoints ≥ 10 (now numeric, like Node) |
| 3 errors | 2 | 3 | low | none (wording pinned) |
| 4 settings | | 4 | medium | more settings apply live; `restart_required` per z2m's schema |
| 5 split controller | 1–4 | 4 | **high** (pivot) | none |
| 6 events, lifecycle | 0, 5 | 4 | medium | ordered shutdown; WebSocket frames unchanged |
| 7 extensions | 4, 6 | 5 | medium | none (Home Assistant and availability keep `restart_required`, like z2m) |
| 8 typed API | 3, 6 | 4 | low | none (snapshot tests) |
| 9 crates | 5, 7, 8 | 10 | medium (packaging) | none; crate layout for `cargo install` / Docker |
| 10 request engine | 5 | 5 | **high** (timing) | per-device ordering; sleepy devices get queued commands |
| 11 actions | 10 | 4+ | medium | lights that await a read behave like herdsman |

Steps 1 to 4 can be done in any order. They come before 5 because each one makes 5 smaller.

## 3. Decisions needed

Found while planning; each one is needed only when its step starts. Steps 0 to 3 need none of
them.

| # | Question | Recommendation | Needed by |
|---|---|---|---|
| D1 | `restart_required`: zigbee2mqtt flags a restart whenever the request **contains** a key marked `requiresRestart`, even if its value is unchanged. windfront sends a whole settings tab (`{[tab]: options}`), so saving the Advanced tab in zigbee2mqtt always asks for a restart. Today's code flags only values that **changed** | **decided (step 4):** keep "changed values", but take the flags from z2m's schema (a flag on an object covers its fields) | 4 |
| D2 | Where the device records live. `devices` uses `DeviceRecord` / `EndpointRecord` / `SceneRecord` in 33 files, so the records must sit **below** `devices`. Architecture 4.2 puts them in `storage` next to the write scheduling | **decided (step 5):** the records stay in `database/` (the later `model` crate, below `devices`: typed, serde doing the file format, no second domain `Device` type to keep in step); persistence scheduling and `configuration.yaml` go to `app` | 5, 9 |
| D3 | Where the `devices` crate lives. crates.io packages only files inside the crate's directory, and the 3,868 scripts are in `devices/` at the root | the crate **is** `devices/`: `devices/Cargo.toml`, `devices/build.rs`, Rust code in `devices/src/`, scripts stay at `devices/<brand>/*.rhai` (no brand is called `src`), so script paths in skills and docs don't change | 9 |
| D4 | May `z2m-api` call `zigbee-core` directly, or only through `app`? | **decided (step 5):** directly for pure Zigbee operations (bind, raw ZCL, network scan, interview); `app` only for names, state, settings and extensions. Otherwise `app` grows one pass-through method per operation | 5 |
| D5 | How extensions run. Architecture 4.3 has one host task calling synchronous `on_event`. Availability pings and OTA transfers await responses, so each would become a state machine | one task per extension (`async fn run(self, cx)`) that owns its state; the host starts, stops and restarts them | 7 |
| D6 | Versions of the new crates | lockstep with the root package (`version.workspace = true`), published together, bottom up | 9 |
| D7 | New dependency `tokio-util` (`TaskTracker`, `CancellationToken`) | **decided (step 6):** accept; it's part of the Tokio project and small (already in `Cargo.lock` through axum) | 6 |
| D8 | New dependency `serde_path_to_error`, for ajv's wording of an invalid setting (`advanced/last_seen must be equal to one of the allowed values`). `serde_yaml::from_value` reports no path, only `unknown variant 'nope', expected one of ..` | **decided (step 4):** accept; it's small (by serde's author, no other dependencies, already in `Cargo.lock` through axum) and gives every typed setting its path | 4 |

## 4. Steps

### Step 0: coalesce bridge snapshots

**Status: done** (branch `feature/modularity`). Decided, with rules, evidence and the
implementation, in [architecture.md section 8](architecture.md#decided):

* **0.1** `z2m/bridge/coalesce.rs`: the stale set with a fixed 100 ms window, and the biased
  publisher task. Events that zigbee2mqtt precedes with `publishDevices()` (join, announce,
  interview, leave) publish the stale snapshots, then the `bridge/event`. `DevicesChanged` marks
  devices, info and definitions, like `onDevicesChanged`.
* **0.2** Responses through the task (`publish_response`): it handles the queued controller
  events and publishes the stale snapshots first. `Running::stop` awaits `Bridge::flush()` before
  `publish_state(false)`.
* The end-to-end tests that waited for a snapshot *after* a response now check zigbee2mqtt's
  order (`request_and` in `tests/websocket_api.rs`).

**Tests:** see architecture.md section 8. **Docs:** api.md gets a note on coalescing.
**Done when:** an interview gives one `bridge/devices`; `device/options` gives `bridge/devices`
before its `bridge/response` (end to end in `tests/websocket_api.rs`).

### Step 1: persistence by change class

**Status: done** (branch `feature/modularity`). How it differs from the sub-steps below:

* The `Database` store moved to `database/store.rs` first (a move only), since
  `database/mod.rs` was over 600 lines.
* `update_group(id, f)` takes no `Change`: every group change is structural (herdsman
  `group.save()`).
* `Store::Database(Change)` carries the minimum class it writes. The structural timer writes only
  while a structural change is pending, so it doesn't write volatile changes early (after an
  explicit `persist()` at the end of an interview, for example).
* Retries: a failed write is tried again after 10 s. The 5 minute interval writes the
  configuration too, so a failed write outside the persistence task (`persist()`) is retried
  there.
* `scheduledOta` changes are volatile, because herdsman's `scheduleOta` / `unscheduleOta` don't
  call `save()`. The build ID written after an update is structural (z2m `otaUpdate.js`).

**Problem:** `by_ieee_mut` marks `database.db` dirty on any mutable access, and each incoming
message updates `last_seen` through it. So with any traffic, the whole database is serialised
under the lock and rewritten every 10 s.

**herdsman, for reference:**

* `databaseSave()` every 300 000 ms (`controller.js:203`), at stop, and before each 24 h backup.
* `save()` writes the file synchronously right away after:
  * a network address change (`checkDeviceNetworkAddress`, announce, Green Power join);
  * device creation, interview end and removal;
  * bind / unbind / configure reporting (`endpoint.js`);
  * group membership (`group.js`);
  * a converter's `device.save()`.
* `lastSeen` and the attribute cache (`saveClusterAttributeKeyValue`) are only written by
  `databaseSave()`.

**Sub-steps:**

* **1.1** `enum Change { Structural, Volatile }`. `Database::update(ieee, Change, f)` and
  `update_group(id, Change, f)` replace `by_ieee_mut` (removed). The dirty state becomes
  `Option<Change>`, where `Structural` wins. A store is marked dirty only through `update`.
* **1.2** Convert the mutation sites. Since the `Change` argument is required, each site is a
  compile error until it is classified:

  | Site (count) | Change |
  |---|---|
  | `incoming` `last_seen` | Volatile |
  | `incoming` network address | Structural |
  | `execute/zcl` `cache_attributes` | Volatile |
  | `execute/zcl` `record_reporting` | Structural |
  | `interview` (5), `configure` (2), `binding` (4), `groups/members` (6), `groups/mod` (3), `scenes` (1), `execute/device` (2, converter `SetDeviceField` = `device.save()`) | Structural |
  | `ota/request` (3), `ota/session` (1), `herdsman/mod` (4), `persist` (2), `services/mod` (1), `app` (1) | each checked against herdsman: Structural where herdsman calls `save()`, otherwise Volatile |

* **1.3** Write schedule in `persist.rs`:

  | Change | Written |
  |---|---|
  | Structural | debounced, within ~1 s |
  | Volatile | every 300 s |
  | all pending | at shutdown |

  The 10 s database poll is removed. `configuration.yaml` (right away) and `state-v2.json`
  (`cache_state_save_interval`) are unchanged.

**Compatibility:** file contents are identical; only the timing changes. After a crash,
`lastSeen` and the attribute cache can be up to 5 minutes old, as in herdsman. Published
`last_seen` values come from memory and are not affected.

**Risks:** a site classified Volatile that should be Structural loses a change if the program
crashes within 5 minutes. Mitigation: the classification table goes in the PR description, and
each class gets a test.

**Tests** (paused clock):

* `last_seen` updates alone write nothing before 300 s, then write once;
* a bind is written within 1.1 s;
* shutdown writes pending volatile changes;
* a group membership change is Structural.

**Docs:** CLAUDE.md section 2 ("Persisting ..." row: `Database::update` + `Change`); the README
section on files.

**Done when:** `by_ieee_mut` is gone; an idle network with reporting devices writes `database.db`
at most every 5 minutes; a join is written within seconds.

### Step 2: identity types

**Status: done** (branch `feature/modularity`). How it differs from the sub-steps below:

* `Ieee` keeps its public `u64` field: every `u64` is a valid address, so a private field
  protects no invariant, and the codecs build addresses from wire bytes.
* `Nwk`, `GroupId` and `EndpointId` are not added. Those values are integers already, not
  strings (about 280 sites, 60 of them in `devices/`), so the newtypes would buy type safety
  but no allocations or string compares. They can follow later.
* `TimerOwner` became `types::EntityId { Device(Ieee), Group(u16) }`. It is one type for
  everything that belongs to a device or a group: timer owners, `state-v2.json` keys (a group's
  key is its ID, as in zigbee2mqtt's `state.json`) and the owner in `ScenesChanged` (it replaces
  `SceneOwner`).
* Home Assistant's discovery bookkeeping is keyed by its `Entity` (bridge, device, group)
  instead of a string ID.
* The text boundary: `configuration.yaml` keys, `passlist` and `blocklist` stay strings and are
  compared as strings, like zigbee2mqtt (`settings.getDevice`, `acceptJoiningDeviceHandler`).
  `Config::resolve` and `Controller::resolve_device` use `Ieee::parse_exact`.
* Malformed entries: a group member or binding with an invalid IEEE address is dropped and
  logged (`known_records`). So is an endpoint key that isn't a number. A device line with an
  invalid `ieeeAddr` fails the load, as before. A device that is in the file twice keeps its
  last line, as in herdsman. `state-v2.json` keys that are neither a group ID nor an address
  written as herdsman writes it are dropped and logged.
* The network address index follows herdsman's `nwkToIeeeCache`: the device that last took an
  address is found by it. A changed address forgets the old one, whoever holds it.
* Found on the way, not changed: herdsman's `clearAllBindings` clears all bindings of the device
  in its database only for the "all" EUI-64 or the device's own address. `Controller::clear_binds`
  removes the bindings to the listed targets instead.

**Problem:** 163 functions take `ieee: &str`, and events carry `String`s. Endpoints are keyed by
`"1"`, and timers by a `"group/{id}"` owner string.

String IEEE sites by layer: herdsman 78, services 56, devices 19, z2m 12, config 10, database 5,
adapter 5.

**Sub-steps** (one per layer, bottom up; each compiles on its own):

* **2.1 Types** in `types.rs`:
  * `Ieee(u64)` gets a private field (today `pub u64`) and `Display` as `0x` + 16 lowercase hex
    digits. Two parsers:
    * `FromStr`, lenient, for files (as today);
    * `Ieee::parse_exact`, for names from the API: z2m compares strings, so
      `0X00124B..` names no device.
  * `Nwk(u16)`, `GroupId(u16)` and `EndpointId(u8)` serialise as JSON numbers, as in z2m's
    payloads.
* **2.2 `database/`**:
  * `IndexMap<Ieee, DeviceRecord>` (`indexmap` is already a dependency) keeps the file order and
    finds a device in O(1).
  * `HashMap<Nwk, Ieee>` is maintained by `update`, which compares the network address before
    and after.
  * Endpoints become `BTreeMap<EndpointId, EndpointRecord>`, with string keys only in serde. This
    also fixes the order: Node sorts integer keys numerically (`1, 2, 10`); today's string keys
    sort `1, 10, 2`.
* **2.3 `herdsman/`**: signatures take `Ieee`, `Target` holds `Ieee` / `GroupId`, and events
  carry `Ieee`. `enum TimerOwner { Device(Ieee), Group(GroupId) }` replaces the `"group/{id}"`
  string in `timers.rs`.
* **2.4 `services/`**: availability, OTA and Home Assistant maps keyed by `Ieee`.
* **2.5 `z2m/` and `config/`**:
  * `entity.rs` parses once and returns typed IDs.
  * Payloads format with `Display`.
  * Keys of the `devices:` section stay strings in the raw YAML. An invalid key is logged and
    skipped.
* **2.6 `devices/`**: `Meta` uses `Ieee` inside. Rhai's `meta.device.ieee_address` stays a string,
  so scripts are unchanged.

**Compatibility:** every payload string is identical. A `database.db` with a non-canonical IEEE
address (uppercase) is rewritten in lowercase. zigbee2mqtt writes lowercase, so in practice the
file doesn't change.

**Risks:** the change is wide. Lenient parsing in a place where z2m compares exactly would make
names resolve that z2m rejects; `parse_exact` is the only parser `entity.rs` may use.

**Tests:**

* `Display` / `parse_exact` / `FromStr` table;
* `bridge/request/device/remove` with `0X00124B...` answers `Device '0X00124B...' does not
  exist`;
* `database.db` round trip with endpoints 1, 2, 10 and 242 (order as Node writes it);
* a Rhai script reads `meta.device.ieee_address` as a string.

**Docs:** CLAUDE.md section 3 (typed IDs), the migrate-converter `native-code.md` (`Meta`).

**Done when:** `rg 'ieee: (&str|String)'` finds only parsing and serialisation code; no
string-keyed timer owner remains; the round-trip test passes.

### Step 3: typed errors

**Status: done** (branch `feature/modularity`, sub-steps 3.1 to 3.4). How it differs from the
sub-steps below:

* `CoreError` (`herdsman/error.rs`) has the variants a caller tells apart today:
  `DeviceNotFound(Ieee)`, `Unsupported(Ieee)`, `Convert(ConvertError)` (the topic names an
  unknown endpoint), `Keys(Vec<KeyError>)` (the keys of a `set` / `get` that failed, each with
  its value) and `Other(anyhow::Error)`. Not added, because nothing would construct or match
  them: `GroupNotFound` (no group method fails for an unknown ID; handlers resolve the group
  first), `Timeout`, `ZclStatus`, `Adapter` (`OnStatus` still downcasts `ZclStatusError`) and
  `Script` (a Rhai `throw` reaches the API through `Other` unchanged). They come with the code
  that needs them (steps 10 and 11). Every public `Controller` method returns `CoreResult`.
  `DeviceIo` keeps `anyhow`: the services only log.
* `DefinitionError` is named `ConvertError` (`devices/registry/error.rs`). It holds the
  failures of `route`, `run_set` and `convert_get`, not of loading definitions. `Verb` moved
  from `z2m/requests/` to `devices/` for it.
* `ApiError` lives in `z2m/error.rs`, not `z2m/requests/`: entity resolution and the set / get
  topics use it too. `from_core(&CoreError, name)` became three mappings in that file:
  * `From<CoreError>` for responses. Handlers resolve the request's names before calling the
    controller, so a device that is gone in between is named by its address.
  * `ApiError::publish(CoreError, Verb, name)` for the `set` / `get` log lines.
  * `ApiError::ota(OtaError, id, name)` for OTA requests.
* `Controller::resolve_device` / `resolve_group` return `Option`. `z2m/`'s `device_by_name` /
  `group_by_name` word the error with the name the request gave.
* Our own texts (`Request '..' is not supported by zigbee2mqtt-rs yet`, a failed interview,
  `Invalid group ID`, Touchlink actions) are `ApiError` variants in a section of their own. The
  checks of the raw `action` parameters stay `anyhow` in their parser.
* **3.4** came after step 11. No caller tells adapter or configuration errors apart, so the
  variants are few; what zigbee2mqtt does with them at startup is the observable part.
  * `AdapterError` (`crates/adapter/src/error.rs`): `Port` (the serial port or `tcp://`
    connection couldn't be opened), `Unsupported`, `Other` (herdsman's texts with their context).
    `adapter::start` and the `Adapter` methods return it; the family modules keep `anyhow`
    (internal, CLAUDE.md section 7), and `From<anyhow::Error>` recovers a typed error that
    travelled inside one. The core unwraps it with `AdapterError::into_anyhow`, so the request
    errors read as before.
  * `ConfigError` (`crates/app/src/config/error.rs`): `Invalid(Vec<String>)` (ajv's wording,
    retention, friendly names, network parameters, `serial`, an environment variable),
    `NameInUse`, `GroupIdInUse`, `File { op, path, label }` (configuration.yaml or a `!secret`
    file), `Other`. `Config`'s public methods return it; `App` keeps `CoreResult`
    (`From<ConfigError> for CoreError`), so the API's responses are unchanged.
  * Observable changes (`src/failure.rs`): a configuration zigbee2mqtt refuses to start with is
    listed on stderr like its `onboarding.ts` (without the failure web page), exit code 1; it
    was `Error: invalid settings in <path>: <message>`. An adapter that doesn't start logs
    `zigbee.ts` / `controller.ts`'s four lines (`Error while starting zigbee-herdsman`, `Failed to
    start zigbee-herdsman`, the link, `Exiting...`) before the error.

Observable changes, each pinned by a test (`z2m/error.rs`, `tests/websocket_api.rs`):

* A failed `set` / `get` is logged once, one line per key, as zigbee2mqtt's `publish.ts` does.
  Before, herdsman logged each key, then `z2m/` logged the joined errors again
  (`Publish 'set' to '<name>' failed: '...'`).
* `get` (device and group) carries on after a key fails, like zigbee2mqtt's loop. It stopped at
  the first failure.
* Texts now worded as zigbee2mqtt words them:
  * `Cannot publish to unsupported device '<name>'` (was `device '<ieee>' is not supported`);
  * `Device '<name>' has no endpoint '<endpoint>'` (named the device by its address);
  * `No converter available for '<key>' on '<name>': (<value>)`, with the value written by
    zigbee2mqtt's `stringify` (keys sorted, new `js::stable_stringify`). It was
    `No converter available for 'set' '<key>' (<value>)`;
  * `No converter available for 'get' '<key>' (<value>)` for a converter without `convertGet`;
  * `Failed to remove device '<name>'<flags> (Error: <message>)` (the `Error: ` was missing).

Done when: the grep below finds only the doc comments of `herdsman/error.rs` and
`devices/registry/error.rs` (which say where the wording went), and two texts that aren't
zigbee2mqtt's: a missing file in `devices/validate.rs` and a log line in `registry/loader.rs`.

**Problem:** zigbee2mqtt's wording is produced below `z2m/`:

| Site | Text |
|---|---|
| `herdsman/mod.rs:247` | `Device '{id}' does not exist` |
| `herdsman/mod.rs:360, 455, 483` | `device '{ieee}' is not supported` |
| `herdsman/mod.rs:514` | `Publish 'set' '{key}' to '{name}' failed: 'Error: {e}'` |
| `herdsman/mod.rs:520`, `groups/set_get.rs:154`, `devices/registry/mod.rs:381, 407, 418, 422` | `No converter available for ...` (four variants) |
| `herdsman/groups/mod.rs:65` | `Group '{id}' does not exist` |
| `services/ota/request.rs:41, 216` | `Device '{id}' does not exist`, `Invalid payload` |

**Sub-steps:**

* **3.1 `CoreError`** (`thiserror`) in `herdsman/`, with variants such as:
  * `DeviceNotFound(Ieee)`, `GroupNotFound(GroupId)`, `EndpointNotFound`, `Unsupported(Ieee)`;
  * `NoConverter { verb, key, value }`;
  * `Timeout`, `ZclStatus(Status)`, `Adapter(..)`;
  * `Script(String)`, which keeps a Rhai `throw` message verbatim (CLAUDE.md section 6.3).

  Public controller methods return `Result<T, CoreError>`. `anyhow` stays inside, for context.
  `DefinitionError` in `devices/registry` carries the converter cases.
* **3.2 `ApiError`** in `z2m/requests/`, holding every zigbee2mqtt string:
  * `ApiError::from_core(&CoreError, name)` is the only mapping;
  * `response()` renders it.
* **3.3 OTA:** `OtaError` (not supported, no update, in progress, ...), mapped by `ApiError`. The
  wording moves out of `services/ota/request.rs`.
* **3.4** (later, optional) `AdapterError` and `ConfigError` replace `anyhow` at those crates'
  boundaries (done after step 11, see above).

**Compatibility:** the wording is identical. One test lists every `ApiError` text next to the
z2m file it comes from (`extension/publish.js`, `extension/bridge.js`, `extension/otaUpdate.js`).

**Done when:** `rg "does not exist|No converter available|failed: '" src/herdsman src/devices
src/services` finds nothing; handlers match on variants, not text.

### Step 4: settings as a watched value

**Status: done** (branch `feature/modularity`, sub-steps 4.1 to 4.5). How it differs from the
sub-steps below:

* **4.1:** the enums are in `config/values.rs`. One `names!` macro gives each `as_str`, `FromStr`
  and serde, so an unknown name fails with ajv's message itself (no matching on serde's text).
  `warn` is read as `warning` (zigbee2mqtt migrates it). The settings are parsed through
  `serde_path_to_error` (D8), and an invalid one is worded `${path} ${message}` with the path
  `/`-separated, as zigbee2mqtt answers. serde's messages for other errors (a wrong type) aren't
  ajv's (`must be boolean`); they follow the path after a colon. The response no longer starts
  with `invalid options: `.
* **4.2:** a second derive, `RequiresRestart` with `#[restart]`, instead of `#[setting(restart)]`
  in `EnvOverride`. The two walk the settings for different reasons (`env(skip)` there), and
  each stays small. `#[restart(keys(..))]` on a struct flags zigbee2mqtt settings the struct
  doesn't model (kept in the raw YAML), such as `advanced.log_rotation`, `device.throttle` and
  `group.off_state`. The fixture in `config/restart.rs` lists the 58 flagged paths of the schema
  (not 60), plus `devices.*.disabled` / `throttle` / `debounce` and `groups.*.off_state`, and 25
  live paths. Rust-only settings flagged: `mqtt.enabled`, `frontend.package_dir`,
  `advanced.cache_state_save_interval` (read once, by the persistence task).
* **4.3:** no `SettingsHandle` type: `Config` owns the `watch::Sender`, its `settings` field is
  the `Arc<Settings>` it sends, and every change (renames, groups, options) sends it.
  `Controller::settings()` returns the receiver. Services get `DeviceIo::settings()`, the
  current `Arc<Settings>`, so they no longer take settings when they are spawned.
* **4.4:**
  * OTA, availability and `health.reset_on_check` (a new setting; the counters are cleared,
    the known network addresses kept) read their values when they use them.
    `z2m/networkmap` already read `map_options` live.
  * The log level is applied by `LogLevelControl::follow`, which replaces the log layer's
    `OnceLock` globals.
  * Polls run under `Timers` with the key `#poll<n>`. `start_polls` replaces a running poll,
    which also stops the second loop that a re-interview used to start.
  * `log_namespaced_levels` is done since (`crates/api/src/log_layer/levels.rs`), with the
    namespaces of zigbee2mqtt-rs's modules (`z2m::transport::mqtt`), not zigbee2mqtt's.
  * **Not done:** `log_debug_namespace_ignore`, reported in `bridge/info` only, like the other
    `log_*` settings. The README lists it.
* **4.5:**
  * `device/options` and `group/options` answer with the sticky flag (it was always `false`) and
    log zigbee2mqtt's `New config for device <id> requires restart to take effect` /
    `Successfully changed config for device <id>`.
  * They now merge like `changeEntityOptions` (`objectAssignDeep` through `merge_yaml`,
    `friendly_name` and `devices` ignored), and an invalid result is rolled back.
  * Secret files are read when the configuration loads. `Controller::apply_options` (now async)
    reads a file that a request names for the first time with `tokio::fs`, before locking.
  * `--assets DIR` (default: `assets` next to the executable, else in the working directory)
    holds the schema and the web UI.

**zigbee2mqtt, for reference** (`util/settings.js`, `extension/bridge.js`):

* **How restart is decided:** `restart_required` comes from validating the request's `options`
  against the schema. A visited node with `requiresRestart: true` fails, so **a flag on an object
  covers all its fields**. Example: `availability.active` is flagged, so `backoff`, `max_jitter`
  and `pause_on_backoff_gt` need a restart too. The flag is sticky until a restart.
  * `device/options` checks `definitions.device`, where `disabled`, `throttle` and `debounce` are
    flagged.
  * `group/options` checks `definitions.group`, where `off_state` is flagged.
* **Not flagged (live):**
  * `advanced.`: `cache_state`, `cache_state_persistent`, `cache_state_send_on_startup`,
    `elapsed`, `last_seen`, `log_level`, `log_namespaced_levels`,
    `log_debug_namespace_ignore`, `log_directories_to_keep`, `output`;
  * `device_options`, `devices`, `groups`;
  * `frontend.notification_filter`;
  * `health.reset_on_check`;
  * `map_options.graphviz.colors.*`;
  * `mqtt.include_device_information`;
  * `ota.`: `default_maximum_data_size`, `disable_automatic_update_check`,
    `image_block_request_timeout`, `image_block_response_delay`, `update_check_interval`.

  Everything else is flagged (58 entries), including all of `availability`, `mqtt`, `serial`,
  `homeassistant`, `health.interval`, `adapter_concurrent` and `transmit_power`.
* **Applied right away** in `bridgeOptions`:
  * the Home Assistant extension is enabled or disabled when the request contains
    `homeassistant`;
  * the logger's level, namespaced levels and debug namespace ignore.

  Then it logs `Changes require restart to take effect` or `Successfully changed options`, and
  publishes `bridge/info`.
* **The schema can't be embedded:** it is GPL-3.0 and fetched at deploy time
  (`scripts/fetch-assets.sh`), so it may be missing at run time. The flags must therefore be
  declared in Rust.

**Today:** `LIVE_SETTINGS` lists 9 paths. It misses the OTA settings, `map_options`, `health`,
`frontend` and the namespaced log settings. Restart is flagged per changed value (see D1).
Rust-only settings such as `advanced.cache_state_save_interval` aren't in z2m's schema.

**Sub-steps:**

* **4.1 Enums:**
  * `LogLevel` (`error`, `warning`, `info`, `debug`);
  * `LastSeen` (`disable`, `ISO_8601`, `ISO_8601_local`, `epoch`);
  * `Output` (`json`, `attribute`, `attribute_and_json`).

  Each has serde names exactly as in the schema. An invalid value answers like ajv:
  `advanced/last_seen must be equal to one of the allowed values`.
* **4.2 Restart flags:**
  * `#[setting(restart)]` on fields and on whole structs, through the existing `EnvOverride`
    derive in `crates/derive`. It generates `fn requires_restart(path: &[&str]) -> bool`, where a
    flagged parent covers its children.
  * Rust-only settings declare their own flag.
  * A fixture test compares the flags with the 60 restart paths of z2m 2.14.3, copied as a list
    with the source cited. The device and group option flags are checked the same way.
* **4.3 `SettingsHandle`:**
  * the config store owns a `watch::Sender<Arc<Settings>>`;
  * `apply_options` sends the new value after the YAML is committed;
  * the controller exposes `settings() -> watch::Receiver<Arc<Settings>>`.
* **4.4 Consumers read live**, one PR per area:
  * OTA: the five live settings;
  * `z2m/networkmap` (`map_options`) and `z2m/health` (`reset_on_check`);
  * the log layer (`log_level`, `log_namespaced_levels`, `log_debug_namespace_ignore`, the latter
    two as tracing target filters);
  * polls (`measurement_poll_interval`, a device option: the poll loop in `interview.rs`
    reschedules on change). This removes a README gap.
  * Availability reads its values when it uses them, as z2m's extension does, even though z2m
    still reports a restart for them.
* **4.5 Cleanup:**
  * `LIVE_SETTINGS` is deleted;
  * the response and log line follow z2m (the two messages above);
  * `settings_of` stops reading secret files with `std::fs` under the lock: they are read before
    locking;
  * `assets/settings.schema.json` is resolved from the same assets directory as the frontend,
    not the working directory.

Live Home Assistant toggling was dropped in step 7: zigbee2mqtt 2.14.3 marks
`homeassistant.*` `requiresRestart` too.

**Tests:**

* `{availability: {active: {backoff: false}}}` gives `restart_required: true`;
* `{ota: {update_check_interval: 10}}` gives `false`, and the OTA service uses the new interval;
* `{advanced: {log_level: "debug"}}` takes effect and gives `false`;
* the flag is sticky;
* `device/options` with `debounce` gives `true`;
* a changed `measurement_poll_interval` reschedules the poll.

**Docs:**

* README: the "applying changed settings" gaps, and a note on D1;
* CLAUDE.md section 2: a "Settings liveness" row, `#[setting(restart)]`;
* architecture.md 2.6.

**Done when:** `LIVE_SETTINGS` is gone; every setting that z2m leaves unflagged takes effect
without a restart; the flag fixture test passes.

### Step 5: split the controller

**Status: done** (branch `feature/modularity`). How it differs from the sub-steps below:

* **5.1:**
  * No `Entities` wrapper: `Config` already owns names, options and settings in one YAML
    document, so it is the aggregate. The fields are `config`, `db` (`network` is the name of
    `NetworkInfo`), `states` and `session`.
  * `Session` (`core/session.rs`) holds interview and configure progress (with the failed
    attempts), the end of permit join and the last joined device. The last joined device
    outlives `forget`, like zigbee2mqtt's `lastJoinedDeviceIeeeAddr`.
  * `StateCache` (was `StateStore`) holds the states, the converters' store and the time of
    each device's last message (`elapsed`). The store is an `Arc<DeviceStore>` shared with the
    Rhai engine; `Registry::shared_store()` hands it over, `Registry::store()` is for tests.
    `StateCache::forget` clears all three.
  * `restart_required` moved into `Config`: `apply_options`, `set_device_options` and
    `set_group_options` return `Changed { paths, restart }`, and the flag stays set.
  * `ConverterContext` (options, state and store, read under one lock) replaces
    `options_and_state` and the calls to `registry.store()`.
* **5.2:**
  * `DeviceRecord` isn't `Clone`. `Arc::make_mut` needs `Clone`, so `Database::update` copies
    with a private `duplicate()` (every field listed) only when `Arc::get_mut` fails, that is
    while a snapshot is held. Tests use `test_copy()`.
  * `Meta::device` is an `&Arc<DeviceRecord>`, so a script converter that calls native ones
    keeps the device by cloning the `Arc` (it copied the record before), and group members
    (`GroupMemberMeta`, the executor's `GroupMember`) share the record too.
  * `Config` keeps each device's settings merged with `device_options` (`Arc<DeviceSettings>`,
    rebuilt on every change of the settings); `App::device_settings` and
    `DeviceIo::device_settings` return the `Arc`.
  * The generator reads only `generate::Inputs` (model, manufacturer, endpoints, clusters and
    the four cached attributes it uses), and the registry keeps a generated definition while
    the inputs stay equal. The source is no longer built on every lookup, and a `last_seen` or
    attribute change the generator doesn't read keeps the definition.
  * `Config::settings()` and `Registry::index()` are accessors.
* **5.3:**
  * `Session` stays in the core (`Zigbee` locks `{db, session}`): interview and configure
    progress and permit join are herdsman's state. `App` locks `{config, states}`.
  * The core reaches the application through the `Host` trait (`core/host.rs`), not only for
    the executor's effects: friendly names, device options (`Arc<dyn DeviceOptions>`, which
    `DeviceSettings` implements, so nothing is copied), the converter context, state,
    publishing a device's, group's or group members' state, `elapsed`, the join policy, and a
    device that joined or left. The core calls it only outside its lock. `App::new` builds the
    `Zigbee` and attaches itself (a `Weak`); without a host (shutdown) the core uses `Detached`
    (names are IEEE addresses, no options or state, nothing published, every join accepted).
  * One `EventHub` shared by both; `ControllerEvent` moved unchanged into `core` (split in
    step 6).
  * No re-exports from the old paths: `herdsman/` is gone in the same change, its callers
    updated. `z2m/` holds `Arc<App>` and calls `app.zigbee()` for Zigbee work (D4);
    `DeviceIo` is implemented for `Arc<App>`. A read that needs the database and the
    configuration (`bridge/devices`, cached states) reads them in two steps.
  * The application schedules the persistence; `database.db` goes through
    `Zigbee::take_dirty` / `mark_dirty` / `notify_structural`. The interview no longer awaits a
    `persist()`: its structural change wakes the persistence, which writes within a second.
  * `Target::timer_owner()` is `Target::entity()` (timers and publishing use it).
  * `src/app.rs` is `src/runtime.rs`; its `App` (everything built, nothing running) is `Built`.
  * Core tests that need a host (configure, the poll interval, incoming messages, the
    executor's state) build an `App` with `app::test_support`. The layering test
    (`core::tests::imports_nothing_from_the_layers_above`) checks the code outside the tests.
* **5.4:**
  * `App::forget(ieee)` clears `StateCache` (state, converter store, `elapsed`), then calls
    `Zigbee::forget` (record and group memberships, `Session::forget`, timers, the generated
    definition via `Registry::forget_generated`; `GroupsChanged` if it was a member). The
    settings stay, as before: a removal drops them unless `keep_config`, a leave keeps them,
    like zigbee2mqtt.
  * A leave comes up through `Host::device_left`; `bridge/request/device/remove` calls
    `App::forget` directly. `core::tests::forget_leaves_nothing_behind` checks every
    aggregate.
  * Groups: `App::remove_group` clears the group's configuration and state, then
    `Zigbee::forget_group` (database group and timers).

**Problem:** one `Inner` holds config (used 31×), database (27×) and states (10×), plus
interview progress, permit join and `elapsed`. They are mutated together in places
(`management.rs`: renaming or removing touches both config and database).

**Sub-steps:**

* **5.1 Aggregates, still under one lock.**

  ```rust
  struct Inner {
      network: Network,    // devices, groups, indexes, ChangeSet (steps 1, 2)
      entities: Entities,  // friendly names, device / group options; wraps Config, raw YAML inside
      states: StateCache,  // device / group state + converter store keyed by Ieee
      session: Session,    // interview / configure progress, permit join, elapsed
  }
  ```

  * Aggregate methods are synchronous and take no lock. Controller intent methods lock once and
    call them.
  * Each aggregate gets unit tests without a `Controller`.
  * The converter store moves from `Registry::store` to `StateCache`, keyed by `Ieee` (decided).
* **5.2 Snapshots, not clones.**
  * `Network` holds `Arc<DeviceRecord>`; `update` uses `Arc::make_mut`.
  * `DeviceSettings` (merged `device_options`) is cached in `Entities` and invalidated when
    options change, instead of rebuilt per frame.
  * State is stored as `Arc<Payload>`.
  * Definitions generated for unsupported devices are cached, instead of regenerated on every
    lookup.
  * `DeviceRecord` stops deriving `Clone` (tests get a helper), so a deep copy can't come back.
  * `Config::settings` and `Registry::index` lose their `pub`.
* **5.3 Two facades** (D2, D4). This PR is a move. `src/app.rs` is renamed `src/runtime.rs` first,
  to free the name.
  * `core::Zigbee` holds `Network` plus requests, interview, configure, incoming and the `Action`
    executor (from `herdsman/`).
  * `app::App` holds `Entities`, `StateCache`, `Session`, settings and persistence, and the
    intents that span both: rename, remove, forget.
  * Two locks, **never nested**. `core` never calls `app`; it emits events. `app` never holds its
    lock while calling `core`.
  * **The executor's app-level effects** (`Publish`, reading the current state for `Meta`) go
    through a trait defined in `core` and implemented by `app`. Its methods are never called
    under `core`'s lock.
* **5.4 Forget in one place.** `app::App::forget(ieee)` clears names, state, converter store and
  timers, then calls `core::Zigbee::forget`. Groups work the same way.

**Compatibility:** none observable.

**Risks:**

* The deadlock rules change from one lock to two; CLAUDE.md section 4 is rewritten in 5.3.
* 5.3 touches most of `herdsman/`. Keep it a move (with `pub(crate)` re-exports from the old
  paths), and remove the re-exports in a follow-up PR.

**Tests:** existing tests unchanged; new aggregate unit tests; a test that `forget` leaves nothing
behind in any aggregate.

**Docs:** CLAUDE.md sections 1, 2 and 4 (layers `core/` and `app/`, controller rules), lib.rs,
architecture.md 2.

**Done when:**

* no `Inner` holds `Config` next to the network;
* `DeviceRecord` is not `Clone`;
* `src/core` imports nothing from `app` or `config` (a test greps the sources);
* `herdsman/` is gone.

### Step 6: bounded events, shared payloads, lifecycle

**Status: done** (branch `feature/modularity`). Decided: D7 accepted;
6.4 follows zigbee2mqtt 2.14.3's shutdown order (state files, `bridge/state` offline and the
MQTT disconnect, then herdsman's stop: permit join off, coordinator backup, database);
`ControllerEvent` is split in step 7. How it differs from the sub-steps below:

* **6.1:**
  * A waiting `StateChanged` / `GroupStateChanged` is replaced by the entity's newer one only
    while the subscriber lags (256 queued events, `LAG`). The core handles a burst of frames
    before the bridge runs, so replacing always would drop state messages zigbee2mqtt publishes,
    with their `action` values.
  * `DeviceSeen` is a notification too (per device), so is `ScenesChanged` (per entity).
  * Nothing merges with an event queued before a discrete event: a device seen, gone and seen
    again is still there in the end.
  * Beyond 1024 queued events (`CAPACITY`) the oldest discrete event is dropped; notifications
    and states are bounded by the number of entities.
  * `EventHub::subscribe(name)`; a lagging subscriber is logged once when it starts falling
    behind and once when it has caught up, with what it missed.
  * The OTA service's per-device frame channel is bounded (16, `try_send`).
* **6.2:** the payload is `bus::Body` (an `Arc<str>` and whether it is JSON, checked once on
  publishing), not `Arc<RawValue>`: empty payloads (clearing a retained topic) and `output:
  attribute` values aren't JSON, and zigbee2mqtt's frontend sends those as strings.
  `websocket::frame` embeds a JSON payload as it is. Its test compares it with the old frame
  (parsed and serialised again) for a fixed set of payloads and for everything a bridge with
  devices publishes, `bridge/definitions` included.
* **6.3:** as planned (the WebSocket client gets the retained messages and device states
  again).
* **6.4:**
  * `tasks::Tasks` wraps a `TaskTracker` and a `CancellationToken`; `child()` per component:
    core (shared with the application: event loop, timers, polls, configures, persistence,
    daily backup), services, bridge (publisher, `bridge/health`; its requests are a child),
    frontend, MQTT. `spawn` is cancelled with the component; `spawn_to_end` is not (requests
    in flight, the transports, which end on their own after cancellation).
  * Not tracked: the adapter's own tasks (they live as long as the port), the log forwarder and
    level follower, `spawn_blocking` writes (awaited by their caller).
  * The order is zigbee2mqtt's, not the one planned below: requests stop (in-flight ones get 5
    s), the frontend tells each client `bridge/state` offline and closes it, the services are
    cancelled, the state is written, the bridge flushes its snapshots and publishes
    `bridge/state` offline, MQTT sends what is on the bus and DISCONNECT (and waits for it to
    be written, up to 3 s), then `Zigbee::stop`: permit join off (`Failed to disable join on
    stop: ..` on error), coordinator backup, core tasks cancelled; the database is written last.
  * Persistence is cancel safe: the write holds an owned guard inside `spawn_blocking`, so the
    final `persist_all` waits for a write the cancelled persistence task started.

**Problem:** controller events go to each subscriber over an unbounded channel, and they are
emitted under the lock, so `emit` must never wait. Unbounded channels today:

* `herdsman/events.rs:118` and `services/ota/mod.rs:172`, which this step replaces;
* `app.rs:357` and `transport/log_layer.rs` (2), the log path, which may stay;
* `adapter/ezsp/actor.rs:364`, inside the adapter, bounded by the ASH window.

**Sub-steps:**

* **6.1 `EventQueue` per subscriber** (one uncontended mutex and a `Notify`). `emit` pushes
  without waiting. Three classes:

  | Class | Events | When the subscriber lags |
  |---|---|---|
  | notification | devices / groups / scenes / info changed | collapses into flags (one entry each) |
  | per-entity state | `StateChanged` | latest value per entity wins |
  | discrete | joined, left, interview, OTA progress | bounded (1024); overflow drops the oldest and logs the subscriber's name |

  Step 0's coalescer consumes the notification flags unchanged.
* **6.2 `Arc<Published>`:**
  * the payload is `Arc<RawValue>` (`raw_value` is already enabled);
  * one allocation per message, shared by all subscribers and the retained cache;
  * the WebSocket writes `{"topic":..,"payload":<raw>}` by embedding the raw payload, without
    parsing it again.
* **6.3 Lag on the bus.** A lagging subscriber logs its name and the count. A WebSocket client
  that lagged gets the retained cache again: bridge topics and device states are retained, so it
  ends up consistent.
* **6.4 Lifecycle** (D7). A `TaskTracker` and `CancellationToken` at the root, and a child token
  per component. The roughly 44 `tokio::spawn` sites move to tracked spawns. Shutdown order:
  1. stop accepting requests;
  2. cancel extensions;
  3. wait for in-flight requests (with a deadline);
  4. coordinator backup and files;
  5. flush snapshots (step 0) and `bridge/state` offline;
  6. disconnect MQTT.

  The 300 ms sleep goes away. `bridge/request/restart` runs the same sequence.

**Compatibility:** WebSocket frames are byte-identical, key order included. A test compares
them with today's output before 6.2 changes anything.

**Tests:**

* 10 000 `StateChanged` for one entity to a stalled subscriber leave one entry;
* notifications collapse;
* discrete overflow logs the subscriber's name;
* shutdown publishes `bridge/state` offline after the last snapshot and waits for an in-flight
  request.

**Docs:** CLAUDE.md section 4 ("emit never waits"), section 5 (tracked spawns).

**Done when:** no unbounded channel outside the log path and the adapter; shutdown has no sleep;
the WebSocket doesn't parse payloads.

### Step 7: extensions

**Status: done** (branch `feature/modularity`). Decided: Home
Assistant and availability keep `restart_required` like zigbee2mqtt 2.14.3, whose schema marks
`homeassistant.*` and `availability.*` `requiresRestart` (no live toggle; the "done when" below
drops it); OTA becomes a task owning its sessions, which bridge requests reach through a handle
(commands over a channel). How it differs from the sub-steps below:

* **7.1:**
  * The `ControllerEvent` split deferred from step 6 is done here. `core::CoreEvent` (seen,
    joined, announced, left, interview, genOta command, adapter lost) and `core::Changed` (the
    devices / info / groups / scenes notices, emitted by both layers) are reported through
    `Host::emit` / `Host::changed`, the only host methods the core calls under its lock (they
    only queue). `app::AppEvent` holds state and renames / removals on request. Subscribers get
    one `app::Event { Changed, Core, App }` from the application's `EventHub`, so core and
    application events keep the order they were emitted in (a request's snapshots before its
    response). The hub and its queues moved to `app/events/`.
  * `app::Extensions` starts each extension with an `ExtensionCx` and its events, and stops
    them at shutdown (a child `Tasks` each, cancelled together, waited for one by one).
    `ExtensionCx` has what `DeviceIo` had (its only implementation was `Arc<App>`, so the
    trait and the services' type parameter are gone), plus `spawn` and `after` (`setTimeout`).
    The services still keep `Arc<Self>` and a mutex until their own sub-step.
* **7.2:**
  * The `Extension` trait (`NAME`, `async fn run(self, cx, events)`) and `Extensions::spawn`.
    Extensions are spawned before anything emits; `Extensions::start` (after the devices are
    started) is zigbee2mqtt's extension start, which `ExtensionCx::started` waits for. Events
    before it are dropped, as the old service ignored them.
  * Availability is `app/availability/` (`mod.rs` the task, `settings.rs`, `ping.rs`). Its
    timers send a numbered `Timeout` back to the task over a bounded channel (a replaced timer
    that had fired already is ignored); the ping in flight is a branch of the task's
    `select!`, and the 2 s between pings a `sleep_until`. Reading the state after a reconnect
    runs as a task of its own.
  * `AppEvent::Availability { entity, online, renamed_from }` (discrete); the bridge
    publishes `<name>/availability` (retained, QoS 1) and clears `<renamed_from>/availability`
    first. The group availability test moved from the Home Assistant tests to
    `app/availability/tests.rs`, with tests for the passive timeout and a failed ping.
* **7.4:**
  * OTA is `app/ota/`. `Ota::new(data_dir)` gives the extension and its `OtaHandle`, which the
    bridge holds: `request(ieee, OtaRequest) -> Result<OtaReply, OtaError>`, over a bounded
    channel with a `oneshot` reply.
  * The extension's task (`server.rs`) owns what was behind five mutexes: the sessions in
    progress (per device: the sender of its genOta commands, a `CancellationToken` for
    `update/abort`, a `Notify` for its announce) and `last_checked`. It decides synchronously
    what needs them (in progress, abort, an automatic check due) and runs the work (check,
    update, schedule, unschedule, a device's own query) as tasks on a stateless `Worker` with
    the device's `Session`. A session ends when its task drops its receiver; no message needed.
    A check on request reports back for `last_checked` over a channel.
  * The announce at the end of an update is `Notify::notify_waiters` to a `Notified` enabled
    before the Upgrade End Response, so an announce earlier in the session doesn't count.
  * `Extension::init` (synchronous, when spawned): OTA drops leftover progress from the states
    there, before the bridge publishes them, as before.
  * As planned, `z2m/requests/ota.rs` parses `device/ota_update/*` into an `OtaRequest` and
    shapes the `OtaReply`. An upload without `data` is still reported after "in progress"
    (`ImageSource::Upload { data: None }` fails in the extension); an unknown request
    (zigbee2mqtt-rs's own error) is now reported before it. The OTA sim tests go through the
    same parsing (`requests::ota_test_request`, used by `requests/ota_sim_tests.rs`).
* **7.5, the move:** `services/homeassistant/` is `z2m/homeassistant/` unchanged (its fixture
  and `lookup.json` with it); `services/` is gone, and so is `crate::services` from the core's
  layering test. The `ha-discovery` skill names the new paths.
* **7.5, the switch:**
  * `HomeAssistant::new(bus, options, network)` checks the settings and subscribes the bus
    (Home Assistant's status topic, the retained configs) when created, so nothing is missed
    before its task runs. The runtime spawns it with `Extensions::spawn` like the others; it
    no longer keeps an `Arc<HomeAssistant>`.
  * Its task (`Discovery`) owns what was behind two mutexes: what is discovered of each entity
    and `groupMemberLookup`. One `select!` takes the events, the bus's external messages and
    the delayed work: the end of the startup read-back, a scene change's and a rename's
    rediscovery come back as a `Later` over a bounded channel after their sleep. Republishing
    the states when Home Assistant comes online needs none of that state and stays a task of
    its own.
  * The tests that called into the extension now go through the bus (`receive_external`), and
    the check that a removed group is forgotten became behavioural: the same group created
    again is discovered again.
* **7.3** needs nothing more: step 5 put group sync in `app/groups/sync.rs`, and polls run on
  the core's timers (`Zigbee::start_polls`), which herdsman-converters' `onEvent` maps to.

**Problem:** each service repeats `Arc<Self>` + mutexes + a spawned loop, and reaches the
controller through `DeviceIo`. Two of them emit zigbee2mqtt topics from outside `z2m/`.

**Sub-steps** (D5; one PR each, smallest first):

* **7.1 Host and `ExtensionCx`:**
  * snapshots of entities and state;
  * `execute(action)`, `publish(AppEvent)`;
  * tracked `spawn`, timers keyed by the extension;
  * a `watch` of the settings.

  The host starts, stops and restarts extensions, which also gives the live Home Assistant toggle
  that z2m's `bridgeOptions` does.
* **7.2 Availability** (`services/availability.rs`, 558 lines) moves to `app`. It emits
  `AppEvent::Availability { entity, online }`, and `z2m` renders `<name>/availability`.
* **7.3 Group sync** (`herdsman/groups/sync.rs`) and **polls** (the loop in
  `herdsman/interview.rs`) become extensions in `app`.
* **7.4 OTA** (`services/ota/`, about 1 800 lines) moves to `app`. It keeps the image index,
  download and sessions. Block responses go through `core`. `bridge/request/device/ota_update/*`
  parsing stays in `z2m`.
* **7.5 Home Assistant** (`services/homeassistant/`, about 4 200 lines with tests) moves into
  `z2m/`, because discovery is zigbee2mqtt topics. Its fixture path changes.

**Compatibility:** topics and payloads are unchanged. The HA fixture test
(`groups_match_zigbee2mqtt`) and the availability tests pass unchanged.

**Risks:** the HA move is large; do it as a move PR first, then switch it to the host.

**Docs:** the `ha-discovery` skill (paths), CLAUDE.md sections 1 and 2 ("services" row), README
layout.

**Done when:** `services/` is gone; no extension holds `Arc<Controller>` or a mutex for its own
state.

### Step 8: typed API

**Status: done** (8.1, 8.4, 8.2, 8.3) (branch `feature/modularity`). Decided: the snapshot tests come before
the snapshot types (order 8.1, 8.4, 8.2, 8.3), so the switch to structs is checked against
zigbee2mqtt byte for byte; "done when" covers the bridge API (requests, snapshots, events,
health, networkmap), not Home Assistant discovery, whose configs are open (user overrides are
merged into them, keys come from `lookup.json`); the fixtures come from running zigbee2mqtt
2.14.3's own bridge extension with stubs, like the `ha-discovery` harness. How it differs from
the sub-steps below:

* **8.1:**
  * `requests/router.rs`: the `Request` trait (a `Deserialize` payload; `BARE`, the field a
    bare string or number fills; `type Response: Serialize`; `handle(self, &Bridge)`) and
    `route::<R>`, a function pointer that parses, handles and serializes. `bridge.rs`,
    `device.rs` and `group.rs` hold `BRIDGE_REQUESTS`, `DEVICE_REQUESTS` and
    `GROUP_REQUESTS`; the bind, reporting and action payloads are listed there.
  * Requests sharing a payload get a `#[serde(transparent)]` newtype each (`Unbind`,
    `AddMember` / `RemoveMember` / `RemoveFromAll`, `Interview`, ..), so a handler never
    compares its name. Requests that don't read their payload take `IgnoredAny`.
  * OTA stays a prefix route (`device/ota_update/`): zigbee2mqtt's OTA extension matches its
    topics with a pattern of its own, not the bridge's table.
  * Responses are still `Json` (`type Response = Json`) until 8.3.
* **8.4:**
  * `z2m/bridge/snapshot_tests.rs` compares `bridge/info`, `bridge/devices`, `bridge/groups`
    and `bridge/definitions`, as published, byte for byte with fixtures made by zigbee2mqtt's
    own bridge extension, with real herdsman models and herdsman-converters definitions, on the
    same `configuration.yaml` and `database.db` (the `bridge-snapshots` skill). Deliberate
    differences are listed in the test with their reasons, and an entry that no longer differs
    fails.
  * Finding: zigbee2mqtt serializes almost every publish, and every frontend WebSocket message,
    with its `stringify` (keys sorted recursively, JavaScript numbers); only `bridge/state`,
    `bridge/health` and availability use `JSON.stringify`. So the bus sorts: `Body::new`
    re-serializes JSON through `js::stable_stringify` (now `js/stringify.rs`, checked against
    zigbee2mqtt's output), `Bus::publish_verbatim` covers the exceptions, and WebSocket frames
    are `{"payload":..,"topic":..}`. Home Assistant discovery is serialized the same way. Its
    harness uses zigbee2mqtt's real `stringify`, and its fixture test compares bytes. **8.2
    therefore doesn't need field order**: any `Serialize` struct comes out sorted.
  * Fixed on the way:
    * zigbee2mqtt's `ensureInSettings`: a database device or group missing from
      `configuration.yaml` is added at startup (`Config::ensure_group`), group 901 excepted
      (`types::DEFAULT_BIND_GROUP_ID`);
    * binds to a group or endpoint missing from the database are left out, as herdsman drops
      them;
    * unknown attributes of a reporting are named `attr<id>`;
    * a disabled device gets no custom clusters (herdsman-converters' `start` event skips it);
    * definitions carry `version: "0.0.0"` and the `icon` option, with `$zigbeeModel` /
      `$model` filled in;
    * custom clusters carry their `manufacturerCode` and their attributes' `write` / `min` /
      `max`. The device scripts and native clusters got the attributes' metadata later
      (what is left: [notes/custom-attribute-metadata.md](notes/custom-attribute-metadata.md)).
  * The rendering moved from `z2m/bridge/mod.rs` to `z2m/bridge/snapshots.rs`.
* **8.2:**
  * `#[derive(Serialize)]` structs, next to the code that builds them: `bridge/devices`,
    `bridge/groups`, `bridge/definitions` in `snapshots.rs` (herdsman's cluster table and action
    names stay embedded as `RawValue`); `bridge/event` (`BridgeEvent`, tagged
    `{"type", "data"}`), `bridge/info`, and the online / offline payload of `bridge/state` and
    availability (`online_payload`, also used by Home Assistant discovery) in `payloads.rs`;
    `bridge/health` in `health.rs`; the `device` object of `include_device_information` in
    `state.rs`. Values zigbee2mqtt leaves `undefined` are `Option`s skipped when `None`.
  * `Definition::payload_with` returns a typed `DefinitionPayload` (zigbee2mqtt
    `getDefinitionPayload`); `payload()` still gives JSON for the device tests and `--print`.
    `Bus::event` takes any `Serialize`.
  * Open values stay `Json`: exposes inside a definition are `Expose`s, the settings in
    `bridge/info` (`config`) and `config_schema`, a reporting's `reportable_change`.
  * Fixed on the way, from zigbee2mqtt 2.14.3's source:
    * `bridge/health` (written with `JSON.stringify`, so its key order counts) has no
      `healthy` key, comes in zigbee2mqtt's order (`response_time, os, process, mqtt,
      devices`), rounds percentages and messages per second to 4 places, takes `uptime_sec`
      rounded down, and counts messages per second from a device's first message since the
      last reset. The first message comes after one interval (was at startup);
    * `device_interview` leaves `definition` out when there is none (was `null`);
    * the `device` object of a state message leaves out values the device record lacks (was
      `null`).
* **8.3:**
  * Every request's `type Response` is a `#[derive(Serialize)]` struct, next to its handler.
    Shapes several requests answer with are in `requests/mod.rs`: `Empty`, `IdResponse`,
    `Renamed`, `EntityOptionsResponse`. The envelope is a struct (`Envelope`). The tables
    still hold `Json` at their boundary (`router::to_json`), where the handler types are
    erased.
  * The network map: `Node`, `Link` and `RouteEntry` serialize as zigbee2mqtt's raw map, and
    `render.rs` reads them instead of JSON. The response is `NetworkMapResponse`
    (`{type, routes, value}`, where `value` is the raw map or a text). The raw action's reply is
    `ZclPayload`, and the OTA responses are `OtaResponse`.
  * Fixed on the way, from zigbee2mqtt 2.14.3's source:
    * `device/bind` / `unbind` echo the request's `from` (was the resolved friendly name) and
      leave out `to_endpoint` when not given (was `null`);
    * `device/reporting/configure` leaves out `endpoint` and `reportable_change` when not
      given (were `null` and `0`);
    * `device/reporting/read` takes `manufacturer_code`, zigbee2mqtt's key (was
      `manufacturerCode`), echoes it when given, and leaves out a missing `endpoint`.
  * The only `json!` left in `z2m/` outside tests is in Home Assistant discovery, which "done
    when" leaves out.

**Base:** zigbee2mqtt ships `dist/types/api.d.ts` (`Zigbee2MQTTAPI`), with the request and
response payload per topic. [api.md](api.md) lists 54 requests.

**Sub-steps:**

* **8.1 Router tables:** `BRIDGE_REQUESTS`, `DEVICE_REQUESTS` and `GROUP_REQUESTS` replace the
  string matches. `handler(fn)` adapts `async fn(&Api, Req) -> Result<Resp, ApiError>` and does
  the parsing (`payload::parse`), the envelope and the transaction.
* **8.2 Snapshot DTOs**, `#[derive(Serialize)]` (field order doesn't matter, see 8.4):
  * `bridge/devices` (device, definition, endpoints; exposes stay as `devices` renders them);
  * `bridge/groups`, `bridge/info`, `bridge/definitions`, `bridge/state`;
  * `bridge/event` variants and the availability payload.

  Open values stay `Json`: user settings in `bridge/info`, device options, converter state.
* **8.3 Response DTOs** for the 54 requests, one PR per area file in `z2m/requests/`.
* **8.4 Snapshot tests:** payloads captured from zigbee2mqtt 2.14.3 for the same `database.db`,
  with a capture script next to the `ha-discovery` harness, fixtures committed.

**Done when:** `json!` in `z2m/` appears only in tests; router tables exist; snapshot tests
cover `bridge/devices`, `bridge/info`, `bridge/groups` and `bridge/definitions`.

### Step 9: workspace crates

**Status: 9.0 to 9.8 done** (branch `feature/modularity`). How it differs from the plan below:

* **a:** the adapter's types are `adapter::NetworkConfig` and `adapter::SerialConfig`, because
  `znp::NetworkOptions` already names herdsman's `Models.NetworkOptions`. `NetworkSettings` is
  gone (it had no derives): `Config::network()` returns a `NetworkConfig`.
  `SerialSettings::adapter_config()` resolves the defaults, checks `serial.port` and parses
  `serial.adapter`. The error texts are unchanged.
* **b: dropped.** In the crate map, `bus.rs` goes to `api` and `config` to `app`, so
  `bus → config` already points down. Moving `Delivery` into `bus.rs` would make `config`
  (`DeviceSettings::delivery`) depend on `api`, a cycle.
* **c:** done before step 9. `z2m/` no longer calls `transport/`, and the log level follows the
  settings. `log_layer.rs` moves with `api` in 9.7.
* **d:**
  * Every simulator test that builds an `App` is now in `app/sim_tests/`: interview, configure,
    multi endpoint, binds / reporting / tables, groups, IAS, restored bindings, raw, join
    policy, and the EZSP install code. The plan put them in `core`'s tests, but they need an
    `App` as host, which `core` can't build once it is a crate of its own.
  * The OTA tests go through the bridge's request parsing, so they are in
    `z2m/requests/ota_sim_tests.rs`.
  * The startup and backup tests stay in `adapter/{znp,ezsp}/sim_tests.rs`.
  * `adapter/test_support.rs` holds only the simulators: `simulator`, `connect`, `temp_dir`,
    `wait_for`, plus `znp::{COORDINATOR, network, simulator, start}` and
    `ezsp::{NCP_IEEE, network, simulator, start}`.
  * `on_adapter` and `interviewed` moved to `app/test_support.rs`.
  * The `test-support` features come with the extraction (9.3 `adapter`, 9.4 `devices`, 9.6
    `app`), because in one package they would do nothing.
* **e:** deferred to 9.4, for the same reason. Also at 9.4, `devices_dir_for_tests` reads
  `CARGO_MANIFEST_DIR` itself, since the crate is `devices/`.
* **f:** `build/main.rs` only calls the independent modules `devices.rs`, `zcl_commands.rs`
  and `rustc_version`. One package can't have three build scripts, so each moves with its
  crate (9.1, 9.4, 9.7), and `build/` is deleted with the last one.
* **9.1:** `crates/protocol` (`zigbee2mqtt-rs-protocol`, 0.8.2) holds `protocol/` as its root
  (`zcl`, `zdo`, `ota`, `install_code`), plus `types` and `js`.
  * Its dependents use it under the key `protocol` (`package = "zigbee2mqtt-rs-protocol"`), so
    the paths read `protocol::zcl`, `protocol::types::Ieee` and `protocol::js`.
  * No item needed a wider visibility.
  * `IntFormat::len` got an `#[expect(clippy::len_without_is_empty)]`, now that it is public.
  * `build.rs` is the former `build/zcl_commands.rs`. Clippy skips `print_stdout` in files
    named `build.rs`, so it has no `#[expect]`.
  * `aes` and the `serde_json` build dependency left the root package.
  * `cargo package -p zigbee2mqtt-rs-protocol` packs and verifies 23 files (73 KiB compressed).
* **9.2:** `crates/model` (`zigbee2mqtt-rs-model`, 0.8.2) holds `database` and `util`. It is
  used under the key `model` (`model::database::DeviceRecord`, `model::util::FileWrite`).
  * `devices/model.rs` is now `devices/converter_model.rs`. A local `model` module made `model::`
    ambiguous in the modules that glob-import `devices::*`, and it would clash again when
    `devices` becomes a crate.
  * The first `test-support` feature: `DeviceRecord::test_copy`, `Database::pending` and
    `util::with_utc_offset` (with the time zone override in `local_utc_offset_at`) are
    `cfg(any(test, feature = "test-support"))`. The root package turns the feature on in its
    `[dev-dependencies]` only, so normal builds leave it off (`cargo tree -e features`).
  * `futures` is a dev-dependency of `model`, for one store test.
  * A crate whose dependencies aren't on crates.io yet packages together with them:
    `cargo package -p zigbee2mqtt-rs-protocol -p zigbee2mqtt-rs-model` packs and verifies both.
* **9.3:** `crates/adapter` (`zigbee2mqtt-rs-adapter`, 0.8.2) is the former `adapter/`, with
  `mod.rs` as `lib.rs`. It is used under the key `adapter`.
  * `test_support` is `cfg(any(test, feature = "test-support"))`, and the feature turns on the
    optional `zigbee-sim` dependency. The root package enables it in `[dev-dependencies]`.
  * Built as library code, `test_support` uses `expect` with a reason instead of `unwrap`.
  * `BROADCAST_ROUTERS` and `BROADCAST_RX_ON_WHEN_IDLE` are `pub` now.
  * The root package no longer depends on `zigbee2mqtt-rs-ezsp`, `zigbee-znp`, `tokio-serial` or
    `socket2`, so naming EZSP or ZNP types outside the adapter is a compile error.
    `zigbee-primitives` is a dev-dependency (the simulator tests).
  * `cargo package` of `protocol`, `model` and `adapter` together packs and verifies all three,
    with `-ezsp` 0.2.3 from crates.io.
* **9.4:** `devices/` is the crate `zigbee2mqtt-rs-devices` (0.8.2), a workspace member next to
  `crates/*`. Its Rust is in `devices/src/` (the former `src/devices/`, `mod.rs` as `lib.rs`), and
  the scripts stay in the brand folders. It is used under the key `devices`.
  * `devices/build.rs` is the former `build/devices.rs`. It scans the crate's own directory and
    skips the top-level `src/` and `target/`. `build/main.rs` only records `RUSTC_VERSION`
    (until 9.7).
  * Paths that came from `CARGO_MANIFEST_DIR` now use the crate's directory itself. The
    `docs/devices.md` check reads `../docs`.
  * The registry's test helpers (`bundled_for_tests`, `devices_dir_for_tests`) and
    `Registry::store` are behind the `test-support` feature (9.0e).
  * `include = ["/build.rs", "/src", "/**/*.rhai"]`: the package holds 4,144 files, 1.1 MiB
    compressed (6.8 MiB raw), and verifies together with `protocol` and `model`.
  * The root package dropped `rhai` and `/devices` from its `include`.
  * The scripts' `src/devices/*.ts` comments name herdsman-converters' files, so they stay as
    they are.
* **9.5:** `crates/zigbee` (`zigbee2mqtt-rs-zigbee`, 0.8.2) is the former `core/`. It is named
  `zigbee` everywhere (folder, package, dependency key), because `core::` names Rust's own `core`
  library (`zigbee::Zigbee`, `zigbee::Host`). "The core" stays the name of the layer in prose
  and in its types (`CoreEvent`, `CoreError`).
  * **The core's tests keep running in the core**, on a test host: `zigbee::test_support::test_core`
    builds a core and a `TestHost`. The host merges and records what the core publishes, answers
    with the options a test sets, and records the `elapsed` questions.
    * What tested `App`'s side moved to `app/tests.rs`: the `elapsed` / `last_seen` policy,
      `cache_state`, an option change restarting the poll, and `App::forget` as a whole.
    * The core keeps its half of each: which arguments the core passes to `Host::elapsed`,
      `start_polls` following the options, and `Zigbee::forget`.
  * `tasks.rs` moved to `model::tasks`. Every layer from the core up spawns through it, and the
    crate map hadn't placed it. `model` now uses `tokio-util` and needs tokio's `macros` feature
    (`select!`). The workspace build had hidden that through feature unification; `cargo package`
    caught it.
  * The layering test `imports_nothing_from_the_layers_above` is gone: the crate boundary
    enforces it.
  * Now `pub`: `KeyError::new` / `result`, `Zigbee::device_snapshot` / `request_leave` /
    `zcl_leave_group`.
  * Behind `test-support`: `Zigbee::pending_timers` / `pending` / `insert_group_member`.
  * Packaging: `cargo package` verifies unpublished dependencies through a temporary registry. In
    the shared `target/` it reuses a dependency compiled in an earlier run with the same version
    (registry crates count as immutable). So verify with a separate `CARGO_TARGET_DIR`. The five
    crates pack and verify together.

**Crate map** (D2, D3, D6):

| Crate | Directory | From | Depends on |
|---|---|---|---|
| `zigbee2mqtt-rs-protocol` | `crates/protocol` | `protocol/`, `types.rs`, `js/` | |
| `zigbee2mqtt-rs-model` | `crates/model` | `database/`, `util.rs` | protocol |
| `zigbee2mqtt-rs-adapter` | `crates/adapter` | `adapter/` | protocol, `-ezsp`, `zigbee-znp` |
| `zigbee2mqtt-rs-devices` | `devices/` | `src/devices/`, `build/devices.rs` | protocol, model |
| `zigbee2mqtt-rs-zigbee` | `crates/zigbee` | `core/` (step 5) | protocol, model, adapter, devices |
| `zigbee2mqtt-rs-app` | `crates/app` | `app/`, `config/`, persistence, extensions | core and below |
| `zigbee2mqtt-rs-api` | `crates/api` | `z2m/`, `bus.rs`, `log_layer.rs`, `sysinfo.rs` | app and below |
| `zigbee2mqtt-rs-transport` | `crates/transport` | `transport/` (MQTT, WebSocket) | api |
| `zigbee2mqtt-rs` | `.` | `main.rs`, `runtime.rs`, `bin/*` | all |

**9.0 Cycle breakers.** Each is small, independent and can be done any time, even before
step 1:

* **a. adapter → config:** `NetworkSettings` and `SerialSettings` are used in `adapter/mod.rs`,
  `ezsp/` and `znp/`, and by `backup.rs::matches`. They get adapter-owned `NetworkOptions` /
  `SerialOptions` (plain structs). The settings types keep the serde and `EnvOverride` derives and
  convert into them. Moving the settings structs into `adapter` would break the derive, whose
  trait lives in `config`.
* **b. bus → config:** `Delivery` moves into `bus.rs`.
* **c. z2m → transport:** `requests/bridge.rs:86` calls `transport::log_layer::set_log_level`.
  `log_layer` publishes `bridge/logging`, so it moves to `z2m/`, and its global `OnceLock`s become
  a `LogControl` handle. The other edge (`websocket` → `Bridge::all_states`) points down already.
* **d. adapter tests → upper layers:**
  * `znp/sim_tests/{mod,raw}.rs` (interview, bind, reporting through `Controller`) move to
    `core`'s tests.
  * `znp/sim_tests/ota.rs` moves to `app`'s tests.
  * Startup simulator tests stay in `adapter`.
  * The simulator builders (`test_support.rs`) go behind a `test-support` feature.
* **e. Test helpers across crates:** `Registry::bundled_for_tests`, `devices_dir_for_tests` and
  `cached_for_tests` go behind `devices`' `test-support` feature (`#[cfg(test)]` isn't visible
  across crates).
* **f. Build script split:**
  * `zcl_commands` goes to `protocol`'s `build.rs`, with `herdsman_clusters.json`;
  * script bundling goes to `devices`' `build.rs` (skipping `devices/src/`);
  * `RUSTC_VERSION` goes to `api`'s `build.rs`, for `bridge/info`;
  * `build/` is deleted.
* **9.6:** `crates/app` (`zigbee2mqtt-rs-app`, 0.8.2) holds `app/` (`mod.rs` as `lib.rs`) with
  `config/` as `app::config`. The `#[derive(EnvOverride, RequiresRestart)]` code still names
  `crate::config::…`, which resolves inside the crate.
  * `app::test_support` is behind `test-support` (the bridge's tests use it). The feature turns
    on the adapter's and devices' `test-support`. Built as library code, it uses `expect` instead
    of `unwrap`.
  * `EventHub` and its `subscribe` / `emit` are `pub`: the coalescing tests build their own.
    Nothing else needed a wider visibility.
  * The root package dropped `serde_yaml`, `serde_path_to_error`, `ureq`, `tokio-util` and
    `zigbee2mqtt-rs-derive`.
  * Packaging verifies with `-p zigbee2mqtt-rs-derive` in the set: crates.io's `-derive` 0.1.0
    predates `RequiresRestart`, so **`-derive` needs a new version before publishing** (it is
    still 0.1.0 locally).
* **9.7:** `crates/api` (`zigbee2mqtt-rs-api`, 0.8.2) holds `z2m/` (`mod.rs` as `lib.rs`), with
  `bus`, `sysinfo` and `log_layer` as modules of the crate. `crate::z2m::` became `crate::`, and
  `pub(in crate::z2m)` became `pub(crate)`.
  * The one upward edge was a test: `websocket_frames_are_unchanged` (the bridge's messages framed
    as the WebSocket sends them) called `transport::websocket::frame`. `frame` and
    `parse_payload` work on bus types only, so they moved to `api::bus`, with the test of
    `frame` and its `reference_frame`. MQTT and the WebSocket import them from there.
  * Public for the root package: the modules `bus`, `homeassistant` and `log_layer`. Nothing else
    needed a wider visibility.
  * `build.rs` is the former `rustc_version` of `build/main.rs` (`RUSTC_VERSION` for
    `bridge/info`), with `rerun-if-changed=build.rs`, so it doesn't run again on every source
    change. `build/` is gone: the root's `build` and `include` lines, and `COPY build build` in
    the Dockerfile. `ci/build.sh` only calls `docker build`.
  * The root package dropped `chrono`, `flate2`, `hex`, `indexmap`, `sha2`, `thiserror`,
    `parking_lot` and its dev-dependencies except `tokio-tungstenite`: none of its tests use the
    `test-support` helpers any more.
  * The bridge-snapshot and ha-discovery tests now run with `-p zigbee2mqtt-rs-api`: a plain
    `cargo test` in the root covers only the root package (CLAUDE.md section 9 says
    `--workspace`).
  * `touch crates/api/src/lib.rs && cargo build` recompiles only `api` and the root.
  * `cargo package` verifies the eight crates together (derive included); `api` is 56 files,
    126 KiB compressed.
* **9.8:** `crates/transport` (`zigbee2mqtt-rs-transport`, 0.8.2) is the former `transport/`
  (`mod.rs` as `lib.rs`): `mqtt` and `websocket`. No item needed a wider visibility, and its
  tests need no `test-support` helpers.
  * The root package holds only `main.rs`, `runtime.rs` (the wiring), `lib.rs` and the binaries.
    It dropped `axum`, `rand`, `rumqttc`, `rustls`, `webpki-roots`, `serde`, `tower-http` and
    tokio's `net` / `io-util`; `futures` became a dev-dependency (`tests/websocket_api.rs`).
  * Done-when checks: touching `crates/api/src/lib.rs` recompiles `api`, `transport` and the root
    (`transport` alone: `transport` and the root); `cargo package` verifies all ten packages
    together, the root included (`transport` is 10 files, 26 KiB compressed; the root 14 files,
    48 KiB).
  * The Docker image builds (static binary, release with LTO) without `build/`.
  * With that, step 9's "done when" holds.

**9.1–9.8 Extraction**, one crate per PR, bottom up: protocol → model → adapter → devices →
core → app → api → transport. Each PR:

* moves the files;
* turns the `pub(crate)` items that the compiler names into `pub` (as few as possible);
* moves the lints to `[workspace.lints]` (already there).

**Packaging:**

* The binary `zigbee2mqtt-rs` (with its commands `validate` and `print-definition`) stays in the root package, so
  `cargo install zigbee2mqtt-rs` still installs them.
* Publishing goes bottom up, like `-ezsp` and `-derive` today. The `devices` crate carries the
  scripts (17 MB raw, already part of today's package); `cargo package` must stay under
  crates.io's 10 MB compressed limit.
* Dockerfile: `COPY build build` goes; the `crates` and `devices` copies already exist. Check
  `ci/build.sh`.

**Docs:**

* CLAUDE.md section 1 becomes a crate table, and every path in section 2;
* README layout table (line 228);
* migrate-converter: `SKILL.md`, `references/native-code.md` (12 paths), `rhai-api.md` and the
  scripts;
* `debug-device` and `ha-discovery` skills;
* architecture.md 2.1.

**Risks:**

* Orphan rules: avoided by 9.0a. `From<CoreError> for ApiError` is local to `api`.
* Feature unification (Rhai `sync`, Tokio features) is per workspace; check `cargo tree -e
  features`.
* `rerun-if-changed` paths in the moved build scripts.

**Done when:** the dependency direction is a compile error; `touch crates/api/src/lib.rs &&
cargo build` doesn't rebuild `devices`; `cargo package` succeeds for every crate; the Docker
image builds.

### Step 10: request engine

**Status: 10.1 to 10.5 done** (10.2 without three Z-Stack steps, see 10.2b; branch
`feature/modularity`). How it differs from the plan below:

* **10.1:** the queue is `RequestQueue` (`crates/zigbee/src/request/queue.rs`), a port of
  herdsman's `Queue`: the oldest waiting job whose key isn't running starts next, so a busy
  device holds up no other. `Link` (`request/link.rs`) owns the adapter and the queue and is the
  only way to it:
  * `request` (a frame and the wait for its response in one job, keyed by the network address),
    `send` (keyed, no response), and `multicast`, `permit_join`, `add_install_code`, `backup`
    (no key). `set_transmit_power` stays outside the queue, as before.
  * The adapter crate lost `Queued` and `AdapterOptions::concurrent`. `App::new` builds the `Link`
    from `advanced.adapter_concurrent` (0 or none: `Adapter::default_concurrent`).
    `Zigbee::adapter()` became `has_adapter()`.
  * A dropped future (a cancelled request) gives its place away. A request registered for a
    response is forgotten when its `Waiter` drops, so a failed send no longer leaves it
    registered.
  * The default response, the read response and `send_default_response` share
    `Zigbee::send_frame` instead of three hand-built frames.
  * The OTA simulator tests showed the ordering: the simulated ZBMINIR2 lacked SONOFF's
    `0xfc11` cluster, so configure's read of `externalTriggerMode` timed out after 10 s and the
    OTA answers waited behind it, as they would in herdsman. The simulated device now has the
    attribute, as the real one does.
* **10.2:** the retries stay in each adapter's send future (herdsman runs them inside its queue
  job too), not in a shared `RequestEngine` policy: the two families retry on different
  signals (Ember on the NCP's send status, Z-Stack on `AF_DATA_CONFIRM`).
  * `Adapter::send_unicast` takes an `adapter::Unicast` (moved down from the core) with
    `expects_response` and `disable_recovery`.
  * **Ember** (`ezsp/send.rs`): a ZCL frame gets 3 attempts, 500 ms after `BUSY` /
    `MAX_MESSAGE_LIMIT_REACHED`, 1500 ms after `NETWORK_DOWN` (an ASH send window that is full
    counts as `NO_TX_SPACE`, `NotConnected` as `NOT_CONNECTED`); other statuses fail at once.
    `RETRY` is cleared when no response is asked for; ZDO frames get one attempt. A group frame
    holds its place for 500 ms. The EZSP crate got the statuses (both widths).
  * **Z-Stack** (`znp/send.rs`): a ZCL frame waits for its `AF_DATA_CONFIRM` (10 s) and is sent
    again up to 5 times on the recoverable statuses (2 s pauses, route discovery, network
    address check, as herdsman orders them). The error is herdsman's `Data request failed with
    error: 'MAC_NO_ACK' (0xe9)`. Group frames wait for their confirm (3 s), retry on a busy
    channel or full buffers, then hold 200 ms. A failed node descriptor request is sent again
    after a route discovery.
  * **Response timeout recovery** stays in the core: `Link::request` takes a closure that
    registers the response wait, and after a `ResponseTimeout` (without `disable_recovery`) it
    calls `Adapter::recover_unanswered` and, if that returns true (Z-Stack, ZCL), sends and
    waits once more in the same job. Unlike herdsman, the resend starts the data confirm
    attempts afresh.
  * **EmberZNet's `messageSentHandler`** (`ezsp/sent.rs`, herdsman `onMessageSent`): a failed
    delivery ends the request at once (`Delivery`, which `send_unicast` returns), and a group
    is registered in the NCP's multicast table after the first frame to it.
  * `ZclRequest::disable_recovery`; herdsman's `Device.ping(disableRecovery)` is
    `Zigbee::ping`, and the availability ping recovers only on its second attempt, like
    zigbee2mqtt's `ping(!available || i !== 2)`. Rhai gets the option with `sendPolicy` (10.3).
  * Frames of the Zigbee Direct cluster (`0x003d`) are sent with APS encryption on both
    families, as in herdsman.
* **10.3:** `protocol::zcl::SendPolicy` with herdsman's names and `SendPolicy::default_for`
  (herdsman's `defaultSendPolicy`, by command ID alone, so genOnOff `on` is `immediate`).
  * The options a `ZclAction` doesn't carry go into `Action::WithOptions { options: ZclOptions
    { profile, send_policy, disable_recovery }, action }`, which replaces `WithProfile`;
    execution passes `&ZclOptions` down (`zcl_for`, `execute_zcl`), and `ZclRequest::options`
    applies them. Rhai: `#{ send_policy: "queue", disable_recovery: true }` next to `profile`.
  * herdsman's own `immediate` call sites: the interview's genBasic reads, IAS enrollment
    (also herdsman-converters' `ensureLumiIasEnrollment`, our native `EnsureIasEnrollment`),
    the ping, OTA `imageNotify` (`send_zcl_response` takes the policy), and zigbee2mqtt's
    OTA read of `swBuildId` before the update.
  * herdsman-converters call sites: none of our ports has one (NYCE's enrollment is NCZ-3011
    only, profalux's battery poll MAI-ZTP20*, the Bosch, Danfoss, Lumi FP300 / W600 and
    `writeTimeDaily` users aren't ported; `generateDefinition` reads only the cache here).
  * No behaviour changes yet: `ZclRequest::send_policy` is read by 10.4's queue.
* **10.4:** `request/pending/`: `PendingRequests`, an aggregate under the core's lock (herdsman's
  `RequestQueue` per endpoint and `pendingRequestTimeout` per device), cleared by `forget`.
  * `Zigbee::zcl_exchange` is herdsman's `endpoint.sendRequest`: `filter` (unless `bulk`), then
    `immediate` or no timeout is sent, `bulk` queued, anything else sent and queued when that
    fails. The caller waits for the queued request; callers merged by `filter` get the same
    reply or error. A queued request keeps its sequence number and goes to the device's network
    address at the time it is sent.
  * `filter` works on the encoded payload: `keep-payload` compares bytes, `keep-command` /
    `keep-cmd-undiv` split read and write payloads into attribute records
    (`zcl::write_records`). Unlike herdsman, a global and a cluster specific command with the
    same ID are told apart (herdsman throws a TypeError on one such case).
  * The flush (`send_pending`, herdsman `RequestQueue.send`): expired requests fail with their
    last error (`Request rejected before first send` if never sent), `bulk` ones only when fast
    polling, one flush per endpoint at a time unless fast polling. Expiry is checked only then,
    as in herdsman: a request waits until the device is heard from.
  * The implicit check-in (moved here from 10.5, or nothing would flush the queue): any ZCL
    frame of the device but genPollCtrl's, its announce and its join (`poll_control.rs`).
  * `pendingRequestTimeout` at load from `database.db`; `DeviceField::CheckinInterval` (the
    quirk, which replaces `Extra("checkinInterval")`) and the interview reset it. The value
    stays in the record's `extra` (`DeviceRecord::checkin_interval`), so a stored `null`
    round-trips; `js::number_json` (moved from `devices::number`) writes it.
  * The interview binds genPollCtrl to the coordinator and reads `checkinInterval`
    (`immediate`, divided by 4) on each endpoint with it; a failure is only logged.
  * When stopping, requests still queued fail (`reject_pending_requests`), so the requests in
    flight that wait for them don't hold up the stop; herdsman's process just exits.
* **10.5:** `Zigbee::check_in` (`poll_control.rs`), herdsman's `Device.onZclData` for a
  genPollCtrl `checkin`, spawned after the converters got the message:
  * with requests waiting or the interval unknown: `checkinRsp {startFastPolling: 1,
    fastPollTimeout: 0}` with the check-in's sequence number (`immediate`, no default response),
    the interval read if unknown, `send_pending(ieee, true)` (`bulk` too), then `fastPollStop`
    (also after a failed read); otherwise `checkinRsp {startFastPolling: 0}`.
  * The check-in gets no generic default response (`wants_default_response`, like the IAS
    enroll request); a failed one is logged and answered with a FAILURE default response, even
    when the check-in disabled default responses, as herdsman's `sendDefaultResponse` does.
  * The default response frame is built in one place (`request::default_response`);
    `send_default_response` takes the status. `protocol::zcl::status::{SUCCESS, FAILURE}`.
  * An interval read at check-in is stored as `Change::Volatile`: herdsman keeps it in memory
    and writes it with the device's next `save()`.
  * Converters still get the check-in, so Legrand's `stop_poll_on_checkin` sends its own
    `fastPollStop`, as in zigbee2mqtt.
* **10.2b (open):** zigbee-znp 0.4.0 has no `UTIL_ASSOC_GET_WITH_ADDRESS` / `REMOVE` / `ADD`,
  `ZDO_EXT_ROUTE_DISC` or `ZDO_NWK_ADDR_REQ` (and no raw MT requests). Until it does, a route
  discovery is only its 3 s settling pause, the network address check does nothing, and the
  association table rewrite (`MAC_TRANSACTION_EXPIRED`, response timeout) is left out. `Unicast`
  then needs the device's IEEE address.

**herdsman, for reference:**

* **Adapter queue** (`utils/queue.js`): `Queue(concurrent).execute(fn, key)`.
  * ZCL unicasts and ZDO requests are keyed by network address on Ember (`emberAdapter.js:1382,
    1522`) and Z-Stack (`zStackAdapter.js:363, 367`), so **two requests to one device never run
    at once**.
  * The permit is held **through the response wait**.
  * Today: one permit per frame, released when the frame is handed to the coordinator, and
    nothing per device.
* **Ember send retries:** 3 attempts; on `BUSY` defer 500 ms, on `NETWORK_DOWN` 1500 ms.
  **Z-Stack** recovers failed AF frames in `sendZclFrameToEndpointInternal` (route discovery,
  network address lookup, retry); today this is a README gap.
* **`sendPolicy`** (`endpoint.sendRequest`, `helpers/request.js`, `helpers/requestQueue.js`):
  * Policies: `immediate`, `bulk`, `queue`, `keep-payload`, `keep-command`, `keep-cmd-undiv`.
  * The default comes from a table by ZCL command ID (read: `keep-payload`, write:
    `keep-command`, responses: `immediate`, ...). herdsman also looks cluster-specific commands
    up in that table by ID. That is a quirk, ported as is and pinned.
  * A device without `pendingRequestTimeout` sends right away, and a failure is final.
  * With a timeout, a failed send is queued until it expires; `bulk` is queued directly.
  * `filter()` drops superseded queued requests: `keep-payload` merges identical payloads,
    `keep-command` removes overlapping attributes, and the rest are rejected with
    `Request superseded`.
* **`pendingRequestTimeout`** (`device.js`):
  * Set at load: 0 by default; 86 400 000 ms if an endpoint has the `genPollCtrl` input cluster;
    `checkinInterval × 1000` if the database has `checkinInterval` (also set by
    `quirkCheckinInterval`).
  * The interview binds `genPollCtrl` to the coordinator and reads `checkinInterval` (in
    quarter seconds, divided by 4).
* **Check-in:** a `genPollCtrl` `checkin` with requests pending, or with the interval unknown,
  gets this handling:
  1. reply `checkinRsp {startFastPolling: 1, fastPollTimeout: 0}` with the check-in's TSN, no
     default response;
  2. read the interval if it is unknown;
  3. send the pending requests (including `bulk`);
  4. send `fastPollStop`.

  Otherwise the reply is `checkinRsp {startFastPolling: 0}`. **Any** other message from the
  device sends its pending non-bulk requests (`implicitCheckin`, `controller.js:541, 651, 776`).

**Today:**

* `genPollCtrl` is in `IGNORED_CLUSTERS` (`incoming/mod.rs:318`), and there is no check-in
  handling.
* Actions have no send policy, so the Rhai ports dropped the `sendPolicy` options. Examples:
  herdsman-converters' `bosch`, `danfoss`, `lumi`, `profalux`, `nyce`, the `genTime` write in
  `modernExtend` (`queue`), and `utils` (`immediate`).

**Sub-steps:**

* **10.1 Per-request permits and per-device keys:**
  * the semaphore moves from `adapter/queue.rs` into `RequestEngine`;
  * a permit covers send plus response wait;
  * requests to the same network address run one at a time, in order.
* **10.2 Retry policies:** compare EZSP with Ember's retries and port what is missing; port the
  Z-Stack AF recovery (removes the README gap). Simulator tests per family.
* **10.3 `SendPolicy`** on ZCL actions, with the default table, and the `sendPolicy` option in
  Rhai. Re-port the herdsman-converters call sites above.
* **10.4 Pending queue** per endpoint:
  * expiry and `filter` semantics;
  * `pendingRequestTimeout` from the database at load;
  * the interview binds `genPollCtrl` and stores `checkinInterval`;
  * the implicit check-in on any incoming message (moved from 10.5).
* **10.5 Check-in handling** as above.

**Risks:** per-device ordering changes timing everywhere (configure, OTA, availability pings).
The permit held through the response wait lowers throughput on Z-Stack < 3.x.0 (2 permits), as
in herdsman. Run the full simulator suite and test on real hardware before release.

**Tests:**

* herdsman's `requestQueue` cases, with values from its test suite;
* a simulator test: a command to a device with `checkinInterval` fails, is queued, and is
  delivered after the check-in, between `checkinRsp` and `fastPollStop`;
* two requests to one device never overlap;
* the permit count covers whole requests.

**Docs:** migrate-converter `rhai-api.md` (`sendPolicy`), README gaps, architecture.md 4.3.

**Done when:** a command to a sleeping end device is delivered on its next check-in; the
`sendPolicy` options of herdsman-converters port 1:1.

### Step 11: `Action` core and continuations

**Status: done** (11.4 in parts a to f) (the inventory below). How 11.2 differs from the plan below:

* The continuation returns what a `/set` converter returns (`SetResult`: actions and state), not
  only actions: herdsman's converters return their state after the awaited read. `execute` /
  `execute_on` return the state the continuations produced (`CoreResult<Payload>`; a `Vec` of
  actions merges it, later wins); `App::set_on` / `set_group` add it to the converter's state, so
  the `optimistic` option and the endpoint postfix apply. Other callers ignore it.
* `ReadFailure::{Fail, Continue}`: `Continue` (`.optional()`, Rhai `on_failure: "continue"`) runs
  the continuation without values, herdsman's `try { await read } catch { }`.
* `GroupRead::{Multicast, Member}`: a group's read is multicast and the continuation gets no
  values (herdsman `group.read`), or goes to the group's first member endpoint whose device is
  known (`.from_member()`, Rhai `group: "member"`, herdsman `getEntityOrFirstGroupMember`;
  corrected in 11.3, it first read the member whose converter was picked). The continuation's
  actions go to the target either way.
* `with_default_endpoint` reaches the read and the continuation's actions.
* Rhai: `zcl::read_then(zcl::read(..), |values, meta| #{ actions, state }, #{ on_failure, group })`.
  The closure is called after the script returned; the engine and AST of the running script
  (`script::call::RUNNING`) keep its captures and functions. A `throw` in it keeps Rhai's wrapper.
* The end-to-end `/set` test (`crates/app/src/sim_tests/read_then.rs`, real ZNP frames) loads
  a Rhai definition for the simulated plug, as the simulator doesn't answer genLevelCtrl
  commands (a light's flow fails there with `UNSUP_COMMAND`).

How 11.3 went:

* `Action::Wait { ms }` (herdsman `await utils.sleep(ms)`, Rhai `zcl::wait(ms)`), unlike
  `Delayed` (`setTimeout`). Rhai scripts that use `zcl::delayed` for an awaited sleep are not
  changed here; they were changed afterwards: Nous H1Z `system_mode` and vsmart
  `led_brightness_levels` use `zcl::wait`, SLACKY-DIY's `readAfterWriteTime` stays `delayed`
  (zigbee2mqtt's `setTimeout`). The port pipeline maps `utils.sleep` in configure to `zcl::wait`.
* A continuation of a group's actions gets the group's options and state, as the group `/set`
  does: `Host::converter_context` takes an `EntityId` (`App::group_converter_context`), and the
  core passes `target.entity()` (`ForDevice` too, which had the same flaw).
  `ReadThen::for_set(set, read, |values, set| ..)` gives a `/set` converter's continuation its
  `SetMeta` again (message, endpoint name, group).
* `DeviceField::EntityMeta { endpoint, key }`: herdsman `entity.meta[key]` + `save()`, the
  endpoint's `meta` in `database.db`, or the group's (`set_group_meta`, also for group targets,
  where other `SetDeviceField`s are skipped). `SetMeta::entity_meta` reads it; `GroupMeta`
  carries the group's `meta`.
* `light_onoff_brightness`, turning on with a transition or after a transition to off: the
  `onLevel` read (`.optional()`) unless `level_config.on_level` gives it or `onLevelSupported`
  is false; 0 (or a failed read, or a group, whose read answers nothing) marks the entity and
  uses the remembered brightness. The cached-attribute fallback is gone. A successful read
  without `onLevel` (herdsman `{}` for a queued request: `brightness = undefined`, On / Off) is
  treated like a failed one; lights don't queue.
* `brightness_move: stop`: Stop, `Wait(500)`, `onOff` then `currentLevel` read from the light or
  the group's first member; their state is the `/set`'s, a failed read fails it.
* `light::read_after`: the stop of `hue_move` / `saturation_move` / `color_temp_move` and the
  `hue_step` / `saturation_step` / `color_temp_step` wait and read (the light or the group's
  first member) instead of a `Delayed` read; Gledopto's GL-S-007ZS / GL-C-009 wait a second
  after the On. Philips' and TS0505B's `setTimeout` reads stay `Delayed`.
* Expected values from zigbee2mqtt 2.14.3's `test/extensions/publish.test.ts` and
  herdsman-converters 26.125.0's `test/toZigbee.test.ts` (`devices/src/tests/light_reads.rs`).
* Open: the light memory (`turnedOffWithTransition`, the remembered brightness) is keyed by the
  member device for a group `/set`; herdsman keys it by the group.

How 11.4 goes (decided: lowering instead of deleting the variants). Definitions keep the
derived variants as data, so configure steps stay inspectable and the tests that compare them
unchanged; `Action::lower` (`devices/src/action/lower/`, pure) gives the core actions a derived
variant stands for, and the executor runs that (one `if let Some(core) = action.lower()` at the
top of `execute_boxed`), implementing only the core set. A new derived action is a variant and a
`lower` arm, never an executor arm. In parts, each a commit:

* **a.** Continuations get a `ContinuationCx` (`values`, `meta`, `group`: the target group,
  `error`: the read error under `ReadFailure::Continue`, `coordinator`: its IEEE address) instead
  of `(values, &Meta)` (`ReadThen::new` and `for_set` keep their closures' arguments,
  `ReadThen::with_cx` takes the context). `ReadThen.read` is optional: without one the
  continuation runs right away. `ForDevice` is deleted: `Action::for_device(|dev, store, state|
  ..)` is such a `ReadThen` (its tests run it through `device_actions`). `Optional` lowers to
  `Try { [action], [] }`; `Try` logs a failure at debug when its fallback is empty.
* **b.** `IfDevice` / `IfFirmware` lower to a computed step (`then::computed`, which
  `Action::for_device` uses too) choosing the branch from the device record (a group's member),
  as the executor did (`devices/src/tests/lowering.rs`).
* **c.** `ForEachEndpoint` lowers to a computed step: `EndpointSelector::select`
  (`devices/src/action/endpoints.rs`, moved from the executor, with herdsman's `Device {ieee} has
  no {kind} cluster {cluster}`) picks the device's endpoints, and the actions are repeated for
  each with `with_default_endpoint`; a failed selection is a `Fail`, a group gets the actions
  once. `ContinuationCx.clusters` resolves the definition's custom clusters.
* **d.** `ExpectRead` lowers to a `ReadThen` whose continuation fails with the error unless the
  value was read; `ReadResult` to a `ReadThen` that logs the values and publishes them (a
  group's multicast read publishes nothing); `ScaledReporting` to a computed step building the
  `ConfigureReporting` from the cached divisor / multiplier (`Fail` when not cached). The
  device-only ones go through `lower::device_step`, which skips a group with the executor's
  debug line (`devices/src/action/lower/reads.rs`).
* **e.** `ReadInBatches` lowers to one `Try` per batch of four: a `ReadThen` failing unless all
  attributes came back, falling back to one `optional()` `ReadThen` per attribute that logs
  `Failed to read cluster {cluster} attribute {attr}: {error}` (`cx.error`, else `not read`).
  `EnsureIasEnrollment` (`lower/ias.rs`) lowers to an immediate read of `zoneState` /
  `iasCieAddr` whose continuation, unless enrolled with `cx.coordinator`, writes the CIE
  address, sends the enroll response, `Wait`s 500 ms and reads again, failing unless enrolled.
  herdsman's response (success, zone 23) is `ss_ias_zone::EnrollRsp::accept()` in `protocol`,
  which the core's interview and its `zoneEnrollReq` answer use too. The error no longer carries
  the core's `IAS CIE address:` / `IAS enroll:` context (ours, not herdsman's).
* **f.** `ZclAction::Bind` gets `to: Option<BindTarget>` (`None`: the coordinator endpoint; an
  endpoint or a group otherwise, as herdsman's `endpoint.bind(cluster, target)`). `Restore`
  (`lower/restore.rs`) lowers to a computed step giving, per endpoint of the record, an
  `Optional` `Bind` for each recorded binding (unless `Restore::Reporting`) and an `Optional`
  `ConfigureReporting` for each configured reporting, names from `ContinuationCx.clusters` (custom
  clusters included). A failure is logged by `Try`'s generic debug line instead of the core's
  `Failed to re-bind ..` / `Failed to re-setup reporting ..` (ours, at debug).

After 11.4 the executor implements the core set of 18, the 17 below plus `WithOptions` (kept as
"`Zcl` with options": merging it into `Zcl` would touch every `Zcl` site for no behaviour);
the other 10 variants are derived (`Optional`, `IfDevice`, `IfFirmware`, `ForEachEndpoint`,
`Restore`, `ScaledReporting`, `ExpectRead`, `ReadResult`, `ReadInBatches`,
`EnsureIasEnrollment`), `ForDevice` is gone.

**11.1 inventory** of today's 27 variants (files: non-test files of `devices/src` that name it,
the definition included). The plan's draft core list named `Sequence`, `If`, `Delay` and
`Publish`, which don't exist: a sequence is a `Vec<Action>`, `If` is `IfDevice` / `IfFirmware`,
`Delay` is `Delayed`, `Publish` is `PublishState`.

| Variant | Files | Class | After step 11 |
|---|---:|---|---|
| `Zcl` | 52 | core | `Zcl` with its options |
| `WithOptions` | 3 | merged | the options of `Zcl` (`ZclOptions` travels with the action) |
| `SetDeviceField` | 2 | core | device record (device only) |
| `AttachCluster` | 4 | core | device record (device only) |
| `Scene` | 4 | core | the scene store (devices and groups) |
| `PublishState` | 10 | core | publishing |
| `PublishBefore` | 2 | core | publishing, before a responder's message payload |
| `MembersState` | 2 | core | publishing (groups) |
| `Timer` | 11 | core | time, keyed |
| `CancelTimers` | 10 | core | time |
| `Delayed` | 8 | core | time, not awaited (herdsman `setTimeout`) |
| `Try` | 4 | core | control flow |
| `Retry` | 2 | core | control flow |
| `OnStatus` | 2 | core | control flow |
| `Fail` | 2 | core | control flow |
| `ExpectStatus` | 3 | core for now | a continuation on a command's response would replace it; `ReadThen` covers reads only |
| `Optional` | 21 | expandable | `Try` with an empty fallback (the debug log kept) |
| `ForDevice` | 7 | expandable | `ReadThen` without a read: one continuation type |
| `IfDevice` | 4 | expandable | a continuation choosing `actions` / `otherwise` from the record |
| `IfFirmware` | 2 | expandable | the same, on `softwareBuildID` |
| `ForEachEndpoint` | 12 | expandable | a continuation giving the actions once per endpoint (`with_default_endpoint`), once for a group |
| `Restore` | 3 | expandable | a continuation over the record's binds and reportings, each step optional |
| `ScaledReporting` | 2 | expandable | a continuation reading the cached divisor / multiplier |
| `ExpectRead` | 3 | needs `ReadThen` | `ReadThen` + `Fail` |
| `ReadResult` | 2 | needs `ReadThen` | `ReadThen` (a group's read is multicast, no values) + log + `PublishState` |
| `ReadInBatches` | 2 | needs `ReadThen` | per batch `Try { ReadThen(check all read) }`, fallback: single reads, each optional |
| `EnsureIasEnrollment` | 2 | needs `ReadThen` | `ReadThen`, write, enroll response, `Wait(500)`, `ReadThen` + `Fail` |

Two variants are missing from the core set: `ReadThen` (11.2) and `Wait(ms)`, an awaited pause
(herdsman `await utils.sleep(ms)`, unlike `Delayed`), which `brightness_move: stop` (11.3) and
`EnsureIasEnrollment` need. The core set after 11.4 is then 17: `Zcl`, `ReadThen`, `Wait`,
`SetDeviceField`, `AttachCluster`, `Scene`, `PublishState`, `PublishBefore`, `MembersState`,
`Timer`, `CancelTimers`, `Delayed`, `Try`, `Retry`, `OnStatus`, `Fail`, `ExpectStatus`.

**Sub-steps:**

* **11.1 Inventory** of the 27 variants. Each is classified as core (`Zcl`, `Sequence`, `Try`,
  `Retry`, `If`, `Delay`, `Timer`, `CancelTimers`, `Publish`, `SetDeviceField`, `Fail`), as
  expandable (built from core actions when the definition is compiled), or as needing `ReadThen`.
  The table goes in the PR.
* **11.2 `Action::ReadThen { read, then: Continuation }`.** The continuation is a native `fn` or a
  Rhai `FnPtr` compiled with the script, called as `(values, &Meta) -> Vec<Action>` outside any
  lock. A failed read fails the action, as an awaited read throws in herdsman.
* **11.3 Lights:** `onLevel` on a transition to on, and the state after `brightness_move: stop`.
  Values come from herdsman-converters' tests; this removes the README gap. (Done.)
* **11.4 Expansion,** one variant per PR (`ScaledReporting`, `ReadInBatches`,
  `EnsureIasEnrollment`, `IfFirmware`, ...): add the constructor, delete the variant, keep the
  tests unchanged.

**Docs:** migrate-converter `rhai-api.md` and `native-code.md`.

**Done when:** `ReadThen` is used by the light converters; the executor implements only the core
set.

## 5. Coverage check

Every problem in [architecture.md 3.2](architecture.md#32-problems), and where it is handled:

| Problem | Step |
|---|---|
| 1 god object, zigbee2mqtt wording in the Zigbee layer | 3, 5 |
| 2 string identities, string settings | 2, 4.1 |
| 3 file format as the in-memory model, dirty on access, duplicate fields | 1, 2.2, 5.2 (D2: one typed record, serde does the format) |
| 4 hot path copies | 5.2 (record, settings, state, generated definitions), 6.2 (bus, WebSocket) |
| 5 settings snapshots, `LIVE_SETTINGS` | 4 |
| 6 unbounded events, silent bus drops, rebuilt snapshots, unsupervised tasks | 0, 6, 10.1 (requests bounded per device) |
| 7 errors as strings | 3 |
| 8 hand-built payloads | 8 |
| 9 `Action` growth, no awaited reads | 11 |
| 10 no per-device queues | 10 |
| 11 services split across layers | 7 |
| 12 public fields, global log state, schema path, secrets under the lock, one crate | 5.2, 9.0c, 4.5, 4.5, 9 |

Not part of the migration; they become features once it is done (architecture.md section 5):
`filtered_*` in the API publisher (`debounce` and `throttle` are done, in `App`: `crates/app/src/receive/`), `meta.overrideHaDiscoveryPayload`,
Green Power, a second API.
