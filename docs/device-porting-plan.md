# Device porting plan

Status: plan (December 2026, herdsman-converters 26.139.0). **4,728 of 4,739** definitions are
ported (99.8 %); **11** are left, in 2 of herdsman's vendor files (1 partly ported, 1 not at
all; 2026-12-27). The batches were sized when 788 were left; the "Left" column of the
[overview](#3-overview) has the current counts. This plan sorts them into batches by what each
needs, with an approximate size per batch. Ports follow the
[migrate-converter](../.claude/skills/migrate-converter/SKILL.md) skill; this document only says
what to port in which order and what has to be built first.

New in 26.139.0 (counted in the batch named):

| Device | Batch | Needs |
| --- | --- | --- |
| Intelbras IFR 7001 | B4 | the lock's encrypted session (key exchange, credential enrollment state machine): done on 2026-12-27, with the `crypto::*` Rhai functions (AES-128-ECB, random bytes) |

Contents:

1. [How the batches are made](#1-how-the-batches-are-made)
2. [Sizes](#2-sizes)
3. [Overview](#3-overview)
4. [Phase A: translator gaps and small converters](#4-phase-a-translator-gaps-and-small-converters)
5. [Phase B: generic building blocks](#5-phase-b-generic-building-blocks)
6. [Phase C: Tuya](#6-phase-c-tuya)
7. [Phase D: vendors](#7-phase-d-vendors)
8. [Working a batch](#8-working-a-batch)
9. [Improving the tools](#9-improving-the-tools)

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
  extends and converters (native in `crates/devices/src/vendors/`), or local converters ported by hand
  to Rhai. They come after phase B, so they can use all the generic building blocks.

Refresh the numbers (each batch's count shrinks as building blocks land) and list a batch's
models:

```bash
export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"
S=.claude/skills/migrate-converter/scripts
rp() { PYTHONPATH=$S python3 -m rhaiport "$@"; }
rp status --out /tmp/status                         # every count of this plan, in seconds
rp classify /tmp/status/blockers.json --models B4   # one batch: model, file, blockers
```

`status` dumps herdsman's definitions, runs `blockers` and `classify`, and a dry `batch` over the
definitions that translate. It prints the ported / total count, each batch's and phase's "Left",
the definitions that translate identically as they are, and the blocker families, libraries
(`bosch`, `tz`) and blockers ranked by how many definitions each blocks, alone and in total.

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

"Sized" is the count when the batch was planned; "Left" is what `rhaiport status` gives on
2026-12-19 (models moved between batches are counted where they are now).

| Batch | What | Sized | Left | Size | Needs | Status |
|---|---|---:|---:|:---:|---|---|
| **A1** | Translator gaps | 44 | 0 | S | | done |
| **A2** | Generic legacy `fz.*` / `tz.*` converters | 22 | 0 | S | | done |
| **A3** | Inline value converters (JS → Rhai closures) | 18 | 0 | S | | 2 done, 16 moved to C4 |
| **B1** | Covers driven by level or on/off | 12 | 0 | S | | done |
| **B2** | Fans | 2 | 0 | S–M | | done (7 with the fans of other batches) |
| **B3** | IAS ACE keypads and alarm panels | 18 | 0 | M | | done |
| **B4** | Door locks (Yale, Kwikset, ...) | 51 | 0 | L, design first | | done (the new Intelbras IFR 7001 on 2026-12-27) |
| **B5** | Mutated modern extends | 5 | 0 | S–M | | done |
| **B6** | Polling (`m.poll`) | 7 | 0 | M | | done |
| **B7** | Exposes computed from options and device | 29 | 0 | M, design first | | done (Busch-Jaeger 6735/6736/6737 on 2026-12-18) |
| **B8** | Custom cluster commands | 0 (unblocks 62) | 0 | L, design first | | done |
| **B9** | `onEvent` handlers | 4 | 0 | S | | 3 done, PSBZS A1 moved to C4 |
| **C1** | Tuya datapoint extends and converters | 41 | 0 | M | A1 | done: 28 ported, 6 moved to C2a, C3, C4 (see its outcome) |
| **C2a** | Legacy Tuya thermostats | 14 | 0 | L | | done |
| **C2b** | Legacy Tuya dimmers and lights | 8 | 0 | M | | done |
| **C2c** | Other legacy Tuya converters | 34 | 0 | L | | done |
| **C3** | Zosung IR blasters | 4 | 0 | M | B8 | done (with ZM6LT1 / ZM7LT3, moved here) |
| **C4** | Tuya, Moes, Hobeian local converters, and A3's inline converters | 23 + 18 | 0 | M | A3 | done (with TS0601_cover_5, ZWT198/ZWT100-BH, moved here from A1) |
| **D1** | Thermostat vendors (Sinope, Slacky, Namron, ...) | 72 | 0 | L | A1 | done |
| **D2a** | IKEA | 13 | 0 | M | B2, B8 | done |
| **D2b** | Philips | 14 | 0 | M | A2 | done |
| **D2c** | Lumi / Aqara | 16 | 0 | L | | done |
| **D2d** | Bosch | 17 | 0 | L | B8 | done |
| **D2e** | Schneider Electric | 23 | 0 | L | B5, B8, B9 | done |
| **D2f** | Sunricher | 19 | 0 | M | D1 (Namron converters) | done |
| **D2g** | Legrand, Develco, Ubisys, OSRAM, AduroSmart, eWeLink | 36 | 0 | L | B6, B8, B9 | done |
| **D3** | Remotes and switches with own protocols (Terncy, Candeo, Heiman, Livolo, ...) | 61 | 6 | L | B8 | partly: Terncy (13), Heiman (12), Candeo (13), Yandex (4), Third Reality (3), Livolo (10) done; Yokis (6) left |
| **D4** | DIY and small makers | 83 | 5 | L | B5, B7 | partly: 78 done (Bituo Technik, ShinaSystem, SmartThings, Centralite, DIYRuZ, Niko, NodOn, PushOk, Imhotep, EasyIoT, Sber, custom_devices_diy, xyzroe, ...); Inovelli (5) left |
| **D5** | Long tail: vendor files with 1 to 3 definitions each | 98 | 0 | XL | | done (Aurora's rotary dimmers, Zemismart's ZM-CSW032-D, ZMS-206US-4, ZMZ609-2, Control4 C4-SR260, Lidl HG06467, MiBoxer FUT089Z, Tuya T000R_ZG, ORVIBO T40W4Z, Siglis zigfred, Meazon, KMPCIL, Plugwise 170-01, Profalux MOT-C1ZxxC/F, Halo HALO / HALO+, LinknLink eMotion Air, DAEWOO WKE502Z, Gledopto GL-SPI-206P, Heiwa HPZERAD-V1, RTI-Tek STHZB, the Linky meter interfaces LiXee ZLinky_TIC, GammaTroniques TICMeter and the new EDF Lab ZIGBEE_ERL among them) |

Totals per phase (the effort is the estimate when the plan was made):

| Phase | Sized | Effort, roughly | Left (2026-12-27) |
|---|---:|---|---:|
| A | 84 | 1 to 1.5 weeks | 0 |
| B | 128 | 7 weeks | 0 |
| C | 124 | 5 to 6 weeks | 0 |
| D | 452 | 14 weeks | 11 |

Phases A to C are done except for the leftovers their outcomes name. What is left needs vendor
code or hand ports; by payoff:

1. **Quick wins**, done 2026-12-19: A2's `tz.occupancy_timeout`, with the Hue motion sensors.
2. **The porting tools** of [section 9](#9-improving-the-tools): most of what is left is hand
   work. Draft scripts, named local extends and `rhaiport status` exist (2026-12-18).
3. **Herdsman's legacy Tuya converters** (C2c done, 2026-12-18).
4. **Shared vendor converters:** Sunricher's (9), Yokis's `yokisCommandsExtend` (6), Sber's
   `sdevicesExtend` (6, done 2026-12-27).
5. The D batches in any order; within D the hand ports go vendor by vendor.

The batches are independent of each other once their "Needs" have landed.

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

Each is a few lines next to its neighbours in `crates/devices/src/converters/`, with an `FZ` / `TZ`
line in rhaiport.

**Left in A1 and A2** (2026-12-18). Nothing: `tz.temperature` and `tz.humidity` came with D1,
`tz.occupancy_timeout` with D2b (2026-12-19; Datek HSE2927E needs it too). Of A1,
the rest is done (2026-12-18): HG08164, L101Z-DLN (configure reads request options such as
`manufacturerOptions` from the constants of the device file), and the new Sensor Unit T1 Z /
TP1 Z, with `override_ha_discovery_payload`, the definition key for herdsman's
`meta.overrideHaDiscoveryPayload` (Home Assistant discovery runs it as zigbee2mqtt does). NEO
NAS-AB06B2, ported without it before, has it now. Bosch (4), Lumi (2), IKEA's air purifier and
Lidl's HG06467 use it too; it is hand work (`classify` counts it as HAND), and the ha-discovery
skill's device comparison runs herdsman's functions to check each port.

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

Left: Busch-Jaeger 6735/6736/6737. Its configure binds endpoint 10 only when it exists, inside
an `if (endpoint18 == null)` block; rhaiport doesn't translate that nested device predicate yet
(a hand port can write it with `if_device`).

**Outcome of B4** (2026-12-10). 44 of the 51 definitions ported, all with exposes and options
identical to zigbee2mqtt's, and their converters checked against herdsman's in
`crates/devices/src/tests/locks.rs`. Added on the way:

* the lock converters (`fz.lock`, the operation / programming events, the pincode and user status
  responses, `fz.lock_programming_event_read_pincode` as a responder, `tz.lock`,
  `tz.pincode_lock`, `tz.lock_userstatus`, the auto relock time and sound volume) and presets
  natively in `crates/devices/src/extends/lock.rs`, `m.lock()`, and the `pin_code_count` meta (also in a
  local `extend(#{..})`); generated definitions get `m.lock` for closuresDoorLock;
* incoming cluster commands decoded from herdsman's table (`zcl::decode_command`, a port of
  `parsePayloadCluster` with its conditions, list lengths and non-values) instead of a hand list.
  This also fixes B3's keypads, whose `arm` and `getPanelStatus` arrived as `raw`;
* Yale's `lockExtend` and four local converters in `crates/devices/definitions/yale/base/local.rhai`; `dump.js`
  names extends a device file defines for itself (`yale.lockExtend`);
* an `extend(#{ from_zigbee, responders })` in `from_zigbee`, for converters that also read.

Left, each a hand port: Datek 0402946 (manufacturer attributes of closuresDoorLock and genBasic,
five setters), two Onesti locks (Nimly, easyCodeTouch_v1: PIN code decoding and their own
attributes), Heimgard HT-SLM-2 (`heimgard.fzLocal` / `tzLocal`), Wyze WLCKG1 (raw frames of
cluster 0xFC00 with a sequence check; scripts keep state between messages since 2026-12-15, so it
is a hand port now) and the new Intelbras IFR 7001 (an encrypted session, see the table at the
top). Done since: Yale ZYA-C4-MOD-S and Onesti NimlyCodePRO; on 2026-12-18 Nimly, easyCodeTouch_v1
(their converters shared with NimlyCodePRO in `onesti_products_as/base/local.rhai`), HT-SLM-2 and
WLCKG1, tested in `crates/devices/src/tests/locks_vendor.rs`. HT-SLM-2's `sound_volume` showed
that the native `m.numeric` / `m.binary` / `m.enumLookup` / `m.text` missed herdsman's
`getAttributeValue` fallback (an attribute given by ID is also looked up under its name in the
cluster, the device's custom clusters included); they have it now. The Intelbras IFR 7001 followed
on 2026-12-27 (`intelbras/ifr_7001.rhai`, the session's AES-128-ECB through `crypto::*`), replayed
against herdsman in `d4e_vendors_go_on_as_with_herdsman`.

Datek 0402946 (2026-12-18) needed reporting as herdsman's `configureReporting(cluster, items,
options)` sends it: `ZclAction::ConfigureReporting` now carries a list of items and a manufacturer
code, sent in one frame (herdsman's `ensureManufacturerCodeIsUniqueAndGet` included) and recorded
with its `manufacturerCode`; `zcl::report` takes a list of items and the request options, and
`device/reporting/configure` its `options.manufacturerCode`. rhaiport translates both forms and
`{ID, type}` records; three generated scripts with multi-record calls (PEHWE20, TH1123ZB-G2,
TH1124ZB-G2) send one frame now. The other definitions that were blocked by a reporting manufacturer
code (Datek MBD-S / CTM_MBD_Dim, Eurotronic, Namron, Sunricher, Samsung, ...) still wait for their
local or vendor converters in their batches.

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
the new converters checked against herdsman's in `crates/devices/src/tests/tuya/{dp_extends,buttons,
thermostat_values}.rs`. Of the 41 counted, 7 were already ported by earlier batches. Added on the way:

* the datapoint extends natively in `crates/devices/src/vendors/tuya/dp_extends.rs` (`tuya::dp_enum_lookup`,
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
  (`crates/devices/definitions/mumubiz/base/local.rhai`);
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
  `siterwell`. Native in `vendors/tuya/legacy/`, next to the legacy cover already ported. Done
  (2026-12-12): the 18 definitions with exposes identical to zigbee2mqtt's. The shared family,
  ETOP, the weekly schedule and the seven single-device families (Saswell, Evanell, Lidl `zs`,
  Moes `moesS`, Woox, X5H, HY) are native in `vendors/tuya/legacy/thermostat/`; herdsman's
  definition meta (`tuyaThermostatPreset`, `tuyaThermostatSystemMode`,
  `tuyaThermostatPresetToSystemMode`, `thermostat.weeklySchedule*`) becomes the converters'
  arguments, a Rhai map. The four from C1 got their value converters (`vendors/tuya/schedule_values.rs`:
  TV02, TRV602Z, TRV603-WZ, the base64 `schedules`, holiday Unix timestamps) and lists with
  length limits. Saswell's white label Nous H1Z replaces the partial hand port `nous/h1z.rhai`.
  Tests: `crates/devices/src/tests/tuya/legacy_thermostats.rs`, `legacy_thermostat_families.rs`,
  `schedule_values.rs`.
* **C2b. Dimmers and lights** (8, M): `tuya_dimmer`, `tuya_dimmer_state` and `tuya_light_wz5`. Done
  (2026-12-12): the 8 definitions (Skydance WZ5 ×5, Fantem ZB006-X, Somgoms ZSTY-SM-1DMZG-US-W,
  Tuya gq8b1uv) with exposes identical to zigbee2mqtt's. The converters are native in
  `vendors/tuya/legacy/light.rs` (with `ZB006X_settings`), checked against herdsman's code in
  `crates/devices/src/tests/tuya/legacy_lights.rs`; `meta.separateWhite` is the definition key
  `separate_white`, and `tuya::send_datapoints` sends several datapoints in one command.
* **C2c. The rest** (34, L): device-specific legacy converters (`ZB003X`, air quality, sirens,
  ...). Port them per device, in Rhai where the converter is self-contained and natively where
  several definitions share it.
  Done (2026-12-18): the 34 definitions, with exposes and options identical to zigbee2mqtt's.
  Most are Rhai (the converters of one device, `legacy: true` on `tuya::send_dp` for legacy.ts's
  `convertDecimalValueTo4ByteHexArray`, which garbles negative and fractional values as
  herdsman does); the converters several definitions share are native: `nous_lcd_temperature_humidity_sensor`
  (Nous E6, SZ-T04) in `vendors/tuya/legacy/sensors.rs`, `ZB003X` (Fantem ZB003-X, Immax 07502L)
  in `vendors/tuya/legacy/zb003x.rs`. GiEX's valve converter is a Rhai base module
  (`crates/devices/definitions/giex/base/local.rhai`). Every converter is checked against
  herdsman's own run on the same messages and `/set` values: `scripts/js/converter-fixture.js`
  writes `crates/devices/src/tests/tuya/fixtures/legacy_c2c.json`, which
  `crates/devices/src/tests/tuya/herdsman_fixtures.rs` replays. Found on the way: Tuya datapoint
  commands lacked herdsman's `disableDefaultResponse`, and GX02 took QT06_2's 10 s minimum.

**C3. Zosung IR blasters** (4, M, needs B8; ZM6LT1 / ZM7LT3 are done, 2026-12-15: their segmented
transfer is a Rhai base module, `crates/devices/definitions/moes/base/meter.rhai`). The IR code transfer
(`zosung_send_ir_code_00` … `05`, `zosung_learn_ir_code`, `zosung_ir_code_to_send`): a multi-step
exchange on a custom cluster, with state between the steps. Done (2026-12-19): UFO-R11, ZG-IR01,
ZS05 and ZS06, with exposes and options identical to zigbee2mqtt's. The transfer is native,
`vendors/zosung/`, checked against herdsman's own messages and, with its waits on a paused clock,
against the core (`crates/zigbee/src/incoming/ir_transfer_tests.rs`). A `/set` waits for the end of
the transfer, and for its turn in herdsman's queue over all devices, with `Action::Retry`, so the
core needed no new action. The Moes meters use its cluster. rhaiport now translates
`withHomeAssistant` of exposes.

**C4. Local converters of Tuya, Moes and Hobeian** (23, M). Hand ports to Rhai. Nine of them also
have inline value converters (the A3 technique). PSBZS A1 (Lidl, from B9) joins them: its watering
timer and schedule slot value converters, and GX03 (from C1): its valve state converter publishes
the timers and sends two datapoints when it first reports. Done (2026-12-19): 30 definitions, with
exposes and options identical to zigbee2mqtt's. Their inline `from` / `to` functions are Rhai
closures, which can now change other state (`tuya::with_state`); what they send or time is a
responder. Shared by several definitions, so native: the power and mode pair of five thermostats
(`vendors/tuya/power_mode.rs`), their weekly schedule text, and the AR331Pro / PO-BOCO-ELEC holiday
and schedule formats. The closures are checked against herdsman's own results
(`tests/tuya/fixtures/inline_c4.spec.json`), the rest in `tests/tuya/inline_ports.rs`. The fixture
also showed that `/set` of a key with an endpoint (`state_l1`) found no converter on any device
whose datapoints come from a table; fixed for the 89 definitions ported before.

## 7. Phase D: vendors

Each batch is one vendor or a group of similar vendors. They need native vendor code in
`crates/devices/src/vendors/<brand>/` and hand ports of local converters. Shared Rhai goes in
`crates/devices/definitions/<brand>/base/`.

**D1. Thermostat vendors** (72, L). Done: Sinope (14), Stelpro (6), Acova (2) and single devices
before; Slacky DIY (14), Namron (7), CTM (5), Owon (5), Lytko (4), Danfoss (3) and Eurotronic (3)
on 2026-12-19.

* The Namron converters (`namron_hvac_user_interface`, `namron_thermostat`,
  `namron_thermostat_child_lock`) are native (`crates/devices/src/vendors/namron.rs`), for Slacky
  DIY and Sunricher too. The other vendors' local converters are Rhai, shared in the brand's
  `base/`.
* Every converter is checked against herdsman's own run
  (`crates/devices/src/tests/fixtures/thermostats.json`). `rhaiport compare` was identical while
  several `/set`s and messages still failed (a missing function, the precedence of `&`, a name
  clash in a closure): write the fixture before calling a hand port done.
* Found on the way, fixed for the devices ported before: `fz.temperature` and `fz.humidity` publish
  the endpoint's name on multi-endpoint devices, the `schedule_with_eco` programming mode, and a
  fraction in a signed integer is dropped as Node does instead of failing the `/set`.

**D2. Major brands** (138 in total, 7 batches). Each brand has native vendor code already; these
batches extend it.

* **D2a. IKEA** (13, M), done 2026-12-19. The remotes' clicks and the motion sensor are Rhai
  (`crates/devices/definitions/ikea/base/`), the STYRBAR's binds by firmware and the answer to the
  E1524's read of `appVersion` native (`crates/devices/src/vendors/ikea.rs`).
* **D2b. Philips** (14, M), done 2026-12-19. The buttons, wall switch modules and motion sensors
  share `crates/devices/definitions/philips/base/`. Both are checked against herdsman's own run
  (`fixtures/hue_ikea.json`).
* **D2c. Lumi / Aqara** (16, L), done 2026-12-19. The curtain motors, the cube, the E1 and W500
  thermostats, the presence sensors FP1, FP300 and FP310, the pet feeder, the toilet and the shutter
  switch are Rhai, with the shared parts in `crates/devices/definitions/aqara/base/`. Native
  (`crates/devices/src/vendors/lumi/`) are the W600 (weekly schedule as an OTA image, external
  sensor), the W100 (two thermostat protocols, restored after a rejoin), the FP400 (zones, areas,
  reporting per zone) and the bathroom heater. New for every vendor: `deviceOptionsChanged` and
  `deviceNetworkAddressChanged` hooks, Write Attributes Undivided, default responses with an error
  to frames that can't be parsed. The converters are checked against herdsman's own run
  (`fixtures/aqara.json`), what goes on over several messages with `fixtures/aqara_steps.json`.
* **D2d. Bosch** (17, L), done 2026-12-19. The vendor extends are Rhai, shared in
  `crates/devices/definitions/bosch/base/`; native (`crates/devices/src/vendors/bosch/`) are
  `handleRenamedCustomCluster`, `handleZclVersionReadRequest` and the radiator thermostat's weekly
  schedule, which waits for answers, retries and reads back. New for every vendor: exposes that
  depend on cached attributes or `device.meta`, command broadcasts, commands whose answer a
  continuation gets, actions queued per device (`Action::Serialized`). The converters are checked
  against herdsman's own run (`fixtures/bosch.json`), the exposes by device mode and the Home
  Assistant payloads with `fixtures/bosch_devices.json`.
* **D2e. Schneider Electric** (23, L), done 2026-12-19. All Rhai, the Wiser thermostats' shared
  parts in `crates/devices/definitions/schneider_electric/base/thermostat.rhai`: the CCTFR6400's
  boost (applied, restored when it ends, kept over a restart), the radiator valve's queue (a `/set`
  waits until the valve reports). New for every vendor: a device's reads answered from its cached
  attributes, from the coordinator endpoint it expects (`CachedReads`), binds to another
  coordinator endpoint (Z-Stack only, the others don't register endpoint 11), factory bindings
  recorded in the database. What goes on over several messages is checked against herdsman's own
  run (`fixtures/schneider_steps.json`).
* **D2f. Sunricher** (19, M), done 2026-12-24. All Rhai, shared in
  `crates/devices/definitions/sunricher/base/` (`local`: the Pro panels, `indicatorLight`,
  `configureReadModelID`; `thermostat`: SR-ZG9093TRV's extends). The core gained what herdsman's
  device code calls: `Action::Interview` (`device.interview()`, without zigbee2mqtt's events;
  `zcl::interview()`) and `Action::Retry` options (a growing pause, a warning per failure and an
  error at the end; `zcl::retry`). Checked against herdsman's own run
  (`fixtures/sunricher.json`).
* **D2g. Legrand, Develco, Ubisys, OSRAM, AduroSmart, eWeLink** (36, L, needs B6, B8 and B9):
  done 2026-12-24, in Rhai. Develco's LED, TX power and AC extends and the
  ZHEMI101 meter configuration (`develco/base/local.rhai`, `zhemi101.rhai`), Legrand's shutter
  converters (`legrand/base/shutter.rhai`), eWeLink's curtain motor protocols (Dooya, Raex, AK;
  `ewelink/base/motor.rhai`), AduroSmart's dimmer settings and accelerometer
  (`adurosmart/base/local.rhai`), OSRAM's DALI dimmers and PBC. New for scripts:
  `zcl::on_first_endpoint_with` (herdsman's loop over `device.endpoints` that stops at the first
  with a cluster). Checked against herdsman's own run (`fixtures/d2g.json`, `d2g_steps.json`);
  for the latter the fixture tool now gives a device its endpoints when a fingerprint lists them,
  takes a `sw_build_id`, and sends a `/set` to the definition's `default` endpoint, as zigbee2mqtt
  does. Ubisys (9: S1, S1-R, S2, D1, C4, H1, H10, J1, LD6; `ubisys/base/local.rhai`) with the
  new ZCL Write Attributes Structured (foundation command 0x0f, `zcl::write_structured`) for the
  input configuration and the LD6's ballast and output settings, `semver_valid` /
  `semver_compare` for the firmware check, and `e::expose_endpoints`; checked against
  herdsman's own run (`ubisys_steps.json`).

**D3. Remotes and switches with own protocols** (61, L, needs B8; 6 left). Terncy (13),
Heiman (12), Candeo, Yandex, Third Reality and Livolo are done. Left: Yokis (6)
(`yokis.yokisCommandsExtend.*`), which builds on about 2000 lines of extends of its own.

* **Livolo, done** (2026-12-27): the 10 TI0001 definitions in Rhai, their converters in
  `livolo/base/local.rhai`, exposes identical to zigbee2mqtt's. Livolo's frames needed:
  * herdsman's frame options on `zcl::write` / `command` / `write_structured`: `tsn`,
    `reserved_bits` and `direction`, plus `write_undiv`;
  * data types herdsman doesn't define (1, 2, 4, 136), and `undefined` (`()`), written as the
    value's bytes;
  * a structured record without a selector;
  * `zcl::read_response` (herdsman `readResponse`, the answer that keeps a device in the
    network).

  In the core, a frame of the reserved frame type 2 and a read whose attribute list has an odd
  length are `raw` messages, as herdsman can't parse them. Checked against herdsman's own run
  (`fixtures/d4f_steps.json`). The recorder now routes a key with an endpoint name as
  zigbee2mqtt does (`state_bottom_left` is `bottom_left`'s, not `left`'s).

* **Candeo, Yandex and Third Reality, done** (2026-12-25), in Rhai: Candeo's switch type and
  minimum brightness, the rotary dimmer pro's knob and the fused spur's child lock
  (`candeo/base/local.rhai`), Yandex's `reinterview()` (`yandex/base/local.rhai`; until a
  configure after a restart it binds to group 1, as herdsman's closure variable does), Third
  Reality's scale and its soil moisture and filter sensors with conditional exposes. New:
  `zcl::remove_endpoint` (herdsman `device.endpoints.splice`), `zcl::bind(.., #{ target_group })`
  and `zcl::log_error`. The meters' configure now fails as herdsman's does when the device
  doesn't answer a divisor or multiplier (herdsman asserts them even for a forced change).
  Checked against herdsman's own run (`fixtures/d3_steps.json`); the recorder routes a `/set` of
  a key with an endpoint name and records `device.interview()` and removed endpoints.

* **Terncy, done** (2026-12-11): the 13 definitions, exposes identical to zigbee2mqtt's. Rhai
  in `crates/devices/definitions/terncy/` with a base module (the AduroSmart and dimmer custom clusters with their
  commands, the raw click / motion converters, the switch and DIM003 settings). Two generic
  additions: the `src_endpoint` request option (herdsman `srcEndpoint`, the LED feedback write
  from endpoint 110), and native extends callable from script converters and responders
  (`fz::occupancy_with_timeout().convert(..)` / `.respond(..)`, for `terncy_raw`).
* Terncy, Yokis and Heiman send custom cluster commands.
* Candeo has rotary remotes on a manufacturer cluster.

**D4. DIY and small makers** (83, L). Custom devices DIY (10), Bituo Technik (7), EasyIoT (7),
Shinasystem (7), Nodon (6), Sber (6), SmartThings (6), Diyruz (5), Inovelli (5), Pushok (5),
Niko (4), Centralite (4), and four more.

* Mostly self-contained local converters, ported by hand to Rhai. Low risk per device, but each
  is its own work.
* Bituo Technik needs the A1 mappings. Nodon and Sber need B5.
* Done 2026-12-25: the rest of ShinaSystem (CSM-300ZB, CSM-300ZB_V2, PMM-300Z2, FAM-300Z),
  SmartThings (3321-S, F-MLT-US-2, IM6001-MPP01, 3310-S), Centralite (4256050-ZHAC,
  4257050-ZHAC, 3310-G) and DIYRuZ (FreePad, FreePad_LeTV_8, Geiger, AirSense, Zintercom).
  Done 2026-12-27: PushOk POK018 / POK020, ELECRAM Ramses_esp32c6, Imhotep BRI4P / E-Ctrl, NodOn
  SIN-4-1-20 / SIN-4-1-21 / SIN-4-2-20 (the wired input's self-bind follows an option:
  `zcl::unbind_if_bound` with a target), IRB-4-1-00 (`thermostat` with `fan_mode` and
  `ac_louver_position`), SEM-4-3-20 (`with_labels`), TRV-4-1-00, Niko 552-721X1 / 552-721X2,
  MakeDIY MD-GATE-ZB1 and ACW02-ZB; checked against herdsman's own run (`d4b_steps.json`).
  Then the generic `ptvo.switch` (endpoints and exposes from the configuration text configure
  reads; `calibrate_and_precision_round_options`) and AirWick_nRF52840 (`zcl::retry` for its
  retries, a throttled clock sync) and EasyIoT ZB-TTS01 (`buffer::from_gb2312`, with
  `encoding_rs`); `d4c_steps.json`.
  Then Sber's SBDV-00196, 00197, 00199, 00200, 00202 and 00205 (`sdevicesExtend` and the legacy
  `sdevices` converters in `sber/base/`; the two-button switches pick switch or cover exposes from
  the `device.meta` their configure sets); `d4d_steps.json`.
  Left: Inovelli (5, `inovelli.m.*`).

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
over because they needed a design: local converters keeping state between messages (herdsman's
`globalStore`, `Date.now()`: done 2026-12-15, `store_get` / `store_put` / `store_clear`,
`date_now()`, `on_event` closures, `zcl::command_response`; Salus iT600 and Sygonix SY-6872860
use them, and the batch of 2026-12-15 with `date_iso` and `zcl::publish_before`: EchoStar
SAGE206612, FireAngel ZBCO-AE-10X-EUR, Securifi B01M7Y8BP9, Müller Licht MLI-404011/MLI-404049,
ShinaSystem DMS-300ZB, Candeo C-RFZB-HUB and C-ZB-SR5BR, Leedarson 6ARCZABZH, EGLO 99099, Bosch
8750001213, Heiman HS1IRC and HS2IRC; then, with `zcl::computed`, writes of several attributes,
reportings with the attribute's type, `date_local_iso` and `.with_homeassistant`:
Ensystec-Leak-Protect-Zigbee, Onesti NimlyCodePRO, Bosch BHI-US, Namron 4512793 and 4566702, Moes
ZM6LT1 / ZM7LT3 (the Zosung segments reassembled in the store), Heiman HS2AQ-EM / HS2AQ-EF-3.0,
Tuya PJ-1203A, Futurehome Charge. Schneider CCTFR6400 still needs writes to the attribute cache
(`saveClusterAttributeKeyValue`), answers to the device's reads from that cache, and the
`deviceOptionsChanged` / `stop` events), answering a
device's read request (`readResponse`), sending an attribute report (`entity.report`),
handing a changed `meta.message` to a native converter, `msg.meta.rawData` / the frame's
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
waits for the `dp*` extends of C1 (Sunricher's `configureReadModelID` is done with D2f); Tuya `TV02FrostProtection` and `GX03ValveState` send datapoints of their own.

**D5. Long tail** (98, XL). 75 vendor files with one to three definitions each, almost all local
converters (sensors 53, switches 21, thermostats 11). Port in chunks of about 20 (one PR each),
ordered by how popular the devices are, or alphabetically by vendor. Any that turn out to need a
building block from phase B wait for it.

## 8. Working a batch

1. Refresh the counts (`rhaiport status --out /tmp/status`, section 1) and list the batch:
   `rhaiport classify /tmp/status/blockers.json --models <batch>`.
2. For a batch marked "design first", propose the design and agree on it before writing code.
3. Build the batch's building block:
   * Natively, following `references/native-code.md`, with its Rhai binding and a test pinned to
     herdsman's source or tests.
   * Its rhaiport mapping, so the translator uses it.
   * Run `rhaiport regen` when rhaiport changed, so scripts generated earlier pick up the change.
4. Port the batch's models:
   * `rhaiport batch` on the list ports what translates. Hand-port the rest following the skill,
     starting from `rhaiport draft` (section 9).
   * Every port ends with `rhaiport compare` printing `identical`. If something is left out, mark the
     device 🟡 in `docs/verified.yaml` with a note in `docs/devices/notes/<page name>.md`; never
     drop a feature silently.
5. Finish:
   * Run `zigbee2mqtt-rs validate` on `crates/devices/definitions`, then `cargo nextest run --workspace`, `cargo fmt --check`
     and `cargo clippy --workspace --all-targets`.
   * Add the new models to `docs/verified.yaml` (the device pages, the device counts of the site
     and the README's badge are generated from the definitions).
6. Update the batch's status in [section 3](#3-overview), and any batch whose count changed. When
   a batch splits or a vendor moves, change `rhaiport/commands/classify.py` with it.

## 9. Improving the tools

What is left is mostly hand work: 150 of the 363 definitions (2026-12-18, before A1's last ports) have local converters, 13 have an
extend that is an object literal (`UNKNOWN`), and 54 are blocked by nothing but local converters and
inline value functions. `emit` writes a script only when everything translates; a hand port
starts from a draft instead:

1. **Draft scripts, done** (2026-12-18). `rhaiport draft MODEL... --out DIR` translates what
   translates and leaves each part that doesn't (a converter, an extend, an expose, a datapoint
   row, a meta key, a top-level configure statement, an `onEvent`) as a marked gap,
   `// TODO(port): <reason>` with herdsman's source of it, in its place. The drafts are valid
   Rhai, so `validate` checks them and `rhaiport compare MODEL --dir DIR` lists what the gaps
   still change. All 363 definitions left draft, with 2,270 gaps (4 in the median draft); one,
   Hobeian ZG-204Z, doesn't load (its converter matches a translation of Tuya's base module).

2. **Named local extends, done** (2026-12-18). The dump names each function a device file calls
   in an `extend: [..]` list `<file>.<function>` with its source (`control4.sr260`,
   `livolo.mLocal.poll`, `yandex.reinterview`), each extend of a call that returns several with
   its index (`part`), and the extends of vendor objects like `inovelli.m.*`. What an extend that
   is an object literal adds (converters, exposes, configure, onEvent, meta) is recorded, so drafts
   show it. In the whole dump, `UNKNOWN` extends dropped from 313 to 49; among the definitions left,
   138 extends got a name, and those with an `UNKNOWN` extend went from 63 to 13, in 10 files
   (EDF Lab's ZIGBEE_ERL keeps 8: its `text()` extends are built in an `Array.from` callback).
   Nothing that translated before changed.

3. **One status command, done** (2026-12-18). `rhaiport status` dumps, lists the blockers,
   classifies and runs a dry batch in one step (3 seconds), printing the overview's "Left"
   column, the definitions that translate identically as they are (HG08164), and the blocker
   families, libraries and blockers ranked by the definitions each blocks, alone and in total
   (Herdsman's legacy Tuya converters alone block 34, Bosch's 14, Sunricher's 9). Section 1 shows
   how to run it.
