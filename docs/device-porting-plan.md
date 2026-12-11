# Device porting plan

Status: plan (December 2026, herdsman-converters 26.125.0). **4,205 of 4,619** definitions are
ported (91.0 %); **414** are left, in 124 of herdsman's vendor files (2026-12-11; the batches below
were sized when 788 were left). This plan sorts them into batches by what each needs, with an
approximate size per batch. Ports follow the
[migrate-converter](../.claude/skills/migrate-converter/SKILL.md) skill; this document only says
what to port in which order and what has to be built first.

Contents:

1. [How the batches are made](#1-how-the-batches-are-made)
2. [Sizes](#2-sizes)
3. [Overview](#3-overview)
4. [Phase A: translator gaps and small converters](#4-phase-a-translator-gaps-and-small-converters)
5. [Phase B: generic building blocks](#5-phase-b-generic-building-blocks)
6. [Phase C: Tuya](#6-phase-c-tuya)
7. [Phase D: vendors](#7-phase-d-vendors)
8. [Working a batch](#8-working-a-batch)

## 1. How the batches are made

`rhaiport blockers` (the translator in `.claude/skills/migrate-converter/scripts/rhaiport/`) lists
every construct the translator can't translate yet, for each definition not ported.
`rhaiport classify` sorts the definitions into this plan's batches:

* Each blocker belongs to a **family**: a door lock converter, a custom cluster command, a local
  converter that needs a hand port, and so on (`FAMILIES` in `rhaiport/commands/classify.py`).
* **Generic batches** (A, B) build something every vendor can use: a translator mapping, a
  native converter, a core feature. A definition belongs to the first generic batch after which
  it has no blocker left, so it can be ported by `rhaiport batch` once that batch has landed.
  Exception: every definition that needs a door lock is in B4.
* **Vendor batches** (C, D) take every other definition. These need the vendor's own code: vendor
  extends and converters (native in `devices/src/vendors/`), or local converters ported by hand
  to Rhai. They come after phase B, so they can use all the generic building blocks.

Refresh the numbers (each batch's count shrinks as building blocks land) and list a batch's
models:

```bash
export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"
S=.claude/skills/migrate-converter/scripts
rp() { PYTHONPATH=$S python3 -m rhaiport "$@"; }
DUMP_FILES=all node $S/js/dump.js > /tmp/all_defs.json
rp blockers --defs /tmp/all_defs.json > /tmp/blockers.json
rp classify /tmp/blockers.json                 # every batch with its count
rp classify /tmp/blockers.json --models B4     # one batch: model, file, blockers
node $S/js/coverage.js                         # ported / total
```

A change to this plan (a new batch, a vendor moved) goes into `rhaiport/commands/classify.py` in the same change.

## 2. Sizes

Approximate effort for one developer working with Claude Code. Only the relative sizes are
reliable.

| Size | What it means | Rough effort |
|---|---|---|
| **S** | Translator mappings or a few small native converters that follow existing ones | 1 to 3 days |
| **M** | One new native building block (Rust, Rhai binding, rhaiport mapping, tests), or 10 to 25 hand ports of simple converters | 3 to 5 days |
| **L** | A native subsystem (new cluster semantics, a core change, HA discovery of a new entity type), or many distinct vendor converters | 1 to 2 weeks |
| **XL** | Mostly one-off hand ports, each device with its own logic | 2 weeks or more; split it further |

Batches marked **design first** change the core or add a feature area. Propose a design and get
it agreed before writing them.

## 3. Overview

| Batch | What | Definitions | Size | Needs | Status |
|---|---|---:|:---:|---|---|
| **A1** | Translator gaps | 44 | S | | done |
| **A2** | Generic legacy `fz.*` / `tz.*` converters | 22 | S | | done |
| **A3** | Inline value converters (JS → Rhai closures) | 18 | S | | partly: 2 done, 16 moved to C4 |
| **B1** | Covers driven by level or on/off | 12 | S | | done |
| **B2** | Fans | 2 | S–M | | done (7 with the fans of other batches) |
| **B3** | IAS ACE keypads and alarm panels | 18 | M | | done |
| **B4** | Door locks (Yale, Kwikset, ...) | 51 | L, design first | | partly: 44 done, 7 left (see its outcome) |
| **B5** | Mutated modern extends | 5 | S–M | | done |
| **B6** | Polling (`m.poll`) | 7 | M | | done |
| **B7** | Exposes computed from options and device | 29 | M, design first | | done (25 in the final list) |
| **B8** | Custom cluster commands | 0 (unblocks 62) | L, design first | | done |
| **B9** | `onEvent` handlers | 4 | S | | partly: 3 done, PSBZS A1 moved to C4 |
| **C1** | Tuya datapoint extends and converters | 41 | M | A1 | done: 28 ported, 6 moved to C2a, C3, C4 (see its outcome) |
| **C2a** | Legacy Tuya thermostats | 14 | L | | todo |
| **C2b** | Legacy Tuya dimmers and lights | 8 | M | | todo |
| **C2c** | Other legacy Tuya converters | 34 | L | | todo |
| **C3** | Zosung IR blasters | 4 | M | B8 | todo |
| **C4** | Tuya, Moes, Hobeian local converters | 23 + 18 | M | A3 | todo |
| **D1** | Thermostat vendors (Sinope, Slacky, Namron, ...) | 72 | L | A1 | todo |
| **D2a** | IKEA | 13 | M | B2, B8 | partly: 8 done |
| **D2b** | Philips | 14 | M | A2 | todo |
| **D2c** | Lumi / Aqara | 16 | L | | todo |
| **D2d** | Bosch | 17 | L | B8 | todo |
| **D2e** | Schneider Electric | 23 | L | B5, B8, B9 | partly: 9 done |
| **D2f** | Sunricher | 19 | M | D1 (Namron converters) | partly: 3 done (and smarli. S-ZB-COV1-R251) |
| **D2g** | Legrand, Develco, Ubisys, OSRAM, AduroSmart, eWeLink | 36 | L | B6, B8, B9 | partly: Develco (2), AduroSmart (2) done |
| **D3** | Remotes and switches with own protocols (Terncy, Candeo, Heiman, Livolo, ...) | 61 | L | B8 | partly: Terncy (13), Heiman (8) done |
| **D4** | DIY and small makers | 83 | L | B5, B7 | partly: Bituo Technik, Shinasystem, SmartThings, Niko, Centralite 3156105, ZigUSB_C6 done |
| **D5** | Long tail: 75 vendor files with 1 to 3 definitions each | 98 | XL | | partly: 26 done |

Totals and coverage after each phase:

| Phase | Definitions | Effort, roughly | Ported afterwards |
|---|---:|---|---|
| A | 84 | 1 to 1.5 weeks | 3,915 (84.8 %) |
| B | 128 | 7 weeks | 4,043 (87.5 %) |
| C | 124 | 5 to 6 weeks | 4,167 (90.2 %) |
| D | 452 | 14 weeks | 4,619 (100 %) |

Phase A needs no design and goes first. Within phase B the order can follow the payoff:

1. B4 (51 definitions; 44 done).
2. B8, which C3, D2a, D2d, D2e, D2g and D3 need (62 definitions).
3. B7, then the rest.

Phase C and D batches are independent of each other once their "Needs" have landed.

## 4. Phase A: translator gaps and small converters

**Outcome of phase A** (2026-12-10). 63 definitions ported, all with exposes and options identical
to zigbee2mqtt's. A2's definitions joined A1 once their converters existed. Moved out:

* AC201 to B2 (it needs the fan converters), TRV603-WZ out of phase A.
* TS0601_cover_5 (its exposes are a function of the device) and ZWT198/ZWT100-BH (its own
  `ZWT198_schedule` converter) to C4.
* 16 of A3's 18 definitions to C4. ZY-M100-24GV3's exposes are a function of the device. The
  other 15 have inline converters that send other datapoints (`tuya.sendDataPoint*`), call
  `publish`, or write `meta.state` / `device.meta`. A closure can't do that, so they need script
  `from_zigbee` / `to_zigbee` converters like C4's. Two patterns among them need a decision
  first: herdsman's silent `meta.state.x = ..` writes (BAC-001, BAC-002-ALZB, E40, EONE,
  L2-T-F-MF, ST001, TYBAC-006, TS0601_floor_thermostat_006), and state kept outside the device
  (`globalThis` in ZHT-S01, `device.meta` in TS0601_futurehome_thermostat).

The hand translations of JavaScript functions (inline converter sides, `fzConvert`, `scale`) are
kept in `.claude/skills/migrate-converter/scripts/rhaiport/translations/`, so `rhaiport regen` keeps them.

**A1. Translator gaps** (44, S). The native pieces mostly exist, and rhaiport doesn't map them
yet:

* `m.electricityMeter` with `fzMetering` / `fzElectricalMeasurement`.
* `m.linkQuality`, `m.forceDeviceType`, `m.writeTimeDaily`, `m.text`, `m.thermostat`
  `setpointsLimit`, `m.thermostatUi`, and the `homeassistant` argument of `m.numeric` / `m.binary`.
* Meta `disableActionGroup`, function-valued `disableDefaultResponse`, and `zigbeeCommandOptions`.
* Tuya value converters `basic.lookup`, `basic.raw` and `basic.divideByWithLimits`; manufacturer
  predicates of white labels.
* Configure statements with `manufacturerOptions`, a `configureReporting` with a manufacturer
  code (`zcl::report` takes no options today), and `reportableChange: undefined`.
* Attributes missing from the cluster table (`genOnOff.tuyaOperationMode`,
  `hvacThermostat.stelproSystemMode`).

A few `fzConvert` arguments are functions and are ported by hand. Run `rhaiport regen` afterwards, since
the mappings also change scripts already generated.

**A2. Generic legacy converters** (22, S). Native ports of herdsman's `fz.*` / `tz.*` that are
still missing:

* `fz.co2`, `fz.pm25`, `fz.soil_moisture`, `fz.occupancy_timeout` / `tz.occupancy_timeout`
* `fz.power_source` / `tz.power_source`, `tz.temperature`, `tz.humidity`
* `tz.identify`, `tz.squawk`, `tz.factory_reset`, `tz.battery_voltage`, `tz.TYZB01_on_off`
* `fz.meter_identification`, `fz.curtain_position_analog_output`
* `tz.thermostat_ac_louver_position`, `fz.on_off_force_multiendpoint`
* the `firstEndpoint` / `overrides` endpoint form

Each is a few lines next to its neighbours in `devices/src/converters/`, with an `FZ` / `TZ`
line in rhaiport.

**A3. Inline value converters** (18, S). Tuya datapoint tables with inline `{from, to}`
functions. Rhai already takes closures for them (`references/rhai-api.md`, section 4). The work
is translating each JavaScript function by hand. rhaiport could write the rest of the script
and leave the function as a marked gap, so the batch only edits the closures.

## 5. Phase B: generic building blocks

**B1. Covers driven by level or on/off** (12, S; 7 more in other batches). Native
`fz.cover_position_via_brightness`, `tz.cover_via_brightness` and `fz.cover_state_via_onoff`, and
the `command_cover_open` / `close` / `stop` action converters, next to `extends/cover.rs`.

**B2. Fans** (2, S–M; 6 more in other batches, among them the IKEA air purifier). The fan expose (`e.fan()`) and `fz.fan` / `tz.fan_mode` / `fz.fan_speed`. Check
Home Assistant's fan discovery against zigbee2mqtt with the `ha-discovery` skill.

**B3. IAS ACE keypads and alarm panels** (18, M). The `ssIasAce` commands a keypad sends
(`fz.command_arm`, `command_arm_with_transaction`, `command_emergency`, `command_panic`), the
answers it expects (`tz.arm_mode`, `m.iasGetPanelStatusResponse`,
`m.iasArmCommandDefaultResponse`), and the transaction number kept between them. Answering the
device goes through `responders`; the panel state lives in `meta.store`.

**B4. Door locks** (51, L, design first). Locks aren't supported from scripts at all today.

* **Converters:** `closuresDoorLock` with `fz.lock`, `fz.lock_operation_event`,
  `fz.lock_programming_event`, `tz.lock`, the PIN codes (`tz.pincode_lock`,
  `fz.lock_pin_code_response`, `fz.lock_set_pin_code_response`, `tz.lock_userstatus`),
  `tz.lock_sound_volume`, the auto relock time, and `m.lock` with its `pinCodeCount`.
* **Exposes and discovery:** the lock and PIN code exposes, and Home Assistant's lock discovery.
* **Vendors:** Yale has 30 of them, and most share one local extend (`lockExtend`: the lock
  converters, battery and binds, with a few arguments). Once the lock converters exist, Yale is
  one vendor extend plus `rhaiport batch`. Kwikset (7), Onesti (3), Heimgard (3), Weiser (2), Schlage,
  Danalock and others make up the rest.

**B5. Mutated modern extends** (5, S–M; 15 more in other batches). Local wrappers that change the
exposes or converters of an `m.*` result after it is built (`MUTATED m.numeric`, `m.enumLookup`,
`m.onOff`, ...). Translate them as the extend plus a local extend overriding what the wrapper
changes. Mostly rhaiport work; `rhaiport compare` doesn't catch swapped converters, so each needs a
converter test.

**B6. Polling** (7, M; 13 more in other batches, e.g. Ubisys and Namron). A native `m.poll`:
reads on a timer (`Action::Timer`, keyed by the device), with the interval from the device option
(`option` / `optionKey`, `defaultIntervalSeconds`). It restarts when the option changes, and its
timers are cleared by `App::forget`. A `poll` given as a function needs a Rhai closure that
returns actions.

**B7. Exposes computed from options and the device** (29, M, design first; 7 more in other
batches). Today `device_exposes` is declarative: endpoints, manufacturer and firmware conditions.
Herdsman's `exposes: (device, options) => [...]` functions also read device options and other
device fields. A Rhai closure `|device, options| [...]` would cover them. It needs:

* a decision on what `device` exposes to scripts;
* republishing `bridge/devices` when a device option changes (as zigbee2mqtt does);
* herdsman's dummy device, for `bridge/definitions`.

Each definition's function is then translated by hand. Tuya has 12 of them.

**B8. Custom cluster commands** (unblocks 62, L, design first). The `commands` /
`commandsResponse` of `m.deviceAddCustomCluster`, with their parameter types, are dropped today.

* **What to build:** encoding them in `crates/protocol`, decoding incoming custom commands into
  `command<Name>` messages for converters, `zcl::command` on custom clusters from Rhai and native
  code, and the Dev console.
* **Who needs it:** Bosch (11), Terncy (9), IKEA (6), Heiman (4), Yokis (4), the Zosung IR
  blasters (4), and about 25 more. None of them is ported by this batch alone, so it has no count
  of its own.
* **Done:** `CustomCluster` carries `commands` / `commands_response` (herdsman's `Command`
  shape; Rhai `custom_cluster(.., #{ commands, commands_response })`, native `.with_commands`).
  A cluster named like a standard one merges with it, any other replaces the cluster with its
  ID, and the custom cluster for an ID is picked by herdsman's manufacturer preference.
  `ZclCommand` keeps the command as a name or ID and its payload as parameters or bytes; the
  core looks it up and encodes it when it is sent (`resolve_command`), so a group gets the
  definition of the member that built the action. A command with a response is sent with
  disable-default-response and waits for the response; incoming ones get no default response.
  Incoming custom commands decode with the device's clusters, which replaces the hand-written
  Tuya `tuyaAction` decoding. `bridge/definitions` publishes the commands (fixtures: TS011F-SlD
  and HS-SWL100ZB-VNM). rhaiport emits the commands: 55 scripts regenerated, all identical.

**B9. `onEvent` handlers** (4, S; 18 more in other batches). The generic pieces exist:
`on_device_announce`, `responders`, timers. This batch ports the four definitions that need
nothing else. The vendor handlers (Ubisys, Legrand, Schneider, Aurora, OSRAM, ...) are ported
with their vendors in phase D.

**Outcome of B1, B2, B3, B5, B6 and B9** (2026-12-10). 52 definitions ported, all with exposes and
options identical to zigbee2mqtt's (B2's fans also with identical Home Assistant discovery). Moved
out: PSBZS A1 to C4 (its `onEvent` is ported, its Tuya value converters are not). Generic pieces
added on the way, which later batches can use:

* a default response only for commands without a response of their own (herdsman's
  `sendDefaultResponse` rule, from the cluster table), and `ZclAction::Response` for answers with
  the device's transaction number;
* `poll` inside `extend(#{..})`, polls stopping at their first failure and skipping disabled
  devices, `zcl::command(..)` in polls and configure;
* a `Try` fallback can fail with the error it caught (`Action::rethrow()`, herdsman's `catch (e)
  { ..; throw e; }`);
* reporting configs with `change: null` (a null reportable change, recorded as herdsman does);
* `m.text`'s `validate`, `without_exposes(ext)` for wrappers that change an extend's exposes,
  `reconfigure_reportings_on_device_announce()`, and `deviceInterview:successful` hooks.

**Outcome of B7** (2026-12-10). 25 definitions ported, with exposes and options identical to
zigbee2mqtt's for every device of each definition (each fingerprint and zigbee model) and for
the dummy device. Added on the way:

* `exposes: |device, options| [..]` closures, with herdsman's `device` fields, `is_dummy_device`
  and `device.get_endpoint(id)`; the tuya scripts generate them from herdsman's results for each
  device (`rhaiport/translate/exposes_fn.py`), and `rhaiport compare --dummy` / `--exposes-only` compare the variants;
* `endpoints: |device| #{..}` closures for `endpoint` functions that read the device's endpoints
  (4 here, 6 more in herdsman: FLS-M, A319463, LD6, Cigol Connect, ptvo.switch, ACW02-ZB);
* `zcl::set_power_source_when_unknown(..)`, and `else if` chains, `device && ..`, `===` and `!==`
  in configure and device conditions.

**Outcome of B4** (2026-12-10). 44 of the 51 definitions ported, all with exposes and options
identical to zigbee2mqtt's, and their converters checked against herdsman's in
`devices/src/tests/locks.rs`. Added on the way:

* the lock converters (`fz.lock`, the operation / programming events, the pincode and user status
  responses, `fz.lock_programming_event_read_pincode` as a responder, `tz.lock`,
  `tz.pincode_lock`, `tz.lock_userstatus`, the auto relock time and sound volume) and presets
  natively in `devices/src/extends/lock.rs`, `m.lock()`, and the `pin_code_count` meta (also in a
  local `extend(#{..})`); generated definitions get `m.lock` for closuresDoorLock;
* incoming cluster commands decoded from herdsman's table (`zcl::decode_command`, a port of
  `parsePayloadCluster` with its conditions, list lengths and non-values) instead of a hand list.
  This also fixes B3's keypads, whose `arm` and `getPanelStatus` arrived as `raw`;
* Yale's `lockExtend` and four local converters in `devices/yale/base/local.rhai`; `dump.js`
  names extends a device file defines for itself (`yale.lockExtend`);
* an `extend(#{ from_zigbee, responders })` in `from_zigbee`, for converters that also read.

Left, each a hand port: Datek 0402946 (manufacturer attributes of closuresDoorLock and genBasic,
five setters), the three Onesti locks (Nimly, NimlyCodePRO, easyCodeTouch_v1: PIN code decoding
and their own attributes), Heimgard HT-SLM-2 (`heimgard.fzLocal` / `tzLocal`), Wyze WLCKG1 (raw
frames of cluster 0xFC00 with a sequence check that needs state kept between messages, which
scripts can't keep yet) and Yale ZYA-C4-MOD-S (`manuSpecificAssaDoorLock`, after B8).

## 6. Phase C: Tuya

Tuya is the largest single vendor left: 104 definitions of `tuya.js` aren't ported. Phase C holds
124 definitions: 66 from `tuya.js` and 58 from Tuya-based vendor files (Moes, Hobeian, Skydance,
BOX, Woox, Zemismart, ...). The other 38 of `tuya.js` are in phase A and B batches.

**C1. Datapoint extends and converters** (41, M). Native typed extends for:

* the datapoint extends `tuya.dpEnumLookup`, `dpBinary`, `dpNumeric`, `dpOnOff`, `dpBattery`,
  `dpTemperature`, `dpHumidity`, and `tuya.combineActions`;
* `tuya.tuyaWeatherForecast` (it answers the device);
* `tuya.fz.operation_mode` / `tuya.tz.operation_mode` (with the `tuyaOperationMode` attribute
  from A1), `tuya.fz.multi_action`, and the TS0216 siren converters.

Each with its rhaiport mapping, then `rhaiport batch`.

**Outcome of C1** (2026-12-11). 28 definitions ported, all with exposes and options identical to
zigbee2mqtt's (ZG-101Z/D compared with `--app-version 145`, the version its fingerprint needs), and
the new converters checked against herdsman's in `devices/src/tests/tuya/{dp_extends,buttons,
thermostat_values}.rs`. Of the 41 counted, 7 were already ported by earlier batches. Added on the way:

* the datapoint extends natively in `devices/src/vendors/tuya/dp_extends.rs` (`tuya::dp_enum_lookup`,
  `dp_binary`, `dp_numeric`, `dp_light`, `combine_actions`; the `dpOnOff`, `dpBattery`, ... presets
  through them), the button converters (`operation_mode`, `multi_action`, `switch_scene`,
  `on_off_action_legacy`, `backlight_mode_low_medium_high`) in `buttons.rs` and the TS0216 siren
  in `siren.rs`; `fz.power_source` (missed by A2);
* `action_enum_lookup` takes herdsman's `parse` as a closure; a read of a cluster by an ID unknown
  to herdsman uses the decimal ID as its name (herdsman's `getCluster`);
* rhaiport: the datapoint extends and `combineActions` (`dump.js` records an extend passed as an
  argument), the genOnOff / manuSpecificTuya2 / manuSpecificTuya3 attributes `tuyaBase` adds,
  `read(0xe001, ..)`, `if (device.getEndpoint(n))` blocks in `for` loops,
  `(0, utils_1.ignoreUnsupportedAttribute)`; MUMUBIZ's `dpTHZBSettings` is a Rhai base module
  (`devices/mumubiz/base/local.rhai`);
* for the moved definitions: the value converters `TV02SystemMode`, `TV02FrostProtection`,
  `thermostatHolidayStartStop` and `phaseVariant5` (a converter that sends another datapoint
  picks it from the value, `ValueConverter::datapoint`).

Moved: TV02-Zigbee (`thermostatScheduleDaySingleDP`, 8 definitions use it), TRV602Z, TRV603-WZ and
TS0601_smart_temperature_switch (their own schedule converters) to C2a; ZM6LT1 (Moes's segmented
datapoint transfer over the Zosung cluster, shared with ZM7LT3) to C3; GX03 (a `from` that
publishes and sends datapoints) to C4.

**C2. Legacy Tuya converters** (56 in total). Herdsman's `legacy.ts` holds about 170 different
converters these definitions use, many of them for a single device. Split by kind:

* **C2a. Thermostats** (14 + 4 from C1, L): the `tuya_thermostat*` family (setpoint, child lock, weekly
  schedule, presets, boost, valve detection, window detection), `etop_thermostat` and
  `siterwell`. Native in `vendors/tuya/legacy/`, next to the legacy cover already ported.
* **C2b. Dimmers and lights** (8, M): `tuya_dimmer`, `tuya_dimmer_state` and `tuya_light_wz5`.
* **C2c. The rest** (34, L): device-specific legacy converters (`ZB003X`, air quality, sirens,
  ...). Port them per device, in Rhai where the converter is self-contained and natively where
  several definitions share it.

**C3. Zosung IR blasters** (4 + ZM6LT1 from C1, M, needs B8). The IR code transfer
(`zosung_send_ir_code_00` … `05`, `zosung_learn_ir_code`, `zosung_ir_code_to_send`): a multi-step
exchange on a custom cluster, with state between the steps. Native responders.

**C4. Local converters of Tuya, Moes and Hobeian** (23, M). Hand ports to Rhai. Nine of them also
have inline value converters (the A3 technique). PSBZS A1 (Lidl, from B9) joins them: its watering
timer and schedule slot value converters, and GX03 (from C1): its valve state converter publishes
the timers and sends two datapoints when it first reports.

## 7. Phase D: vendors

Each batch is one vendor or a group of similar vendors. They need native vendor code in
`devices/src/vendors/<brand>/` and hand ports of local converters. Shared Rhai goes in
`devices/<brand>/base/`.

**D1. Thermostat vendors** (72, L). Sinope (14, done), Slacky DIY (15), Namron (9), CTM (7), Owon (6),
Stelpro (6), Lytko (6), Danfoss (4), Eurotronic (3), Acova (2).

* Start with the Namron converters (`namron_hvac_user_interface`, `namron_thermostat_child_lock`,
  `namron_thermostat`). Slacky DIY (13), Namron (4) and Sunricher (2) share them, so they are
  native.
* The rest are thermostat local converters on top of the existing `m.thermostat` and
  `converters/thermostat`: setpoint limits, display and keypad settings, floor sensors, schedules.

**D2. Major brands** (138 in total, 7 batches). Each brand has native vendor code already; these
batches extend it.

* **D2a. IKEA** (13, M, needs B2 and B8): `ikeaConfigureRemote`, the air purifier (a fan),
  `tradfriOccupancy`, `smartPlugLedEnable`, `tradfriRequestedBrightness`, and the commands of the
  remotes' custom clusters.
* **D2b. Philips** (14, M): the Hue wall switch (with its device mode), Tap, Tap Dial, smart
  button and dimmer switch events, and the motion sensor's sensitivity and LED indication.
* **D2c. Lumi / Aqara** (16, L): curtain motors (calibration, limits, battery, charging), the TRV
  (`lumi_trv`), the T1 bathroom heater, and presence settings.
* **D2d. Bosch** (17, L, needs B8): about 35 vendor extends (`handleRenamedCustomCluster`,
  `handleZclVersionReadRequest`, `boostHeating`, `childLock`, `errorState`, `testMode`, ...) on
  custom clusters with commands.
* **D2e. Schneider Electric** (23, L, needs B5, B8 and B9): thermostats, dimmers and shutters with
  20 local converters, `onEvent` handlers, and mutated `m.numeric` extends.
* **D2f. Sunricher** (19, M): `motorControl`, `configureReadModelID` / `setModel`,
  `indicatorLight`, the SR…Pro panels, and the Namron converters from D1.
* **D2g. Legrand, Develco, Ubisys, OSRAM, AduroSmart, eWeLink** (36, L, needs B6, B8 and B9):
  Legrand's Green Power converter and device modes; Develco's air quality, pulse counter and LED
  extends; Ubisys's polling and `onEvent` configuration; eWeLink's motor extends.

**D3. Remotes and switches with own protocols** (61, L, needs B8). Terncy (13), Candeo (13),
Heiman (12), Livolo (10), Yokis (6), Yandex (4), Third Reality (3).

* **Terncy, done** (2026-12-11): the 13 definitions, exposes identical to zigbee2mqtt's. Rhai
  in `devices/terncy/` with a base module (the AduroSmart and dimmer custom clusters with their
  commands, the raw click / motion converters, the switch and DIM003 settings). Two generic
  additions: the `src_endpoint` request option (herdsman `srcEndpoint`, the LED feedback write
  from endpoint 110), and native extends callable from script converters and responders
  (`fz::occupancy_with_timeout().convert(..)` / `.respond(..)`, for `terncy_raw`).
* Livolo talks a non-standard protocol (local extends throughout).
* Terncy, Yokis and Heiman send custom cluster commands.
* Candeo has rotary remotes on a manufacturer cluster.

**D4. DIY and small makers** (83, L). Custom devices DIY (10), Bituo Technik (7), EasyIoT (7),
Shinasystem (7), Nodon (6), Sber (6), SmartThings (6), Diyruz (5), Inovelli (5), Pushok (5),
Niko (4), Centralite (4), and four more.

* Mostly self-contained local converters, ported by hand to Rhai. Low risk per device, but each
  is its own work.
* Bituo Technik needs the A1 mappings. Nodon and Sber need B5.

**Local converters ported by hand, 2026-12-11.** Translations of local converters that
rhaiport can't derive live in `scripts/rhaiport/translations/local_converters.py` (a needle in the converter's source →
Rhai, or a function of the vendor's base module); rhaiport loads them, so the batch tools port
these definitions like any other. Done this way: acova, BITUO TECHNIK, Centralite 3156105, CTM,
Keen Home, climax, Javis, Leviton, Miele, MultIR, Slacky-DIY, Vesternet, SmartThings arrival
sensors, ShinaSystem, LiXee, Lytko, Moes ADCBZI01, Profalux, Schneider Electric (9), Niko, Yale
ZYA-C4-MOD-S, OWON PC321, Plugwise, Stelpro, Perenio, DEVI, Linptech, xyzroe ZigUSB_C6, Sinopé
(all 14, Ouellet OTH3600-GA-ZB with them; the display time is `zcl::write_local_time`), Stello
(in the Stelpro folder), custom_devices_diy's ptvo, ZigUP, CC2530 router and smarthjemmet.dk
switches, MySmartHouse AirQMon / pzem.dc and xyzroe ZigUSB / ZigDC (in the custom_devices_diy
folder), Tuya TS0301_dual_rail_2, ZT08, TS110E_1gang_2, TS011F_with_threshold,
TS0601_knob_dimmer_switch, TS0601_smart_scene_knob and Haozee HZ-WT02 (in the Tuya folder),
EasyIoT ZB-IR01, ZB-SP1000, ZB-RS485, ZB-RS232, ZB-ZL01, ZB-24GMS02, Atlantic GW003-AS-IN-TE-FC, and
the 13 Green Power definitions (EnOcean PTM 215Z / 215ZE / 216Z, Philips Hue Tap, Legrand
ZLGP14-18 and 600087L, Sunricher SR-ZGP2801K2 / K4 / K-5C, LED-Trading 9133, the PowerTags
A9MEM1570 and EKO01825; the PowerTag's acknowledgement is `Action::GreenPowerResponse`). Left
over because they need a design: local converters keeping state between messages (herdsman's `globalStore`, `Date.now()`), answering a
device's read request (`readResponse`), sending an attribute report (`entity.report`),
handing a changed `meta.message` to a native converter, Write Attributes Structured (Ubisys
`configure_device_setup`: C4 and the other Ubisys devices), `msg.meta.rawData` / the frame's
manufacturer code in script converters together with changing `meta.state` in place (OWON
AC221), and GB2312 text (EasyIoT ZB-TTS01, iconv-lite).

**Small building blocks, 2026-12-11.** Native extends and converters that each unblocked one to
three definitions, with their rhaiport mappings: IKEA `ikeaConfigureRemote`, `smartPlugLedEnable`,
`ikeaDotsClick` and the base module's `addIkeaGenScenesCluster` / `ikeaBilresaDouble` (E1743,
E1841, E1766, E2489, E2490, E22x4, E22xx, E2213); `unbind` only of a binding to the coordinator
(herdsman's `binds.some(..)` check), NO_ENTRY on an unbind counting as done, a bind to a group
number creating the group; SIMON `remapNeutralNonNeutral` (`zcl::set_model_id`, `if_device` with
`power_source` / `type`; S2100-1001/1002/1003); Sunricher `motorControl` and `tz.setModel`
(SR-ZG9081A, SR-ZG9030A-MW, 50208702, smarli. S-ZB-COV1-R251 with `meta.coverPositionTiltDisableReport`);
Tuya `tuyaWeatherForecast` (M8Pro, F3-Pro), `ZWT198_schedule` (Moes ZHT-S03, ZWT198/ZWT100-BH; its
`to` always sends datapoint 109), `thermostatScheduleDayMultiDPWithTransitionCount` (Engo
E25-BATB), `localTemperatureCalibration_256` (Moes ZHT-SR), `waterConsumption` and two inline
converters (TS0601_heat_meter); AduroSmart `dimmerRemote` / `sceneRemote` (81825, 15090054);
Develco `airQuality`, `voc`'s scale and `customPulseTrigger` (AQSZB-110, IOMZB-110). Stelpro's
five remaining thermostats, Profalux MAI-ZTM20C, PushOk POK003 / 009 / 010, ADEO LDSENK07, HOBEIAN
ZG-102ZA and HomeSeer DS150ZB came from the batch tools as they were. Left over: `tuya.combineActions`
waits for the `dp*` extends of C1; Sunricher `configureReadModelID` needs a re-interview action
(a core change); Tuya `TV02FrostProtection` and `GX03ValveState` send datapoints of their own.

**D5. Long tail** (98, XL). 75 vendor files with one to three definitions each, almost all local
converters (sensors 53, switches 21, thermostats 11). Port in chunks of about 20 (one PR each),
ordered by how popular the devices are, or alphabetically by vendor. Any that turn out to need a
building block from phase B wait for it.

## 8. Working a batch

1. Refresh the counts (section 1) and list the batch: `rhaiport classify /tmp/blockers.json --models <batch>`.
2. For a batch marked "design first", propose the design and agree on it before writing code.
3. Build the batch's building block:
   * Natively, following `references/native-code.md`, with its Rhai binding and a test pinned to
     herdsman's source or tests.
   * Its rhaiport mapping, so the translator uses it.
   * Run `rhaiport regen` when rhaiport changed, so scripts generated earlier pick up the change.
4. Port the batch's models:
   * `rhaiport batch` on the list ports what translates. Hand-port the rest following the skill.
   * Every port ends with `rhaiport compare` printing `identical`. If something is left out, mark the
     device 🟡 with a note in `docs/devices.md`; never drop a feature silently.
5. Finish:
   * Run `validate-converters` on `devices`, then `cargo test --workspace`, `cargo fmt --check`
     and `cargo clippy --workspace --all-targets`.
   * Add the new models to `docs/verified.yaml`, regenerate the device table, and update
     README.md's device count.
6. Update the batch's status in [section 3](#3-overview), and any batch whose count changed. When
   a batch splits or a vendor moves, change `rhaiport/commands/classify.py` with it.
