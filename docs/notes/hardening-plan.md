# Hardening plan: stability, security and functional fixes

Status: **open**, written on 2026-12-31 from an audit of commit `a64646b78` against zigbee2mqtt 2.14.4
and zigbee-herdsman 11.3.0. Nothing here is fixed yet.

This file is a work list for whoever applies the fixes. It is not part of the published
documentation (`docs/notes/**` is excluded from the site). Differences from zigbee2mqtt that are
kept as they are live in [compatibility.md](../reference/compatibility.md) and
[api.md](../reference/api.md), not here.

Contents:

1. [How to work through this plan](#1-how-to-work-through-this-plan)
2. [Decisions the owner must make first](#2-decisions-the-owner-must-make-first)
3. [Order](#3-order)
4. [S: stops the bridge or loses data](#4-s-stops-the-bridge-or-loses-data)
5. [X: security](#5-x-security)
6. [F: functional bugs](#6-f-functional-bugs)

## 1. How to work through this plan

* Read [CLAUDE.md](../../CLAUDE.md) first. Its rules (layers, one implementation per concept,
  locks, the single-threaded runtime, tests on a paused clock) apply to every fix.
* One item is one commit, `fix(<scope>): ..` (CLAUDE.md section 10). Take an item that needs a
  decision from section 2 only after the decision is recorded there.
* Before changing anything, open the cited lines and confirm the finding still holds. The line
  numbers are those of `a64646b78` and will drift. Findings marked **(run)** were reproduced on a
  debug build; the others were found by reading both sides.
* The reference sources are compiled JavaScript, readable, at:
  * `Z` = `~/.cache/zigbee2mqtt-rs/z2m-2.14.4/package/dist` (zigbee2mqtt)
  * `H` = `~/.cache/zigbee2mqtt-rs/z2m-2.14.4/bridge-deps/node_modules/zigbee-herdsman/dist`
  * `HC` = `~/.cache/zigbee2mqtt-rs/z2m-2.14.4/bridge-deps/node_modules/zigbee-herdsman-converters/dist`

  The `bridge-snapshots` and `ha-discovery` skills create that cache when it is missing.
* Every fix gets a test that pins zigbee2mqtt's behaviour with values from its source (CLAUDE.md
  section 8). Timing is tested in-process on a paused clock. A fix in an adapter is tested on
  the simulated coordinator (`crates/sim`); when the simulator can't produce the fault, extend
  the simulator, don't weaken the test (CLAUDE.md section 7).
* When a fix removes a difference that [compatibility.md](../reference/compatibility.md) or
  [api.md](../reference/api.md) lists, remove it there in the same commit. Each item says which
  line, where one exists.
* Finish with the checks of CLAUDE.md section 9, then tick the item in this file (replace `[ ]`
  with `[x]` and add the commit's subject).

## 2. Decisions the owner must make first

| # | Question | Recommendation | Blocks |
|---|---|---|---|
| D1 | What should a panic do: abort the process (`panic = "abort"`), or stop cleanly and exit with an error? | Stop cleanly (S1): state and database are saved, and a converter panic is contained like a converter exception in zigbee2mqtt | S1 |
|  | **Decided 2026-12-31: stop cleanly.** |  |  |
| D2 | A section given as an object without `enabled` (`frontend: {port: 8080}`): keep "enabled" (zigbee2mqtt 1.x), or follow zigbee2mqtt 2.x (disabled)? | Follow 2.x. It is a breaking change (`fix!`), and `examples/configuration.yaml` relies on the old meaning | X7 |
|  | **Decided 2026-12-31: follow 2.x, with X8's migration for older files.** |  |  |
| D3 | A 1.x `configuration.yaml` (no `version`): port zigbee2mqtt's migration, or refuse to start with a message? | Port the migration. Refusing is the smaller first step and already closes the open join policy | X8 |
|  | **Decided 2026-12-31: port the migration; X7 then follows 2.x for every file.** |  |  |
| D4 | Schema ranges: validate with a JSON schema crate against `assets/`' schema at run time, or with attributes on the settings structs, checked against the schema in a test? | Attributes and a test, like `RequiresRestart` | X9 |
|  | **Decided 2026-12-31: derive attributes of the `validator` crate on the settings structs; `SettingsDoc` documents them, and a test checks them against zigbee2mqtt's schema.** |  |  |
| D5 | The incoming packet limit of MQTT 3.1.1 (10 MiB today, none in zigbee2mqtt) | Raise it to the protocol's maximum, keep the outgoing check | X11 |
| D6 | After an OTA update zigbee2mqtt interviews the device again; zigbee2mqtt-rs only configures it, on purpose (a sleeping device fails the interview). Keep? | Keep, it is documented as a difference. Listed here only because the comment in `crates/app/src/ota/session.rs:405` says zigbee2mqtt doesn't re-interview, which is wrong for 2.14.4: correct the comment (done) | none |

## 3. Order

1. **S1, S2**: a panic can no longer leave a half-dead process. Everything else is safer after it.
2. **S6** (with X6), **S9**: no data loss on power loss or a bad backup file.
3. **S3, S4, S5**: the EmberZNet link (the default adapter). S5 needs S3's fatal path.
4. **S7**: no lost MQTT messages.
5. **X1, X2, X3, X4, X5, X10**: small, independent security fixes.
6. **X9**, then **X7**, **X8**: settings validation and migration.
7. **F1 to F6**: bugs with wrong results for common devices.
8. The rest, in any order: **S8, S10, S11, S12, X11 to X13, F7 to F16**.

## 4. S: stops the bridge or loses data

### S1. A panic in a task leaves the process running

- [x] fix: a panic in a task stops the program cleanly, a converter's is contained

  Done without step 4: once any panic is fatal, the adapter's receiver is gone only when the
  program stops, and the clean stop after a panic in the event loop still disables joining and
  writes the coordinator backup through the adapter, which an adapter that stopped on the lost
  receiver would refuse. Configure is data (`Vec<Action>`), nothing to contain; the dynamic
  exposes are contained (a panicking one is left out and logged).

**Problem.** `Tasks::spawn` drops the `JoinHandle` ([tasks.rs](../../crates/model/src/tasks.rs)),
there is no panic hook and no `panic = "abort"`. All adapter events are consumed by one task
([incoming/mod.rs:44-52](../../crates/zigbee/src/incoming/mod.rs)), which runs the native
converters inline. When it panics, its receiver is dropped, the adapters ignore the send error
(`let _ = events.send(event).await;` in `ezsp/actor.rs`, `znp/mod.rs`, `deconz/mod.rs`),
`AdapterEvent::Disconnected` is lost too, `run()` keeps waiting, and the systemd watchdog is
still fed ([sd_notify.rs:83-88](../../src/sd_notify.rs)). `bridge/state` stays `online`. The only
trace is the default panic message on stderr. **(run)** with `frontend.base_url: nope`: the
frontend task panics inside axum, then `Zigbee2MQTT-rs started!` is logged.

**zigbee2mqtt.** An exception in a converter is caught per converter and logged
(`Z/extension/receive.js:203-217`). Any other uncaught exception ends the Node process.

**Fix.**
1. A panic hook installed in `main` before the runtime starts: log the message and location
   with `tracing::error!` (so it reaches the log file and `bridge/logging`) and keep the default
   stderr output.
2. Contain converter panics: `std::panic::catch_unwind` around each converter call in
   `Registry::run_converters` ([registry/mod.rs:324-351](../../crates/devices/src/registry/mod.rs))
   and around the toZigbee / configure / exposes calls, logged with zigbee2mqtt's
   `Exception while calling fromZigbee converter: ..` text. The other converters still run.
3. Make any other panic fatal: `Tasks::spawn` and `spawn_to_end` wrap the future
   (`futures::FutureExt::catch_unwind` with `AssertUnwindSafe`), and a caught panic cancels a
   process-wide "fatal" token that `Tasks` carries. `run()` ([runtime.rs:104](../../src/runtime.rs))
   selects on it and takes the path of `Stop::AdapterDisconnected`: `Running::stop`, then an
   error exit, so the supervisor restarts the program. A task that axum spawns (WebSocket
   session) is covered by `Tasks::track`: decide there whether one session's panic is fatal
   (recommended: no, log only).
4. The adapters stop when their event receiver is gone instead of ignoring the send error.

**Tests.** A test task that panics makes `run()` return an error (in-process, paused clock). A
converter that panics leaves the event loop alive and the next message is processed.

### S2. A thermostat report with a negative timestamp panics

- [x] fix(devices): a thermostat timestamp that is no time is left out instead of panicking

  zigbee2mqtt doesn't throw as written below: for an int48 out of range `toLocalISOString`
  publishes `NaN-NaN-NaNTNaN:NaN:NaN-NaN:NaN`, which the owner chose to leave out with a
  warning; an int64 is a BigInt, which `setSeconds` refuses for any value (TypeError), and
  zigbee2mqtt loses the converter's whole result. Both are listed in compatibility.md. The fix
  also adds the seconds to the wall clock, as `setSeconds` does (the port was an hour late in
  summer), and writes the year and offset as `toLocalISOString` does. The sweep's other cases
  (`health.interval`, `debounce` / `throttle`, `WATCHDOG_USEC`) go through
  `protocol::js::timer_delay`; the rest are bounded.

**Problem.** `local_iso` ([thermostat/mod.rs:113-120](../../crates/devices/src/converters/thermostat/mod.rs))
computes `start + chrono::Duration::seconds(seconds)` with `setpointChangeSourceTimeStamp`
(hvacThermostat attribute 0x0032) as reported. Values are decoded by the type on the wire
(`read_value`), the attribute has `max: 4294967294` but no minimum, and the non-value check only
knows 0xffffffff, so a negative 48- or 64-bit value arrives. `Duration::seconds` panics beyond
±i64::MAX/1000, the addition panics beyond chrono's date range. Frames, from a joined device
whose definition uses `fz.thermostat`:

* `18 01 0a 32 00 2f 00 00 00 00 00 00 00 80` (int64, `i64::MIN`): `TimeDelta::seconds out of bounds`
* `18 01 0a 32 00 2d 00 00 00 00 00 80` (int48, −2^47): `` `DateTime + TimeDelta` overflowed ``

With S1 unfixed this ends all Zigbee processing.

**zigbee2mqtt.** `HC/converters/fromZigbee.js:119-123` throws a `RangeError`, which
`receive.js` catches.

**Fix.** `TimeDelta::try_seconds` and `checked_add_signed`; out of range leaves the property
out. Then sweep for the same pattern on values from devices or settings:

```bash
rg -n "Duration::(seconds|milliseconds|minutes|hours|days|weeks)\(|from_secs_f64|from_secs_f32" crates src --glob '*.rs'
```

`Duration::from_secs_f64` panics on a negative, NaN or huge value: use `try_from_secs_f64`
(known case: `health.interval`, [health.rs:215](../../crates/api/src/health.rs)).

**Tests.** `fz.thermostat` with both frames: no panic, the other properties are published.

### S3. EmberZNet: a coordinator that resets, reports an error or hangs is never "disconnected"

- [x] fix(adapter): an EmberZNet coordinator that resets, reports an error or hangs disconnects the adapter

  The decision "the NCP needs a reset" is `EzspError::needs_reset`, kept by rsezsp as
  `Ncp::fault` (herdsman's `ezspErrorHandler` lives in its EZSP layer too); every command and poll
  returns it from then on, and the actor checks it after each request and poll. The command
  timeout is herdsman's `ash.responseTimeout`, 14.4 s. (S5 added the ACK timer, whose six
  timeouts end the link first when the NCP acknowledges nothing.) `EzspError::NotConnected` is deprecated instead of
  removed (rsezsp is published). The simulator's `NcpFault` (`Simulator::fail`) sends the RSTACK,
  the ERROR, or nothing.

**Problem.** Only `EzspError::Transport` leads to `AdapterEvent::Disconnected`
([actor.rs:155-164](../../crates/adapter/src/ezsp/actor.rs)). The other arm,
`EzspError::NotConnected`, is never constructed in `crates/ezsp` (it produces
`EzspError::Ash(AshError::NotConnected)`). Errors of commands inside `handle()` only go back to
the requester. `AdapterEvent::NetworkDown` is only logged
([incoming/mod.rs:102](../../crates/zigbee/src/incoming/mod.rs)). Four ways in:

* An unprompted RSTACK (the coordinator rebooted): accepted "from any state", counters zeroed
  ([state.rs:184-197](../../crates/ezsp/src/ash/state.rs)). The EZSP version is never
  negotiated again, no endpoints, no network.
* An ASH ERROR frame: sets `Failed`, raises nothing ([state.rs:198-204](../../crates/ezsp/src/ash/state.rs)).
* A coordinator that hangs with the port open (a network coordinator whose radio died): every
  command times out after 5 s, forever.
* Three NAKs for one frame: `Failed` ([state.rs:283](../../crates/ezsp/src/ash/state.rs)).

**zigbee-herdsman.** Unexpected RSTACK and ERROR disconnect (`H/adapter/ember/uart/ash.js:771-779`),
six acknowledgement timeouts too (`ash.js:426-436`, `uart/consts.js:29`). A failed or timed out
EZSP command goes through `ezspErrorHandler`, which emits `ncpNeedsResetAndInit` for all but
four statuses (`H/adapter/ember/ezsp/ezsp.js:251-277, 362`), and the adapter emits
`disconnected` (`H/adapter/ember/adapter/emberAdapter.js:972-974`). zigbee2mqtt then stops and
its supervisor restarts it.

**Fix.**
1. `crates/ezsp`: an RSTACK after the handshake and an ERROR frame are reported to the caller
   as a fatal error (a new `AshError` variant with the reset / error code), from `poll` and
   from a command in flight. While connecting, accept only ASH version 2 with reset code
   `RESET_SOFTWARE` (`ash.js:669-674`).
2. `crates/adapter/src/ezsp/actor.rs`: one function decides "fatal" for every error, also those
   of commands in `handle()`: the new ASH errors, `AshError::NotConnected`, a command timeout,
   and the statuses herdsman's `ezspErrorHandler` treats as fatal. Fatal sends
   `AdapterEvent::Disconnected` once and ends the actor. Remove the unused
   `EzspError::NotConnected` or construct it.
3. `tcp://` ports ([port.rs](../../crates/adapter/src/port.rs)): a connect timeout, and
   `TCP_USER_TIMEOUT` so that a dead peer with unacknowledged data is noticed within seconds
   instead of after the kernel's retransmission limit (about 15 minutes).

**Tests.** `crates/adapter/src/ezsp/sim_tests.rs`: the simulated coordinator sends RSTACK, sends
ERROR, and stops answering; each time the adapter emits `Disconnected`. Extend `crates/sim`
for these faults.

### S4. EmberZNet: one frame that can't be sent blocks every later command

- [x] fix(ezsp): a frame too long to send fails alone, and frames of up to 220 bytes are carried

  Done without step 4: once the frame is measured before it takes a sequence, the adapter's
  request gets the error (`FrameTooLong`, reported as herdsman's `Failed to send request with
  status=FAIL`), so there is nothing left for the send path to refuse. A failure of
  `send_data` or the port after the sequence is taken drops the pending command
  (`Correlator::abandon`); since S3 those failures also stop the adapter.

**Problem.** `Ncp::command` ([ncp.rs:288-323](../../crates/ezsp/src/ncp.rs)) calls
`correlator.begin()` and then returns early with `?` in five places (`write_header`,
`command.encode`, `FrameTooLong`, `ash.send_data`, `write_frame`) without clearing the pending
command. Every later `begin()` fails with `SequenceMismatch`
([correlation.rs:159-164](../../crates/ezsp/src/ezsp/correlation.rs)). The ASH data field is
capped at 128 bytes ([frame.rs:24](../../crates/ezsp/src/ash/frame.rs)), so an EZSP frame of
131 to 218 bytes passes the length check and fails in `ash::encode`: a unicast with an APS
payload of about 109 bytes or more does it (a long string write, an OTA block with
`ota.default_maximum_data_size` raised). In that case the frame also stays in `in_flight` with
`next_tx_frame` advanced. Incoming DATA frames above 128 bytes are rejected without ACK or NAK.

**zigbee-herdsman.** `ASH_MAX_DATA_FIELD_LEN = EZSP_MAX_FRAME_LENGTH = 220`
(`H/adapter/ember/uart/consts.js:67`, `H/adapter/ember/ezsp/consts.js:11`). A message that is
too long fails that one request (`ezsp.js:3831-3850`).

**Fix.**
1. Encode and check the frame before `correlator.begin()`; after it, an error from `send_data`
   or `write_frame` clears the pending command (a guard that clears on drop unless the command
   completed).
2. `AshConnection::send_data` changes no state (frame number, `in_flight`) when the frame can't
   be encoded.
3. `MAX_DATA_FIELD_LEN = 220`, as herdsman.
4. The adapter's send path refuses a payload that can't fit with a per-request error.

**Tests.** A command that fails to encode or send is followed by one that succeeds. A 200-byte
EZSP frame round-trips through the ASH codec.

### S5. ASH has no acknowledgement timer and resends only the oldest frame

- [x] fix(ezsp): a frame the coordinator doesn't acknowledge is resent, as zigbee-herdsman's ASH does

  The timer is checked on our own clock while `Ncp` waits, not only when traffic happens as in
  herdsman, so a frame lost while all is quiet is resent instead of costing a restart (noted in
  `compatibility.md`). Six expiries end the link before the response timeout: about 10 to 12 s,
  depending on the period the link adapted to. The per-frame resend limit is gone, as in
  herdsman; `RetransmitsExhausted` (from S3, unreleased) became `AckTimeouts`. Not ported: the
  CANCEL byte before a resend and the not-ready flow control. Since S3 the "one command late"
  loop of the problem couldn't happen anymore (the first timeout disconnects).

**Problem.** There is no T_RX_ACK timer. A NAK resends only the oldest unacknowledged frame
([state.rs:209-212, 278-294](../../crates/ezsp/src/ash/state.rs)), and a command that timed out
leaves its DATA frame in `in_flight`. After one lost host frame in a quiet moment, each new
command provokes a NAK, the host resends the previous frame, the coordinator executes it one
command late, and the new command times out. This repeats forever without reaching `Failed`.
(The coordinator's side of the sequence is from the ASH specification, not run.)

**zigbee-herdsman.** An acknowledgement timer of 400 to 2400 ms, starting at 800, adapted to the
measured time (`ash.js:17-21, 1230-1255`). On expiry or NAK every unacknowledged frame from
`ackRx` to `frmTx` is resent (`ash.js:426-441, 466-480, 885-891`). Six timeouts in a row are
fatal. Out-of-sequence DATA is answered with one NAK and the reject condition
(`ash.js:750-761, 793-796`).

**Fix.** Port herdsman's timer and retransmission to `crates/ezsp/src/ash/state.rs`, driven by
`tokio::time` in `Ncp`'s pump. Six timeouts go to S3's fatal path. Port the reject condition
and the single NAK for out-of-sequence DATA.

**Tests.** State machine tests on a paused clock: a lost frame is resent after the timer; two
unacknowledged frames are both resent on a NAK; six timeouts are fatal.

### S6. Files are replaced without fsync, lose their mode and replace a symlink

- [x] fix(model): files are synced to disk, and keep their mode and symlink when replaced

  A new file has the default mode, as zigbee2mqtt's (the owner's choice), not 0600. A leftover
  `database.db.tmp` is overwritten, not moved aside as herdsman does.

**Problem.** `FileWrite::write` ([util.rs:30-35](../../crates/model/src/util.rs)) is
`std::fs::write(<path>.tmp)` then `rename`. It serves `database.db`, `configuration.yaml`, the
state file, `coordinator_backup.json` and secret files.

* No `sync_all` before the rename: after a power loss the rename can be on disk without the
  data (XFS, F2FS, UBIFS, ext4 with `noauto_da_alloc`). `Database::load`
  ([store.rs:48-96](../../crates/model/src/database/store.rs)) takes an empty file as an empty
  network without a warning, and the next save makes that permanent.
* The new file has the default mode: a `configuration.yaml` of mode 0600 (network key, MQTT
  password, frontend token) becomes 0644 on the first write. **(run)**
* A `configuration.yaml` that is a symlink is replaced by a regular file. **(run)**
* Plausible, not run: a single-file Docker bind mount makes the rename fail with `EBUSY`, so no
  settings change can be saved.

**zigbee2mqtt.** `H/controller/database.js:88-104` writes the temporary file, `fsyncSync`s it
(zigbee2mqtt issue 11759) and renames; an existing `.tmp` is moved aside with a warning.
`configuration.yaml` is written in place (`Z/util/yaml.js:42`), so its mode, owner and symlink
are kept.

**Fix.** In `FileWrite::write`: resolve a symlink to its target; create the temporary file with
the mode of the file it replaces (0600 for a new file in the data directory); write,
`sync_all`, rename, then `sync_all` the directory. When the rename fails with `EBUSY` or
`EXDEV`, write in place and sync. At start, an empty `database.db` next to devices in
`configuration.yaml` is logged as an error.

**Tests.** Mode and symlink survive a write (unit test in `crates/model`). The fsync itself
can't be tested; assert the call order with a small trait or leave a comment naming the issue.

### S7. More than 1024 messages published in one pass are dropped for MQTT

- [x] fix(mqtt): messages published faster than MQTT takes them are no longer dropped

  Back-pressure instead of yields: the MQTT publisher subscribes through `Bus::subscribe_mqtt`
  (an `MqttFeed` that counts what it took), and `Bus::room().await` waits while it is more than
  half the bus behind (without MQTT it never waits). The bridge's event publisher waits before
  each event, the cached states (now a task of the bridge) and Home Assistant's discovery and
  `online` republish before each entity. Nothing waits in the MQTT transport, so no wait can
  come back to itself. A publisher that lags anyway publishes the retained messages again. The
  event loop yields after each external message, for the read-back.

**Problem.** `Bus::publish_with` never waits; the bus is a `broadcast::channel(1024)`
([bus.rs:235, 299](../../crates/api/src/bus.rs)). The MQTT publisher is another task on the same
thread, so a producer that publishes more than 1024 messages without an `.await` overwrites the
oldest; the publisher only logs `MQTT publisher lagged, N messages dropped`
([publisher.rs:58, 66, 169](../../crates/transport/src/mqtt/publisher.rs)). Producers: Home
Assistant's `Later::DiscoverAll` ([homeassistant/mod.rs:265-275](../../crates/api/src/homeassistant/mod.rs)),
`publish_cached_states` with attribute output ([bridge/state.rs:227-256](../../crates/api/src/bridge/state.rs)),
the republish after Home Assistant's `online`. **(run)** 300 plugs with Home Assistant: 1684
dropped; 120 plugs: 64 dropped. The extension has already recorded the configs as published
([publish.rs:271](../../crates/api/src/homeassistant/publish.rs)), so they are not retried.
Retained messages come back at the next reconnect; others are lost.
`src/print_discovery.rs:40` raises the capacity for the same reason.

The retained read-back of Home Assistant configs has the same weakness the other way: a
256-slot channel ([bus.rs:242](../../crates/api/src/bus.rs)), lag only logged
([homeassistant/mod.rs:245-249](../../crates/api/src/homeassistant/mod.rs)).

**zigbee2mqtt.** Every publish is awaited (`Z/mqtt.js:244`); nothing is dropped.

**Fix.**
1. Recovery: when the MQTT publisher lags, it publishes the bus's retained messages again (the
   code of `on_connected`), as the WebSocket session already does.
2. Prevention: the bulk producers publish in batches and yield (`tokio::task::yield_now`) in
   between, so the publisher drains. No unbounded channel (CLAUDE.md section 4).
3. The same for the external read-back: the MQTT task yields between forwarded messages, or the
   extension resubscribes after a lag.

**Tests.** `crates/transport/src/mqtt/tests.rs`: 3000 messages published in one pass all reach
the test broker. A Home Assistant test with 300 devices publishes every config.

### S8. Z-Stack: the backup drops link keys, and a restore doesn't restore the tables

- [x] fix(adapter): a Z-Stack backup keeps the devices' link keys, and a restore writes them back

  `znp/nv/tables.rs` holds herdsman's layouts of the address manager, security manager, APS
  link key data and TCLK entries (unaligned and aligned); `znp/startup/tables.rs` reads and
  writes the tables (extended tables on 3.x.0, items on 3.0.x) and ports `createBackup`'s
  devices (the key of the security manager entry, or derived from the TCLK seed) and
  `restoreBackup` (tables as large as the new adapter's, a key the seed derives as its shift,
  any other in the APS key data table, tx counters + 2500, herdsman's "table size
  insufficient" errors). `BackupDevice.link_key` is read and written as `utils/backup.js`
  does. `Adapter::backup` takes the database's IEEE addresses (herdsman
  `getDeviceIeeeAddresses`): a device with a link key that the old backup has and the adapter
  lost is kept. The simulator has empty device tables on a new stick and after a state reset
  (`crates/sim/docs/mt.md`). Left as before: items over 492 bytes on 3.0.x (`SYS_OSAL_NV_READ`
  takes a one-byte offset; herdsman uses the `_EXT` commands).

**Problem.** `BackupDevice` has `ieee`, `nwk`, `is_child` only
([backup.rs:57-94](../../crates/adapter/src/backup.rs)); `create_backup`
([restore.rs:191-235](../../crates/adapter/src/znp/startup/restore.rs)) lists devices without
keys, and `restore_nv` ([restore.rs:48-92](../../crates/adapter/src/znp/startup/restore.rs))
writes the NIB, key info, TCLK seed, security material and extended address only. The first
backup zigbee2mqtt-rs writes over a `coordinator_backup.json` of zigbee2mqtt removes every
`link_key`. After a restore onto another stick the coordinator's children are not in its
association table and the routers' trust center link keys are missing.

**zigbee-herdsman.** `H/adapter/z-stack/adapter/adapter-backup.js:169-239` writes each device's
link key (APS key data table, or derived from the TCLK seed) and carries devices with a key
over from the old backup; `:294-365, 385-407` restore the address manager, TCLK table, APS link
key and security manager tables. `H/utils/backup.js:82-83, 117-118` read and write `link_key`.

**Fix.**
1. First, and small: `BackupDevice` keeps `link_key` (key, rx and tx counter) from the file it
   was read from and writes it back, so nothing is lost by a backup. Devices with a key that
   are missing from the adapter's table are carried over, as herdsman does.
2. Then: read the tables in `create_backup` and write them in `restore_nv`, for Z-Stack 3.0.x
   and 3.x.0 (different NV layouts), following `adapter-backup.js`.

**Docs.** [compatibility.md](../reference/compatibility.md), "Known differences per adapter",
the **All** bullet about link keys.

**Tests.** A herdsman-written backup with `link_key`s survives load and save unchanged
(`backup.rs`). `crates/adapter/src/znp/sim_tests.rs`: backup, restore on a fresh simulated
stick, the tables match.

### S9. A backup that can't be read counts as "no backup"

- [x] fix(adapter): a coordinator backup that can't be used stops the start, as in zigbee-herdsman

  EmberZNet reads the backup where herdsman does: after leaving a network that doesn't match,
  so such a network is left before a bad backup stops the start, as with herdsman.

**Problem.** Any read error returns `Ok(None)` ([backup.rs:146-149](../../crates/adapter/src/backup.rs)).
With a coordinator whose network doesn't match the configuration, a new network is formed and
`database.db` is cleared (saved as `database.db.backup`), although a backup exists (wrong owner
after a container or user change). On EmberZNet a backup of another stack is only warned about
and ignored ([backup.rs:210-233](../../crates/adapter/src/backup.rs)), and the backup is loaded
only when the network doesn't match ([startup.rs:285-333](../../crates/adapter/src/ezsp/startup.rs)).

**zigbee-herdsman.** `readBackup` returns nothing only when the file doesn't exist and throws
otherwise (`H/adapter/utils.js:31-41`). EmberZNet throws `[BACKUP] Current backup file is not
for EmberZNet stack.` at every start (`emberAdapter.js:856-875`, called from `:691`). A legacy
Z-Stack backup is converted (`adapter-backup.js:72-74`).

**Fix.** Only `NotFound` means "no backup"; every other error stops the start with herdsman's
text (through `AdapterError`, worded in [failure.rs](../../src/failure.rs)). EmberZNet checks
the backup at every start and refuses a foreign one. Convert the legacy Z-Stack format.

**Tests.** The `sim_tests.rs` of each family: an unreadable backup refuses to start and the
network on the simulated stick is untouched.

### S10. A script can abort or freeze the process

- [x] fix(devices): a script can no longer abort or block the program

  `script/limits.rs`: strings 1 MiB, arrays and maps 0x10000 entries (nested ones counted),
  64 call levels, 1,000,000 operations and 1 s per call (`on_progress`), `sleep` an error,
  `print` / `debug` to the log. `buffer::alloc`, `pad_start` (a negative width stays 0, as in
  Node) and `crypto::random_bytes` check the size before allocating. `converter/save` refuses a
  script that defines no device, except a vendor's base module (`<vendor>/base/*.rhai`).

**Problem.** The Rhai engine ([script/mod.rs:149-153](../../crates/devices/src/script/mod.rs))
limits operations (1,000,000) and expression depth, nothing else: no `set_max_string_size`,
`set_max_array_size`, `set_max_map_size`, no `on_progress`, and `Engine::new()` registers
`sleep`. Scripts are saved through `bridge/request/converter/save` by anyone with MQTT or
frontend access. **(run)** on the debug build:

* `let s = "0123456789abcdef"; for i in 0..40 { s += s; }`: allocation failure, abort.
* `buffer::alloc(100000000000)`, `"abc".pad_start(9000000000000, "xy")`: abort.
  `buffer::alloc(9000000000000000000)`: panic `capacity overflow`.
* `let a = []; for i in 0..100000 { a = [take(a)]; } a = ();`: stack overflow in the drop, abort.
* `sleep(3)` blocks the thread for 3 s; in a converter that is the runtime thread.

At top level the abort happens during validation. Inside a `convert` or `exposes` closure the
script passes validation, is saved, and aborts on the first message or whenever `bridge/devices`
is rendered ([snapshots.rs:239](../../crates/api/src/bridge/snapshots.rs)): at every start.

**zigbee2mqtt.** `converter/save` runs arbitrary JavaScript by design, so this is not a
regression; scripts here have no file, network or process access.

**Fix.**
1. Size limits on the engine, chosen above the largest legitimate value (the Zosung IR code
   buffers are capped at 0x10000): for example strings 1 MiB, arrays and maps 65,536 entries.
   Rhai counts nested entries, which also bounds the nesting depth. Set `set_max_call_levels`
   explicitly.
2. The native functions that take a size check it against the same limit and return a script
   error: `buffer::alloc` ([buffer.rs:149](../../crates/devices/src/script/modules/buffer.rs)),
   `pad_start` ([js_values.rs:105](../../crates/devices/src/script/modules/utils/js_values.rs)),
   `crypto::random_bytes` ([crypto.rs:60](../../crates/devices/src/script/modules/crypto.rs)).
3. No `sleep`: register an override that returns an error, or build the engine from the
   packages it needs.
4. `on_progress` with a wall-clock deadline per call, so that slow native calls inside the
   operation budget can't hold the runtime thread.
5. `print` / `debug` go to `tracing` (`on_print`, `on_debug`).
6. A script without a `device(..)` call is refused by `converter/save`, as `validate` does
   ([validate.rs:71-75](../../crates/devices/src/validate.rs)).

**Tests.** Each script above gives a script error, in a test that would otherwise abort.

### S11. A 6-byte attribute record decodes to 65,534 values

- [x] fix(protocol): an array or structure holds no more elements than its frame has bytes

  `read_value` gives each value a budget of the bytes left in the frame and a nesting depth of
  16; no capacity is taken from a count on the wire.

**Problem.** `read_value` for array, set, bag and struct
([types/mod.rs:128-150](../../crates/protocol/src/zcl/types/mod.rs)) takes the count from the
wire (`Vec::with_capacity(count.into())`). Elements of type NO_DATA consume no bytes, so
`[attr lo][attr hi] 48 00 fe ff` gives 65,534 `Json::Null`, and nesting multiplies it (about
1.4 million values from a 70-byte frame). `cache_attributes`
([database/mod.rs:184-194](../../crates/model/src/database/mod.rs)) stores the value under the
endpoint, cluster and attribute the device chose, and it is written to `database.db`. Green
Power attribute reports are parsed before the device lookup
([green_power/mod.rs:42-45](../../crates/zigbee/src/green_power/mod.rs)), so on EmberZNet a
radio that never joined can cause the transient allocation. Deep nesting (a struct of about 61
levels) writes JSON that `Database::load` can't read back (serde_json's depth limit).

**zigbee-herdsman.** Decodes the same array (`H/zspec/zcl/buffaloZcl.js:142`); it has the same
weakness at a lower memory cost.

**Fix.** One element budget per frame in `read_value`: the number of decoded elements can't
exceed the bytes of the payload, and a nesting depth limit (16). A value over the budget ends
the frame like any other malformed value. No `with_capacity` from a wire count.

**Tests.** The frame above yields no value and no large allocation; a normal array still decodes.

### S12. Serial writes block the runtime thread

- [x] fix(adapter): a serial write no longer waits for the bytes to leave the port

  `Port::poll_flush` of a serial port does nothing (tokio-serial's flush is `tcdrain`), and
  rsezsp's `SerialTransport` no longer flushes. **Not yet tried on hardware** (ASH reset timing).

**Problem.** After every frame and every ACK the serial stream is flushed
([ezsp/serial.rs:46-47](../../crates/adapter/src/ezsp/serial.rs),
[znp/client.rs:427](../../crates/znp/src/client.rs),
[ezsp/transport/serial.rs:87](../../crates/ezsp/src/transport/serial.rs)). For tokio-serial
that is `tcdrain`, a blocking system call: 12 to 22 ms per frame at 115200 baud, on the only
runtime thread. With output stopped by flow control and a coordinator that hangs, the process
freezes inside the call and even SIGTERM is retried away (plausible, driver dependent).

**Fix.** Don't flush a serial port: `write_all` already hands the bytes to the kernel. Keep
the flush for transports that buffer in user space, if any. Check on hardware that nothing
relied on the drain (ASH reset timing).

**Tests.** None in the simulator (TCP). A note in the commit on the hardware it was tried with.

## 5. X: security

### X1. `frontend.package_dir` can be set through the API

- [x] fix(config): `frontend.package_dir` can only be set in `configuration.yaml`

  A setting is marked with `#[file_only]` (`#[derive(FileOnly)]`, sharing the expansion of
  `#[restart]`); `apply_options` refuses a request that sets or changes one ("Setting '..' can
  only be set in configuration.yaml"), removing one is allowed. Only `frontend.package_dir` is
  marked: it is the only setting of ours naming a path, and zigbee2mqtt's own path settings stay
  changeable, as there.

**Problem.** `apply_options` merges any key ([config/mod.rs:477](../../crates/app/src/config/mod.rs)).
`bridge/request/options` with `{"options":{"frontend":{"package_dir":"/"}}}` and a
`bridge/request/restart` make the frontend serve any file the process can read
([websocket.rs:59-64](../../crates/transport/src/websocket.rs)), without the auth token (static
files are never behind it), for example `/proc/self/environ` with the `ZIGBEE2MQTT_CONFIG_*`
secrets. `info_json` leaves `package_dir` out of `bridge/info`, so the web UI doesn't show it.

**Fix.** `apply_options` refuses settings that only the file may set, with an error like the
one for a setting that an environment variable sets. Start the list with
`frontend.package_dir`; consider every setting of zigbee2mqtt-rs only that names a path.

**Tests.** `tests/websocket_api.rs`: the request is refused and nothing is written.

### X2. Permit join through the coordinator opens the whole network

- [x] fix(zigbee): permit join through the coordinator opens only the coordinator, as in zigbee-herdsman

  `JoinScope::Coordinator`: EmberZNet calls `permitJoining` without the broadcast, Z-Stack sends
  the Mgmt_Permit_Joining_req as a unicast to 0x0000, deCONZ sets only its own permit join.
  Closing (`0`, and the expiry of the timer) still closes the whole network, as herdsman's
  `permitJoin(0)` does. Tested on the three simulated coordinators
  (`test_support::permit_join_scopes`) and through the application (`sim_tests::join`).

**Problem.** `permit_join` filters a coordinator `via` out and uses `JoinScope::Network`
([management.rs:43-45, 63-74](../../crates/zigbee/src/management.rs)); `JoinScope` has no
coordinator-only variant ([adapter/src/lib.rs:190-199](../../crates/adapter/src/lib.rs)). The
comment says this is herdsman's EmberZNet behaviour. It isn't.

**zigbee-herdsman.** `H/controller/controller.js:282` passes network address 0. EmberZNet calls
`ezspPermitJoining` on the coordinator and broadcasts only without an address
(`emberAdapter.js:1424-1441`); Z-Stack sends a unicast to 0x0000 (`zStackAdapter.js:160-171,
291-299`); deCONZ only sets its own permit join (`deconzAdapter.js:150-158`).

**Fix.** `JoinScope::Coordinator`, implemented by the three adapters as above; `permit_join`
uses it for the coordinator. Correct the comment.

**Tests.** On each simulated coordinator: a device can join through the coordinator and no
`Mgmt_Permit_Joining_req` broadcast is sent.

### X3. A device announce from an unknown address creates a device

- [x] fix(zigbee): a device announce no longer creates or interviews a device, and every join is filtered

  `incoming/join.rs` mirrors herdsman's `onDeviceJoined` / `onDeviceAnnounce`: an announce of
  an unknown address is logged at debug level and ignored, and one of a known device starts no
  interview; the join filter is asked on every join, and a known device it rejects is asked to
  leave and kept as it is. `CoreEvent::DeviceAnnounced` lost its `joined`: a deCONZ join now
  publishes both `device_joined` and `device_announce`, as zigbee2mqtt does. The deCONZ adapter
  already reported an announce while joining is open as a join.

**Problem.** `handle_zdo` passes every device announce to `on_device_joined`
([incoming/mod.rs:112-121, 401-420](../../crates/zigbee/src/incoming/mod.rs)): an unknown IEEE
address gets a database record and an interview. Only `passlist` / `blocklist` are asked, not
whether joining is open, and they are asked only for unknown devices. A member of the network
can fill the database, `bridge/devices` and Home Assistant with made-up devices, and a removed
device that never left comes back on its next announce.

**zigbee-herdsman.** An announce from an unknown device is logged and ignored
(`H/controller/controller.js:532-538`). Devices are created on the adapter's join indication
only (`emberAdapter.js:466-481`, `zStackAdapter.js:568-573`; deCONZ on an announce while joining
is permitted, `deconzAdapter.js:626-631`). The join filter runs on every join, so a known
device that is now blocked is told to leave (`controller.js:611-628`); the interview starts in
`onDeviceJoined` only (`controller.js:652`).

**Fix.** An announce of an unknown IEEE address is logged (`Device announce is from unknown
device`) and ignored; the adapters' `DeviceJoined` stays the only way in (check that the deCONZ
adapter emits it as herdsman does). The join filter is asked on every join of a known device.

**Tests.** `crates/zigbee`: an announce from an unknown address changes nothing. A blocked
known device that rejoins is asked to leave.

### X4. EmberZNet: a join the trust center denied is reported as a join

- [x] fix(ezsp): a join the trust center denied is no longer reported as a join

  `TrustCenterJoin::decision` is a typed `JoinDecision`; the actor logs herdsman's warning for
  `DENY_JOIN` instead of a `DeviceJoined`. The simulated NCP reports a denied join for a device
  that comes in through a router still open while the policy allows rejoins only (as after
  joining closed on the coordinator), and keeps it out. herdsman's manufacturer code workaround
  for some joining devices (`WORKAROUND_JOIN_MANUF_IEEE_PREFIX_TO_CODE`) is still missing; it
  isn't part of this item.

**Problem.** The `TrustCenterJoin` handler ignores the policy decision
([actor.rs:420-435](../../crates/adapter/src/ezsp/actor.rs)); the callback carries it
([callback/mod.rs:49-60](../../crates/ezsp/src/ezsp/callback/mod.rs)). A denied device (wrong
install code, rejoin-only policy) gets a database record and a failing interview.

**zigbee-herdsman.** `emberAdapter.js:464-486`: `deviceJoined` only when the decision isn't
`DENY_JOIN`, else a warning `[TRUST CENTER] Device .. was denied joining via ..`.

**Fix.** Match the decision; warn with herdsman's text.

**Tests.** The simulated coordinator reports a denied join: no `DeviceJoined`.

### X5. A changed setting replaces its `!secret` reference with the plain value

- [x] fix(config): a changed setting given as a `!secret` reference is saved in the referenced file

  The references moved to `config/refs.rs`. `Config::set_referenced` takes a plain value of a
  referenced setting out of the options and sets it in the in-memory copy of the referenced file
  (unchanged: nothing happens); `take_dirty` writes the changed files after the lock, and a
  refused request restores them. A new reference replaces the old one, as in zigbee2mqtt.
  `bridge/info` shows the resolved values. One difference: `null` for a referenced setting
  removes the reference and leaves the referenced file alone (zigbee2mqtt keeps the reference
  and drops the key from the file, which we would refuse to load).

**Problem.** `merge_yaml` replaces the raw value ([config/mod.rs:552-588](../../crates/app/src/config/mod.rs)).
With `mqtt.password: '!secret password'`, a `bridge/request/options` that contains
`mqtt.password` writes the plain password into `configuration.yaml`, also when the value is
the one the reference resolves to; the web UI sends the whole form on every save.
`secret.yaml` is left as it was. **(run)** `bridge/info` shows the unresolved text
(`"server":"!secret server"`, [info.rs](../../crates/app/src/config/info.rs)).

**zigbee2mqtt.** `Z/util/settings.js:242-259`: a changed value of a referenced key is written
to the referenced file and the reference stays. `bridge/info` has the resolved values
(`settings.js:318-341`).

**Fix.** In the merge, a value under a reference: unchanged against the resolved value leaves
the document alone; changed goes to the referenced file (the existing `write_ref` of
[network.rs](../../crates/app/src/config/network.rs)). `info_json` uses resolved values (the
secrets it removes stay removed).

**Tests.** A unit test in `crates/app/src/config`: the reference survives both cases, and the
secret file gets the new value.

### X6. Written files lose their mode

- [x] Fixed with S6.

### X7. A section without `enabled` is enabled

- [x] fix(config): frontend, homeassistant and availability are off unless enabled, as in zigbee2mqtt 2.x

  D2: 2.x, for every file, since X8 migrates the older ones (their `true` / `false` and
  `enabled`-less objects become `{enabled: ..}`). `bool_or_object` and `Toggle` are gone: the
  three sections are objects; anything else is refused by the schema check (`<section> must be
  object`, at start and in `bridge/request/options`). `examples/configuration.yaml` has
  `version: 5` and `frontend.enabled: true`. Not a `fix!`: only a file that already says
  `version: 5` and relied on the 1.x meaning changes (noted in the commit body).

**Problem.** `bool_or_object` reads a missing `enabled` as `true`
([settings.rs:445-448](../../crates/app/src/config/settings.rs), also `:397`):
`frontend: {port: 8080}` starts a frontend on `0.0.0.0` without a token, `homeassistant:
{discovery_topic: ha}` enables discovery, `availability: {active: {timeout: 10}}` enables
availability. **(run)**

**zigbee2mqtt.** 2.x defaults `frontend.enabled`, `homeassistant.enabled` and
`availability.enabled` to `false` and merges the user's object over them
(`Z/util/settings.js:50-68`). The 1.x meaning is turned into an explicit `enabled: true` by its
migration (see X8).

**Fix (if D2 says 2.x).** Default `false`; `examples/configuration.yaml` gets `enabled: true`;
with X8's migration a 1.x file keeps working. A `fix!` commit with a `BREAKING CHANGE:` note.

**Tests.** `crates/app/src/config`: the three sections above are disabled; `true` and
`{enabled: true}` enable.

### X8. A 1.x `configuration.yaml` is read without migration

- [x] fix(config): an older configuration.yaml is migrated at start as zigbee2mqtt does

  D3 decided by the user: port the migration. `config/migration/` runs zigbee2mqtt's four steps
  (rules as data, its notes word for word) on the document before the settings are read, from
  `runtime.rs` like zigbee2mqtt's onboarding: a backup per step, the notes files, `version: 5`
  written; another version is refused with zigbee2mqtt's text. The icon step shares
  `device_icon.rs` with `device/options`; the OTA step also clears `update` in `state-v2.json`.
  Tests: the cases of zigbee2mqtt's `settingsMigration.test.ts`. The notes and a failed state
  file are logged once logging runs (zigbee2mqtt writes them to the console).

**Problem.** There is no `version` handling. A file without `version` starts with its 1.x keys
ignored and no warning: `whitelist` and `ban` (so the join policy is open), `advanced.baudrate`
and `advanced.rtscts`, `experimental.*`, `advanced.homeassistant_*`. **(run)**

**zigbee2mqtt.** `Z/util/settingsMigration.js`: `migrateToTwo` (`:178-334`), `migrateToThree`,
`migrateToFour`, `migrateToFive`, run by `migrateIfNecessary` (`:445-525`), which copies the
file to `configuration_backup_v<n>.yaml`, writes a notes file and sets `version: 5`. A version
it doesn't know is an error.

**Fix.** Port the four migrations to `crates/app/src/config/migration.rs`, run at load, before
the typed settings are read, with the backup and the notes file. As a first step (or the whole
fix, per D3): refuse to start when `version` is missing or lower than 5 and the file holds a
key a migration would move, naming the key.

**Tests.** zigbee2mqtt's `test/settingsMigration.test.ts` cases, with its files as fixtures.

### X9. Settings aren't checked against the schema

- [x] fix(config): settings are checked against zigbee2mqtt's schema at start and in bridge/request/options

  Ranges and patterns are `validator` attributes on the settings structs (`config/schema.rs`
  holds the custom checks: `pan_id`'s `oneOf`, `base_url`, `adapter`, the `devices` / `groups`
  keys), worded as ajv words them. `SettingsDoc` reads the ranges into the settings reference,
  and `reference/tests.rs` compares them with the schema's. At start `Config::validate` reports
  every schema error and the required keys, then (as zigbee2mqtt, only when the schema holds)
  duplicate names, `validateFriendlyName`, icons and MQTT retention; `apply_options` answers the
  first error, required keys left out, and writes nothing. The websocket server always nests
  under a path starting with `/`. Point 2's keepalive was already mapped (`v5_keep_alive`).
  Left as differences (compatibility.md): `mqtt.server` isn't required with `mqtt.enabled:
  false`, `log_namespaced_levels` keys aren't checked, booleans for `availability` / `frontend`
  stay accepted (X7), and the errors within a section follow the settings reference's order.

**Problem.** Settings are typed structs without ranges, required keys or patterns, at start and
in `bridge/request/options` ([config/mod.rs:477-588](../../crates/app/src/config/mod.rs)).
**(run)**: the program starts with `advanced.channel: 27`, `advanced.log_directories_to_keep: 0`
(every old log directory is deleted), `ota.default_maximum_data_size: 200`,
`availability.active.timeout: 0`, or no `mqtt` section. Through the API,
`{"advanced":{"channel":99,"pan_id":70000},"mqtt":{"keepalive":2,"version":5},"frontend":{"base_url":"x"}}`
is answered `ok` and written; the next start panics:

* `mqtt.version: 5` with `keepalive` below 5: rumqttc asserts
  ([options.rs:92](../../crates/transport/src/mqtt/options.rs)).
* `frontend.base_url` without a leading `/`: axum's `Router::nest` asserts
  ([websocket.rs:53, 68](../../crates/transport/src/websocket.rs)).

**zigbee2mqtt.** ajv against `settings.schema.json` at start (`Z/util/settings.js:264-306`,
refuses to start) and in `apply` (`:448-464`, error response such as
`advanced/channel must be <= 26`, nothing written).

**Fix.**
1. Ranges, patterns and required keys on the settings (per D4), checked against zigbee2mqtt's
   schema by a test next to `restart.rs` / `reference.rs`; errors with ajv's texts, all of
   them, not only the first. Validation at start goes through `ConfigError::Invalid` and
   [failure.rs](../../src/failure.rs); in `apply_options` it runs before anything is written.
2. Independently of the schema, no setting may panic: `keepalive` (zigbee2mqtt treats 0 as
   unset, so mqtt.js uses 60 s, `Z/mqtt.js:99-103`; map 1 to 4 on MQTT 5 to 5 with a warning),
   and `base_url`.
3. zigbee2mqtt's other start checks (`settings.js:281-297`): duplicate friendly names,
   `validateFriendlyName` for every device and group, a device icon outside `device_icons/`.
   These are listed in [compatibility.md](../reference/compatibility.md) (Configuration) as a
   difference today.

**Tests.** The values above are refused at start and by the request; `tests/websocket_api.rs`
already has a case for invalid settings to extend.

### X10. The backup follows symbolic links

- [x] fix(backup): symbolic links are no longer followed into the backup

  The backup walks with `DirEntry::file_type()`: links are skipped as in zigbee2mqtt, and so are
  FIFOs, sockets and devices (zigbee2mqtt fails the backup on them). The scripts loader skips
  links to directories (no loop) but keeps links to scripts, so linked definitions still load.

**Problem.** `files` uses `path.is_dir()` and `std::fs::read`
([backup.rs:11-31](../../crates/api/src/backup.rs)); both follow links. A link in the data
directory puts files from outside it into the zip any MQTT or WebSocket client can ask for; a
link loop or a FIFO makes the request fail or hang.

**zigbee2mqtt.** `getAllFiles` skips symbolic links (`Z/util/utils.js:180-195`).

**Fix.** `DirEntry::file_type()`: directories are descended into, regular files are added,
everything else is skipped. The same in the scripts loader
([loader.rs:34](../../crates/devices/src/registry/loader.rs)), where a link loop repeats every
script.

**Tests.** A data directory with a link to a file and to a directory: neither is in the zip.

### X11. One oversized retained message keeps MQTT reconnecting

- [x] fix(mqtt): MQTT 3.1.1 takes messages up to the protocol's maximum, MQTT 5 up to `maximum_packet_size` (256 MiB by default)

  D5 decided: MQTT 3.1.1 has no setting; its incoming and outgoing limit is the protocol's
  maximum (268435455 bytes; rumqttc reserves the memory only when such a packet arrives), so
  a 10 MiB retained message no longer loops. MQTT 5's `mqtt.maximum_packet_size` defaults to
  MQTT's maximum, 268435456 (zigbee2mqtt: 1 MiB, a known difference in `bridge/info`); the
  broker leaves larger messages out. A size error rumqttc still reports (`client::TooLarge`)
  is logged with what happened and, on MQTT 3.1.1, the advice to use MQTT 5 with a lower
  `maximum_packet_size` (OpenWrt, see the getting started guide). Skipping an oversized packet
  without closing the connection would need a patched rumqttc (its socket and codec can't be
  wrapped from outside); not done.

**Problem.** MQTT 3.1.1 options set 10 MiB for incoming and outgoing packets
([options.rs:80](../../crates/transport/src/mqtt/options.rs)). rumqttc drops the connection on
a larger incoming packet; after the reconnect the broker delivers the retained message again.
Anyone who may publish under `base_topic` can do it:
`mosquitto_pub -r -t zigbee2mqtt/x -f 11MB.bin`. An outgoing message over the limit (a large
`bridge/response/backup`) resets the connection once.

**zigbee2mqtt.** No limit on MQTT 3.1.1 (`Z/mqtt.js:91` sets the MQTT 5 property only).

**Fix.** Per D5. For outgoing messages: check the size before handing the message to the
client and log an error instead of losing the connection. The same check protects against a
broker limit below the size of `bridge/devices`, where republishing after each reconnect would
loop.

**Tests.** `crates/transport/src/mqtt/tests.rs`: an oversized retained message doesn't end the
connection (or ends it once, per D5); an oversized outgoing message is logged and skipped.

### X12. Idle HTTP connections are never closed

- [x] fix(frontend): idle HTTP connections are closed after 60 s, and at most 256 are open

  `transport/src/websocket/http.rs`: hyper's HTTP/1 connection with a timer and a 60 s header
  read timeout (Node's `headersTimeout`; idle keep-alive time counts), 256 connections at
  most (WebSocket sessions included), graceful shutdown as before. `hyper` and `hyper-util`
  are now direct dependencies (axum's own).

**Problem.** `axum::serve` builds hyper connections without a timer
([websocket.rs:79](../../crates/transport/src/websocket.rs)), so hyper's header read timeout
doesn't run. A client that opens connections and sends nothing holds a file descriptor each,
before any authentication; at the limit, file writes fail.

**zigbee2mqtt.** Node's defaults: `headersTimeout` 60 s, `keepAliveTimeout` 5 s.

**Fix.** An accept loop with `hyper_util`'s connection builder: a timer, a header read timeout
of 60 s, a cap on open connections, graceful shutdown as today.

**Tests.** A connection that sends nothing is closed (paused clock, in-process).

### X13. A WebSocket client chooses the response topic

- [x] fix(api): only request names zigbee2mqtt knows are answered

  `requests/names.rs`: the bridge extension's `requestLookup` (any case), the names of the
  other extensions (exact), and the OTA pattern (answered on zigbee2mqtt's fixed topics:
  `check/downgrade` on `check`, a successful abort on `update/abort`). Any other name gets no
  response; [unsupported-request.md](unsupported-request.md) is resolved.

**Problem.** Any `bridge/request/<name>` is answered on `bridge/response/<name>` with the raw
name ([requests/mod.rs:139-151](../../crates/api/src/requests/mod.rs)), also a name with control
characters or of 70 kB, which then goes to the broker.

**zigbee2mqtt.** Answers only names of its `requestLookup` (`Z/extension/bridge.js:228-229`).

**Fix.** The one described in [unsupported-request.md](unsupported-request.md): answer the
names of zigbee2mqtt's table (supported or not), ignore the rest.

## 6. F: functional bugs

### F1. Configure reporting responses are read in 3-byte records

- [x] fix(zigbee): a configure reporting response with success records, or a default response, is a success

  `zcl::StatusRecords` (`Write`, `ConfigureReporting`) replaces `parse_status_records`: its
  response command, and herdsman's `parse` (a first SUCCESS is the whole answer, else 3-byte
  or 4-byte records). Also found: a successful default response to Configure Reporting
  (herdsman's waitress takes it) was read as status records (`06 00` as status 0x06); the
  configure path now checks records only in a `configReportRsp`, as the write path does for
  `writeRsp`. A failure without its attribute (`86`) stays a failure (herdsman can't parse
  it and times out).

**Problem.** `parse_status_records` ([frame.rs:315-320](../../crates/protocol/src/zcl/frame.rs))
is `payload.chunks(3).map(|c| c[0])` for write responses (3-byte records) and configure
reporting responses (4-byte records: status, direction, attribute), used at
[execute/zcl/mod.rs:494, 575](../../crates/zigbee/src/execute/zcl/mod.rs). A device that answers
with per-attribute success records is reported as failed (`00 00 03 40` gives statuses 0x00 and
0x40) and its reporting isn't recorded.

**zigbee-herdsman.** `H/zspec/zcl/definition/foundation.js`: `writeRsp.parse` (`:117-137`) and
`configReportRsp.parse` (`:230-250`) return one success as soon as the first status byte is
SUCCESS, else 3-byte and 4-byte records.

**Fix.** Two parsers with herdsman's rules; the callers pick by command.

**Tests.** Payloads `00 00 03 40`, `00 00 05 00 00 00 06 00` (success) and a real failure for
both commands.

### F2. `/get` with several keys of one converter reads only the first

- [x] fix(app): a get of several keys of one converter reads each of them

  The skip is gone from `get_on`: every key calls its converter's `convertGet`, as in
  zigbee2mqtt (`publish.ts` skips a used converter only for `set`). Test:
  `sim_tests/get.rs`, a `get` of `state` and `brightness` on the simulated light, whose values
  were changed without a report, reads both.

**Problem.** `get_on` skips a converter it has used ([set_get.rs:122-127](../../crates/app/src/set_get.rs)),
like `set_on`. `{"state":"","brightness":""}` on a light reads `onOff` only.
`get_group` ([groups/set_get.rs:144](../../crates/app/src/groups/set_get.rs)) doesn't skip.

**zigbee2mqtt.** Only for `set`: `Z/extension/publish.js:211`.

**Fix.** Remove the skip in `get_on`.

**Tests.** A `get` of `state` and `brightness` sends two reads (`crates/app/src/sim_tests/`).

### F3. Home Assistant: `<name>/action` is published twice with `attribute_and_json`

- [x] fix(homeassistant): an action is republished on its own topic only with json output

  As zigbee2mqtt: only with `advanced.output: json`, read from the live settings when the
  action comes. `attribute` had the same double message as `attribute_and_json`. Test:
  `the_action_topic_is_republished_only_for_json_output`, each output in turn through
  `apply_options`.

**Problem.** The extension publishes `<name>/action` always
([homeassistant/state.rs:68](../../crates/api/src/homeassistant/state.rs)); with
`output: attribute_and_json` the bridge publishes it as an attribute topic too
([bridge/state.rs:207-213](../../crates/api/src/bridge/state.rs)). Device triggers fire twice.

**zigbee2mqtt.** Only when `advanced.output` is `json` (`Z/extension/homeassistant.js:1485-1487`).

**Fix.** The same condition, read from the live settings (`ExtensionCx::settings()`).

**Tests.** One `<name>/action` per action with each `output`.

### F4. Home Assistant: endpoint topics and the read-back at start

- [x] fix(homeassistant): endpoint topics follow the cached states at start, and discovery waits for MQTT

  `App::publish_cached_states` emits each cached state as a change (zigbee2mqtt's
  `publishEntityState(.., "publishCached")`), for the start (`publish_cached_states_at_start`,
  after `extensions.start()`) and for Home Assistant's `online`, whose own loop it replaces; the
  bridge's `publish_cached_states` is gone (its publisher already waits for MQTT room). The bus
  has an "MQTT subscribed" signal (`set_mqtt_subscribed`, set by the publisher after its
  subscriptions at a connect); with MQTT enabled the extension's read-back window starts on it,
  once. Tests: `cached_states_are_published_at_start` (app), `homeassistant/tests/start.rs`.

**Problem.**
* `publish_cached_states` publishes to the bus without a `StateChanged` event
  ([bridge/mod.rs:101](../../crates/api/src/bridge/mod.rs),
  [bridge/state.rs:227-256](../../crates/api/src/bridge/state.rs)), and the extension republishes
  `<name>/<endpoint>` only on that event
  ([homeassistant/state.rs:14-52](../../crates/api/src/homeassistant/state.rs)). After a start,
  `light_l1` or `cover_left` entities are "unknown" until their next change.
* The 5 s read-back of retained configs starts when the extension is spawned
  ([homeassistant/mod.rs:181, 217-231](../../crates/api/src/homeassistant/mod.rs)), before MQTT
  is started ([runtime.rs:349-351](../../src/runtime.rs)). With a broker that comes up later,
  stale configs aren't cleared and device triggers aren't learned in that run.

**zigbee2mqtt.** The cached states go through `publishEntityState` (`Z/controller.js`, "Send all
cached states"), so `onPublishEntityState` (`homeassistant.js:1437-1466`) republishes the
endpoint topics. The timer starts after `await mqtt.subscribe(..)` (`homeassistant.js:589-597`).

**Fix.** The cached states at start take the path of a state change (or the extension
publishes the endpoint topics for them). The read-back window starts at the first MQTT connect
with the subscription made; without MQTT (`mqtt.enabled: false`) as today.

**Tests.** Extension tests: the endpoint topic follows the cached state at start; a late
connect still clears a stale retained config.

### F5. `interviewState: "IN_PROGRESS"` is written to `database.db`

- [x] fix(model): an interview that runs is written to database.db as pending, as zigbee-herdsman does

  Write only (decided by the user): `InProgress` is serialised as `PENDING`; the file is read
  as it is, as herdsman does, so `bridge/devices` stays zigbee2mqtt's on the same file (the
  snapshot test has an `IN_PROGRESS` device). A file left by an older zigbee2mqtt-rs shows the
  device interviewing until its next interview (our interview lock is in memory, not the
  file). `interviewCompleted` keeps its value during an interview (herdsman writes `false`);
  it is read only without `interviewState`.

**Problem.** `start_interview` sets `InProgress` with `Change::Structural`
([interview/mod.rs:109-119](../../crates/zigbee/src/interview/mod.rs)) and it is serialised as
`IN_PROGRESS` ([database/mod.rs:266-273](../../crates/model/src/database/mod.rs)). A stop during
an interview leaves it in the file. Here the device then shows `interviewing: true`; in
zigbee2mqtt with the same file `interview()` throws "interview already in progress" forever
(`H/controller/model/device.js:702-706`) and the device has no definition.

**zigbee-herdsman.** Writes `IN_PROGRESS` as `PENDING` (`device.js:609`).

**Fix.** Serialise `InProgress` as `PENDING`, and read `IN_PROGRESS` as pending.

**Tests.** The round-trip test of `crates/model/src/database/mod.rs`, with both directions.

### F6. Group state and member state diverge

- [x] fix(app): group and member states follow each other as in zigbee2mqtt's groups extension

  `groups/sync.rs` ports `onStateChange` row by row: endpoint suffixes and the endpoint's
  membership (`EndpointNames::endpoint`, zigbee2mqtt `Device.endpoint`, now shared with the
  `/set` routing), member payloads under the endpoint name and by `STATE_PROPERTIES` (a
  light's features), the members' other groups, disabled members skipped,
  `shouldPublishPayloadForGroup` (`OFF` / `CLOSE`, `state_<endpoint>` of multi endpoint
  members) and `lastOptimisticState` (in `StateCache`, forgotten with the group).
  `publish_group_state` runs the group -> members part for every group change (zigbee2mqtt's
  `publishEntityState` of a group), so `set_group` no longer calls it itself. Kept: the entity
  that changed is published before those that follow it (zigbee2mqtt publishes them first),
  and a member without a definition is skipped (zigbee2mqtt can't read its exposes). Tests:
  `groups/tests.rs`, with `groups.test.ts`' devices and cases.

**Problem.** [groups/sync.rs](../../crates/app/src/groups/sync.rs) against
`Z/extension/groups.js`:

| Case | Here | zigbee2mqtt |
|---|---|---|
| A member publishes `state_l1` (endpoint `l1` is in the group) | only unsuffixed keys count (`:65-72`), the group doesn't follow | strips the endpoint suffix and checks that endpoint's membership (`:78-90, 105`) |
| Group `/set` with a multi-endpoint member | publishes `state` to the member (`:16-24, 145`) | publishes `state_<endpoint>` (`:130-135`) |
| A member in two groups changes through one group's `/set` | the other group stays stale ([lib.rs:304-308](../../crates/app/src/lib.rs)) | republishes the member's other groups (`:138-146`) |
| A disabled member | updated | skipped (`:120`) |
| A member reports `state: OFF` while others are on | the other keys still go to the group | nothing goes to the group (`:151-155`) |
| Cover groups | `is_on` knows `ON` only (`:50`): the group closes with the first member | `OPEN` / `CLOSE` handled (`:154, 157-174`) |
| `color_mode` | passed to members always | by `STATE_PROPERTIES` (`:55-62`) |

**Fix.** Port `groups.js` case by case into `sync.rs`.

**Docs.** [api.md](../reference/api.md), the `<group>/set` row, when the behaviour matches.

**Tests.** One per row, with the values of zigbee2mqtt's `test/extensions/groups.test.ts`.

### F7. Configure attempts are never reset

- [x] fix(zigbee): a successful configure clears the failed attempts

**Problem.** `end_configure` counts failures and never clears the count
([session.rs:56-63](../../crates/zigbee/src/session.rs)): three failures in total, not in a row,
stop automatic configure until a restart.

**zigbee2mqtt.** `this.attempts.delete(..)` on success (`Z/extension/configure.js:156`).

**Fix.** Remove the entry on success. Unit test in `session.rs`.

### F8. The definition's `version` is ignored

- [x] fix(zigbee): a device is configured again when its definition's version changes

  The 74 scripts have herdsman's versions (FP400's was there, unread); `rhaiport` dumps, emits
  and compares it. `configured` stores the version string; the `1` stored before counts as
  another version. None of the bridge snapshot fixtures has a versioned definition, so they
  didn't change. `rhaiport cmp` of the 74: identical except SIN-4-RS-20, whose option
  `wired_input_enabled` is missing (not from this change), and 412170 (white labels only).

**Problem.** `version` is `"0.0.0"` for every definition
([definition.rs:571](../../crates/devices/src/definition.rs)); `parse_definition`
([load.rs:443-538](../../crates/devices/src/script/load.rs)) reads none, and configure stores
`meta.configured = 1` ([configure.rs:49-51](../../crates/zigbee/src/configure.rs)) and only
tests that the key exists. 74 definitions of zigbee-herdsman-converters have a version
(`grep 'version: "' HC/devices`); `bridge/devices` shows `0.0.0` for them, and a definition
that changes its configure doesn't reconfigure.

**zigbee2mqtt.** Publishes `definition.version`, stores it in `meta.configured`, and
reconfigures when the version isn't `0.0.0` and differs (`Z/extension/configure.js:126-141, 158`).
It also configures a device whose interview failed (`:128` with `Z/model/device.js:79-81`).

**Fix.** `version` in the script's `device(..)` map and in `Definition`; the porting tool emits
it (the `migrate-converter` skill); the 74 scripts get theirs; configure stores and compares
it as zigbee2mqtt does. The bridge snapshot fixtures change: the `bridge-snapshots` skill.

**Tests.** Configure with a stored `"0.0.0"` and a definition at `0.0.1` reconfigures; equal
versions don't.

### F9. Generated definitions differ from zigbee-herdsman-converters'

- [x] fix(devices): generated definitions follow herdsman-converters' generateDefinition

  Done point by point, in files of [generate/](../../crates/devices/src/generate/) by area
  (`lights.rs`, `hvac.rs`, `io.rs`; herdsman's analog tables in `units.rs`):
  * `ota: true` for a device with `genOta` as output cluster, and for a Philips light
    (`philips.m.light` defaults to it).
  * The extends that were comments: `ias_warning()`, `lighting_ballast()`, `thermostat(..)` by
    `ctrlSeqeOfOper` (the device meta's value, else the cached attribute, else heating only;
    herdsman also writes the value it reads into the meta, the generator here only reads),
    `fan_control(..)` (new: herdsman's `m.fanControl`, from `fz.fan` / `tz.fan_mode`),
    `thermostat_ui(..)` per endpoint, `electricity_meter(#{cluster: "metering"})` and the DC
    meter, `binary(..)` and `numeric(..)` of the binary and analog inputs and outputs.
  * `numeric` / `binary` take herdsman's lists per endpoint (`name`, `label`, `unit`,
    `value_min`, `value_max`, `value_step`, `precision`, with `description` and `homeassistant`
    as before); the endpoints of one name share a converter. One corner differs: herdsman's
    `/set` of a name shared by several endpoints with a single `precision` rounds only on the
    first of them (its `groupPrecition` has `undefined` for the others); here every endpoint
    gets it.
  * Lights: one endpoint name each, "only the first endpoint" tested on the extender's whole
    list, an HA on / off light (profile 0x0104, device 0x0100) is a light with
    `brightness: false`.
  * Model and vendor are Rhai string literals (control characters as `\uXXXX`), `null` is `()`.

  Tests: `generated_definitions_match_herdsman` compares the exposes and OTA of 36 mock devices
  (the 27 of herdsman-converters' `test/generateDefinition.test.ts` and 9 more) with what
  herdsman-converters 26.139.0 generates for them (`fixtures/generate.json`, recorded by the
  migrate-converter skill's new `js/generate-fixture.js`);
  `generated_analog_endpoints_convert_like_herdsman` checks the per-endpoint names and precisions
  of reports and `/set`s.

**Problem.** [generate/mod.rs](../../crates/devices/src/generate/mod.rs) and
[tables.rs](../../crates/devices/src/generate/tables.rs) against `HC/lib/generateDefinition.js`:

* No OTA: herdsman sets `ota = true` when an endpoint has `genOta` as output cluster (`:297-299`).
* Emitted as comments only (`tables.rs:24-48`): `ssIasWd`, `genBinaryInput/Output`,
  `genAnalogInput/Output`, `hvacThermostat`, `hvacFanCtrl`, `hvacUserInterfaceCfg`,
  `lightingBallastCfg`, a meter with `seMetering` only, DC electrical measurement. herdsman
  generates the extends (`:104-117, 439-460`); the script functions exist here.
* Several light endpoints: each `light(..)` gets the names of all light endpoints
  (`mod.rs:305-307, 339-340`), so exposes are duplicated. herdsman: one name each.
* Mixed endpoints: "only the first endpoint" is tested per subset (`mod.rs:294, 314`), herdsman
  tests the extender's whole list (`:366, 379`): a switch on endpoint 1 and a dimmer on 2 give
  `state` here and `state_1` there.
* An endpoint with profile HA and device ID 0x0100 is a light with `brightness: false` in
  herdsman (`:357-359, 387-389`), a switch here.
* A modelID with 0x08 or 0x0C is written as `\b` / `\f`, which Rhai refuses (`mod.rs:512`): the
  device gets no definition at all.

**Fix.** Follow `generateDefinition.js` point by point.

**Tests.** The mock devices of zigbee-herdsman-converters' `test/generateDefinition.test.ts`,
compared with its expected output.

### F10. Environment variable messages are never shown

- [x] fix(app): environment variable messages are logged, and a section's variable applies

  `Config::env_notes()` returns what the variables did (the plan's "`Config::load` returns
  the notes", as a method), and `Built::new` logs it after `init_logging`. `#[derive(EnvOverride)]`
  applies a struct's own variable first (`EnvOverrides::section`: JSON in place of the file's
  section, the defaults filling in the rest), then its settings' variables; `bridge/info`
  applies the variables before merging the defaults, as zigbee2mqtt does. Tests in
  `config/env.rs`.

**Problem.** `Config::load` logs `Settings from environment variables: ..` and `.. is not a
setting zigbee2mqtt-rs uses, ignored` ([config/mod.rs:149-155](../../crates/app/src/config/mod.rs))
before `init_logging` runs ([runtime.rs:228, 231](../../src/runtime.rs)). **(run)**
[compatibility.md](../reference/compatibility.md) says the second one is logged. A variable for
a whole section (`ZIGBEE2MQTT_CONFIG_FRONTEND='{"enabled":true,"port":9000}'`) is ignored;
zigbee2mqtt parses it as JSON (`Z/util/settings.js:376`).

**Fix.** `Config::load` returns the notes and `Built::new` logs them after `init_logging`.
`EnvField` for object and array settings parses JSON.

**Tests.** `crates/app/src/config/env.rs`: the section variable applies; the notes are returned.

### F11. YAML that js-yaml reads stops the start

- [x] fix(app): configuration.yaml with numeric keys or integers beyond 64 bits loads

  `crates/app/src/config/yaml.rs` reads `configuration.yaml` and the files of `!secret`
  references: every key of a mapping becomes a string (JavaScript object keys), so the keys of
  all sections are covered, not only `groups` and `devices`; a key given twice (`1` and `'1'`)
  is refused as js-yaml does.

**Problem.** **(run)** `groups:` with unquoted numeric keys (`1:`) fails with
`groups/?: invalid type: integer 1, expected a string`; an integer above 64 bits anywhere in
the file fails too. js-yaml turns such keys into strings and such numbers into floats.

**Fix.** Keys of `groups` and `devices` are read as string or integer; an integer too large
for 64 bits becomes a float.

**Tests.** Both files load, with a round trip that writes the keys quoted, as zigbee2mqtt does.

### F12. Z-Stack: two start commands time out after 6 s

- [x] fix(adapter): Z-Stack's start commands wait 40 s for their answer, as in zigbee-herdsman

  `Request::response_timeout` (crates/znp) gives 40 s for `startupFromApp` and
  `bdbStartCommissioning`, which the client uses instead of its own timeout. The simulator's
  new `NcpFault::SlowAnswer` answers a Z-Stack command late; `the_start_commands_may_answer_late`
  (`znp/sim_tests.rs`, paused clock) forms a network and restores it with 30 s answers, and
  a 41 s answer stops the start.

**Problem.** One response timeout of 6 s ([znp/client.rs:111, 242](../../crates/znp/src/client.rs)),
also for `startupFromApp` ([startup/mod.rs:204-208](../../crates/adapter/src/znp/startup/mod.rs))
and `bdbStartCommissioning` ([commission.rs:70-75](../../crates/adapter/src/znp/startup/commission.rs)).

**zigbee-herdsman.** 40 s for those two (`H/adapter/z-stack/znp/znp.js:167`).

**Fix.** A per-request timeout in the ZNP client, 40 s for the two commands. Simulator test
with a delayed answer on a paused clock.

### F13. Availability: color temperature isn't read back on some lights

- [x] fix(app): a light with only a color temperature is read back when it reconnects

  `App::get_actions` takes the item's keys; it also pauses 500 ms after an item no converter
  handles, as herdsman does.

**Problem.** After a device comes back, `read_state` asks for the first key of each item
([ping.rs:16, 58-88](../../crates/app/src/availability/ping.rs)): for `["color", "color_temp"]`
always `color`. A color-temperature-only light has no converter for `color`, routing fails and
the item is skipped.

**zigbee2mqtt.** Finds a converter that has any of the item's keys, then calls its `convertGet`
with the first key (`Z/extension/availability.js:311, 331`).

**Fix.** Route with each key of the item until a converter matches.

### F14. Availability: a passive device's timeout

- [x] fix(app): a passive device already offline isn't published again at its timeout

**Problem.** Described in [availability-passive-timeout.md](availability-passive-timeout.md).
Its assumption is now checked: `Z/extension/availability.js:139` is
`setTimeout(this.publishAvailability.bind(this, device, true), ..)`, so the last-seen line is
logged and the publish isn't forced. Apply the note's fix and close the note.

### F15. OTA: Lumi file version and one device quirk

- [x] fix(app): OTA checks use the Lumi file version, and write the scenes group of PP-WHT-US

  `crates/app/src/ota/quirks.rs`; the write comes where herdsman's `checkOta` makes it (before
  Image Notify for a check, before the index lookup otherwise).

**Problem.** `check_current` ([ota/mod.rs:305-347](../../crates/app/src/ota/mod.rs)) uses the
file version the device reports. herdsman takes `meta.lumiFileVersion` instead for
`lumi.airrtc.agl001`, `lumi.curtain.acn003` and `lumi.curtain.agl001`
(`H/controller/model/device.js:1283-1291`), and writes a genScenes attribute before the query
for `PP-WHT-US` (`:1270-1276`).

**Fix.** Both quirks in `ota/`, with herdsman's values in the tests.

### F16. Smaller engine differences

- [x] fix(devices): read messages, converters without key, the definition timeout and transitions as in herdsman

  No bundled script had a converter without `key`. A `read` message's data is a map of the
  attribute names (herdsman: an array); the CCTFR6400, EER51000 and EER53000 now have
  `fzLocal.cctfr6400_ignore_thermostat_read`. `meta.timeout` goes with the requests of the
  converters calling herdsman's `utils.getOptions` (`ToZigbee::meta_options`: the generic
  `write`, `command`, `reset`, and `identify`; none of the thermostat or Tuya converters of the
  three definitions with a timeout, T000R_ZG, R7049 and SA12IZL); rhaiport emits it.

* A script toZigbee converter without `key` handles nothing
  ([converters.rs:184](../../crates/devices/src/converter_model/converters.rs)); in zigbee2mqtt it
  takes every key (`!c.key || c.key.includes(key)`).
* The message type `read` isn't a `MessageType`
  ([message.rs:71-90](../../crates/devices/src/converter_model/message.rs)), so a script with
  `types: ["read"]` doesn't load; an incoming read request is answered and not passed to
  converters ([incoming/mod.rs:185-188](../../crates/zigbee/src/incoming/mod.rs)).
* The definition's `meta.timeout` isn't passed to requests (`HC/lib/utils.js:543-546`).
* The light `transition` is parsed with `str::parse` instead of `utils::to_number`
  ([light/mod.rs:104-122](../../crates/devices/src/light/mod.rs)): `"1.5s"` is refused, the error
  text differs, and a value out of range saturates instead of failing.
* A `modelId` of `""` isn't looked up as "no model"
  ([registry/mod.rs:121](../../crates/devices/src/registry/mod.rs); herdsman `HC/index.js:191`).
