---
name: migrate-converter
description: Port a zigbee-herdsman-converters (zigbee2mqtt) TypeScript device definition to a zigbee2mqtt-rs Rhai script in crates/devices/definitions/, and check that its exposes / options are identical to zigbee2mqtt's; or add a definition for a device zigbee2mqtt doesn't have, from a zigbee2mqtt external converter (.js) or from the device's messages. Use this whenever the user wants to add support for a Zigbee device to zigbee2mqtt-rs, port, migrate or convert a converter / definition from herdsman-converters or an external converter, names a device model or zigbee2mqtt.io device page to support, or asks why a device shows as unsupported, even if they don't say "Rhai" or "converter".
---

# Add a device definition in Rhai

zigbee2mqtt-rs reimplements zigbee2mqtt. Every supported device is a Rhai script in `crates/devices/definitions/`
that mirrors its zigbee-herdsman-converters definition. The frontend, Home Assistant discovery and
MQTT clients consume the definition's exposes and states. A port is correct when the device
behaves exactly as under zigbee2mqtt. Concretely, three things must hold:

1. `bridge/devices` publishes the same model / vendor / description / exposes / options.
2. The same Zigbee messages produce the same state payloads.
3. The same `/set` payloads produce the same Zigbee frames.

**Is the device in herdsman-converters at all?** Check that first (step 1; also search its
`dist/devices/` for the modelID and the manufacturer name):

* **It is:** port it, as described below.
* **It isn't**, whether somebody has a zigbee2mqtt external converter (a `.js` / `.ts` file) for it,
  ZHA has a quirk for it, or there is only the device and its messages: read
  `references/own-definitions.md`. It says which of the steps below change, and what replaces the
  comparison with herdsman. The `zha-quirks` skill tells whether ZHA has the device (`lookup`) and
  what ZHA does differently from a port (`compare`).

This skill covers that end to end. The version emulated is zigbee2mqtt 2.14.4 with
zigbee-herdsman-converters **26.139.0**, so port from that version, not from master.

Read `references/rhai-api.md` before writing the script. It maps herdsman constructs to the Rhai
API and lists what scripts can't do yet. Read `references/native-code.md` before writing any Rust:
it says where native code goes and how it must be shaped.

## 1. Find the definition and the ground truth

```bash
export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"   # installs herdsman-converters 26.139.0 once (npm)
S=.claude/skills/migrate-converter/scripts
rp() { PYTHONPATH=$S python3 -m rhaiport "$@"; }   # the Python tools (scripts/rhaiport/README.md)
node $S/js/hc-definition.js <MODEL>
```

`<MODEL>` is the zigbee2mqtt model (as on zigbee2mqtt.io/devices/), or a white label model.
The `js/` helpers that take options (`hc-definition.js`, `coverage.js`, `exposes-variants.js`)
check their command line strictly: an unknown option or a missing value prints the usage and
exits with code 2, so a typo never runs with defaults. The output gives:

* `source_file` / `source_url`: the TypeScript source. Read the definition there (the URL is
  pinned to 26.139.0). The compiled JS is also in `$NODE_PATH/zigbee-herdsman-converters/dist/devices/`.
* `white_label_of`: the model is a white label of another definition (see the "White labels" note
  below).
* `exposes` / `options`: exactly what zigbee2mqtt publishes. This is what the port must reproduce.
* `from_zigbee_clusters`, `to_zigbee_keys`, `meta`, `ota`, `exposes_are_dynamic`: a checklist of
  what the definition does.

If the user gives a modelID / manufacturer name rather than a model, find the model with
`grep -rn '"<modelID>"' $NODE_PATH/zigbee-herdsman-converters/dist/devices/` first.

Also read the converters the definition uses, not just the definition. That means legacy
`fz.*` / `tz.*` in `src/converters/`, vendor helpers in `src/lib/` (`tuya.ts`, `lumi.ts`,
`sonoff.ts`, ...), and modern extends in `src/lib/modernExtend.ts`. The behaviour lives there:
value transforms, rounding, lookups, option handling.

## 2. Check the device isn't already there

`grep -rln '<modelID or model>' crates/devices/definitions/` (look in the brand's folder first). A definition can already match through a
fingerprint or a white label. Extending an existing script, or adding a `white_label` entry,
beats a near-duplicate.

## 3. Write `crates/devices/definitions/<brand>/<model>.rhai`

There is one folder per brand and one file per device. Both names are lower case, with
characters other than letters and digits replaced by `_`: `crates/devices/definitions/sonoff/snzb_02ld.rhai`,
`crates/devices/definitions/aqara/mccgq11lm.rhai`, `crates/devices/definitions/tuya/ts0205_smoke_2.rhai`. A brand folder drops accents
and has no repeated or trailing `_` (`Nobé` → `nobe`, `SMaBiT (Bitron Video)` →
`smabit_bitron_video`).

* The brand folder is the definition's `vendor` (`SONOFF` → `sonoff`, `Aqara` → `aqara`).
  Vendors spelled differently across herdsman definitions share one folder: run `ls crates/devices/definitions/`
  and use the existing folder of the brand rather than creating a second one. Known aliases:
  `Aurora` → `aurora_lighting`, `ROBB smarrt` → `robb`, `Third Reality, Inc` → `third_reality`.
  Create a folder only for a brand that has none.
* A white label ported as its own script goes under the white label's vendor
  (`crates/devices/definitions/lidl/hg08007.rhai`).
* Code shared by several scripts of a brand (a `fzLocal` / `tzLocal` converter more than one
  definition uses) goes into a base module, `crates/devices/definitions/<brand>/base/<name>.rhai`, imported with
  `import "<name>";` (`references/rhai-api.md`, "Shared code of a vendor"). Look in the brand's
  `base/` folder before writing a local converter.

`build.rs` bundles every script below `crates/devices/definitions/` into the binary, so nothing needs registering.

Start with a header comment naming the herdsman source and anything notable. Look at two or three
existing scripts first and keep the same style:

```rhai
// SONOFF SNZB-02LD — Waterproof (IP65) sensor with screen and probe temperature detection
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
```

Start from a draft. It writes the script with everything the translator knows (fingerprints,
exposes, options, known converters, extends, configure) and marks each part it doesn't know with
`// TODO(port): <reason>` and herdsman's source of it, in its place:

```bash
DUMP_FILES=all node $S/js/dump.js > <scratchpad>/defs.json     # once per session
rp draft <MODEL> --out <scratchpad>/draft --defs <scratchpad>/defs.json
```

Port the marked parts, check with `rp compare <MODEL> --dir <scratchpad>/draft`, then remove the
marks and the header and move the script to `crates/devices/definitions/<brand>/`.

Translate piece by piece, preferring native building blocks. Native building blocks run as Rust,
already match herdsman, and are tested.

* Modern extends (`m.onOff`, `m.battery`, `m.binary`, `m.numeric`, `m.enumLookup`,
  `m.deviceAddCustomCluster`, `tuya.modernExtend.tuyaBase`, ...) → the native extends in the
  reference.
* Legacy `fz.*` / `tz.*` with a native equivalent → `fz::*` / `tz::*`.
* Everything else → script converters (`#{ cluster, types, convert: |msg, meta| ... }` and
  `#{ key, convert_set, convert_get }`). Port the logic faithfully, including herdsman quirks and
  comments explaining them, and only the branches this device can hit. Keep data in plain
  functions (see `crates/devices/definitions/giex/qt06_2.rhai` for Tuya datapoints, `crates/devices/definitions/aqara/sp_euc01.rhai`
  for Lumi attributes).
* `configure` → `zcl::bind/report/read/write` actions in the same order, with herdsman's
  reporting values; its `reporting.*` helpers are `reporting::*` (`reporting::battery_voltage(#{
  endpoint: 1 })`).
* `exposes` → `e::*` presets, or `e::numeric/binary/enum_/text` + `with_*`, in herdsman's order.
  The order matters: the frontend and comparisons depend on it.

If the definition needs something scripts can't express (reference section 7: dynamic exposes,
multi-endpoint, onEvent, custom commands, climate / cover, ...), stop and tell the user what is
missing and what it would take. Don't ship a port that silently drops features. Adding a native
building block in Rust is fine when the user agrees or asked for full support, and it pays off
when several devices need it. Follow `references/native-code.md` strictly. The rules that past
ports broke:

* Vendor code goes to `vendors/<brand>.rs`, which becomes a directory `vendors/<brand>/` with one
  file per feature once it grows (~500 lines). Never add `vendors/<brand>_<feature>.rs`.
* Reuse the shared helpers (`converters::{read, write, command, fz, ...}`, `devices::number`,
  `util`, `zcl::Reader`, `ZclMessage::frame()`); don't re-implement them per vendor.
* Per-device state goes to `meta.store`, delays to `Action::Timer`. No statics, no new
  `Zigbee` / `App` fields, no `tokio::spawn` in converters.
* Generic code (`crates/zigbee`, `crates/protocol`, `Action` variants) never depends on `vendors/`.
* Functions under ~80 lines, files under ~500 lines; every `#[expect]` has a `reason`.

**What is left to port:** `scripts/js/coverage.js` (needs the same `NODE_PATH`) counts the
definitions that have a script in `crates/devices/definitions/` (matched by model) and lists the vendor files with the
biggest gaps; `--vendor <file>` lists one file's missing definitions with their zigbee models,
`--missing` / `--json` all of them. `--check` fails when the `origin` of a definition in
`docs/verified.yaml` is missing, says `zigbee2mqtt` for a model herdsman doesn't have or doesn't for one
it has, or when herdsman has added a device marked as not zigbee2mqtt's; and when a script's
device IDs marked "from ZHA" (the zha-quirks skill) and `zha` in its origin don't go together, or
herdsman has such an ID by now; and when a zigbee model we chose (of a definition zigbee2mqtt
doesn't have, or from ZHA) is only common words or a short number, which other makers' devices
report too: run it after adding a definition, and when the herdsman version
changes. The device numbers of the documentation site
and of the README's badge are counted by `ci/docs-data.sh devices` (`--snapshot`, herdsman's models,
against the bundled definitions): nothing to update by hand. What to port
next, in which batch and what each batch must build first, is planned in
`docs/device-porting-plan.md`; `rp status` refreshes its counts (what is left per batch, what
translates as it is, the blockers ranked by the definitions they block).

**Many definitions at once (any vendor):** `scripts/js/dump.js` dumps herdsman's definitions and
`rp emit` (the `scripts/rhaiport` package) translates the ones built from known extends /
converters / configure statements to Rhai, skipping (with the reason) what it can't translate.
`rp batch` runs the whole pipeline over a list of models (e.g. `coverage.js --missing`): emit,
validate, compare, and copy only the `identical` scripts into `crates/devices/definitions/`. Read
`scripts/rhaiport/README.md` before a batch. When a missing building block blocks many
definitions, add it natively (a typed vendor extend, not shared Rhai code) plus its mapping in
rhaiport, then rerun the batch. After rhaiport changes, `rp regen` regenerates the scripts it
wrote before: it replaces those nobody edited and lists the changes to hand-edited ones for
review.

**White labels:** for a white label with a fingerprint (`tuya.whitelabel(...)`, `whiteLabel:
[{..., fingerprint}]`), either add a `white_label` entry to the base definition's script (when
that script exists), or write a script for the white label alone: its model / vendor /
description, plus a fingerprint built from the base modelID and the white label's manufacturer
names. `crates/devices/definitions/lidl/hg08007.rhai` and `crates/devices/definitions/nous/dz.rhai` are examples.

## 4. Verify against zigbee2mqtt

First check that the script loads at all. It's quicker than `rhaiport compare`, and it gives the Rhai
error with line and position:

```bash
cargo run -q -- validate crates/devices/definitions/<brand>/<model>.rhai   # or a directory, recursively
```

It loads each script the way the server does. It fails a script when:

* the script doesn't compile or fails while running;
* it registers no device;
* a model, vendor or description is empty;
* a definition has neither `zigbee_model` nor `fingerprint`, so nothing can match it;
* building the exposes fails for herdsman's dummy device.

It also warns when a model is defined twice: only the first definition ever matches. Exit code 0
means every script passed, 1 means a script failed, and 2 means a bad path or argument. Run it on
`devices` once more after a batch of ports. It only proves the script is well formed, not that
it's right; that's what `rhaiport compare` and the tests below are for.

```bash
rp compare <MODEL>      # needs NODE_PATH and rp from step 1
```

This loads the Rhai script through the real registry (`zigbee2mqtt-rs print-definition`) and diffs
against herdsman-converters:

* model / vendor / description / ota / exposes / options, as `bridge/devices` publishes them;
* the custom clusters, as `bridge/definitions` publishes them (herdsman's side runs the
  definition's `onEvent` start hooks, so a `deviceAddCustomCluster` attribute or command
  parameter with a different `type`, `write`, `max`, … shows up);
* the zigbee models and white labels (model, vendor, description) the definition matches;
* the `(cluster, message type)` pairs its fromZigbee converters take (`fz.ignore_*` and other
  converters that do nothing are left out), and the keys of its toZigbee converters.

The last ones catch a converter that was left out while the exposes still match: a battery that
never updates, a `/set` key with nothing behind it. Configure (binds, reporting) is not compared:
check it against the source by hand.

Iterate until it prints `identical`. Every reported difference is something the frontend, Home
Assistant or the device's behaviour would show differently. If a difference is intended (e.g. a newer herdsman fix that was
deliberately kept), say so in the script's header comment and in your summary.

`--model-id` / `--manufacturer` / `--app-version` / `--sw-build-id` pick the device to match when the defaults (first
zigbee model / fingerprint) aren't the one you ported. `--dir <path>` compares a script outside `crates/devices/definitions/`.
Definitions with `exposes_are_dynamic` are compared for a device without endpoints (and without
firmware unless `--sw-build-id` gives one to both sides); `--dummy` compares zigbee2mqtt's dummy
device instead, and `--exposes-only` compares only exposes and options (another device of the
definition, whose manufacturer may be a white label's). Check what depends on the endpoints by
reasoning and with a test on a device with endpoints; `rhaiport compare` never resolves endpoint names. A definition matching only by fingerprint
endpoints is looked up by its model. When its fingerprint needs more than the compared device has
(a device type, endpoints, dateCode, manufacturerID, ..) and another definition with the same
model ID matches instead, `rhaiport compare` compares its script on its own. A fingerprint's
applicationVersion is passed to the device.

To see what a script publishes without herdsman, run the binary directly. It prints one JSON line
per model ID: the matched definition's `bridge/devices` payload, or an error.

```bash
cargo run -q -- print-definition <modelID>... [--manufacturer NAME] [--app-version N] [--sw-build-id ID] [--model MODEL] [--devices DIR] [--dummy]
```

The script index is cached in the temporary directory (per definitions directory): a run
evaluates only the scripts changed since the last one, and a rebuilt binary indexes them all again
(spread over the cores, under a second). `--batch [--devices DIR]` loads them once,
then reads one request per stdin line: a JSON array of the arguments above. `node
$S/js/hc-definition.js --batch` does the same for herdsman's side. `rhaiport compare` / `cmp` keep
one process of each per run, so comparing hundreds of models takes seconds.

Matching exposes don't prove the converters right. Add a test to `crates/devices/src/tests/<brand>.rs`
(or `tests/<brand>/<area>.rs` for brands with a test directory, like `tests/sonoff/`) next to
the existing device tests (`snzb02ld_custom_cluster_numeric_and_enum`, `qt06_2_tuya_datapoints`,
`zbmini_on_with_timed_off`, ...). Feed `msg(cluster, type, data)` through `convert(...)` and assert
the state, and run `/set` values through `set_with(...)` and assert the actions. Take the expected
values from the herdsman source (its tests in `test/` help when they exist), not from your own
output.

For converters with many branches (legacy Tuya converters especially), let herdsman produce the
expected values: `node $S/js/converter-fixture.js <spec.json> --out <fixture.json>` runs
herdsman's own fromZigbee converters on the spec's messages (Tuya datapoints as `dps: [[dp,
datatype, bytes]]`, or `cluster` / `type` / `data`) and its toZigbee converters on its `/set`
values (`key`, `value`, `state`, `options`), recording the state, the commands sent or the error.
`crates/devices/src/tests/herdsman_fixtures.rs` replays such fixtures
(its header says what each `fixtures/<name>.spec.json` covers); add cases there, regenerate, and run it.
A device whose behaviour goes on over several messages (events, options, polls, requests that
fail, `device.meta`) gets `steps` instead, replayed by `tests/herdsman_steps.rs`: they also record
what `configure` sends (the header of `converter-fixture.js` lists them). A received message gets a
transaction number of its own, counted over the run, and its state is post-processed as
zigbee2mqtt does (each expose's precision); cached attributes an exposes function or configure
reads are an endpoint's `attributes` in the spec (a read's answer doesn't go into the cache).
As in zigbee2mqtt, what a converter changes in `meta.state` is published with the message, a
converter without `key` (`tuya.tz.datapoints`) takes any `/set` key, and a poll started at
`start` is a `poll` step, not a `timer`. The replay's clock stands still at the recorder's
(`freeze_clock`), so times compare to the millisecond.

Then run:

```bash
cargo run -q -- validate crates/devices/definitions   # every script loads, no duplicate models
cargo nextest run -p zigbee2mqtt-rs-devices --lib   # all definitions load, bundling test, your new test
cargo fmt --check
cargo clippy --all-targets   # must report 0 warnings
```

If you wrote Rust, review it against section 9 of `references/native-code.md` before finishing.

## 5. Finish

* Add the device to `docs/verified.yaml` (the hand-curated columns of the documentation site's
  device list and pages, by model). Everything else on the site comes from the definitions
  (`zigbee2mqtt-rs print-definition --site`, run by the release, ci/docs-data.sh); `cargo nextest run --workspace` fails when a
  definition has no entry in `verified.yaml`.
  ```yaml
  "SNZB-02LD": {date: 2026-11-27, origin: zigbee2mqtt}                          # ✅, not verified on hardware
  "H1Z": {date: 2026-11-30, state: "🟡", origin: zigbee2mqtt}                   # something is left out
  "DZ": {date: 2026-11-27, verified: "paired (Dongle-E)", origin: zigbee2mqtt}  # the user tested it
  ```
  * `date`: today.
  * `state`: omit it (✅) when `rhaiport compare` prints `identical` and every converter is ported; `🟡`
    when something is left out. Explain any 🟡, and any deliberate difference from zigbee2mqtt, in `docs/devices/notes/<page name>.md` (shown on the device's page; the page name is the model with characters other than letters, digits, `-`, `_` and `.` replaced by `_`).
  * `origin`: where the definition comes from, on every entry. `zigbee2mqtt` for a port of
    herdsman's definition; `[zigbee2mqtt, zha]` when the script also matches device IDs that
    only ZHA's quirks list (the zha-quirks skill); `zha` or a text for a device zigbee2mqtt doesn't
    have (`references/own-definitions.md`).
  * `verified`: omit it (`no`) unless the user tested it on hardware.

* Summarize for the user:
  * what was ported natively and what in Rhai, and where new Rust files went;
  * the compare result;
  * the tests added;
  * anything left out or untested on hardware.

  Ported devices are untested on real hardware unless the user says otherwise, so say so.
* Don't commit unless asked.
