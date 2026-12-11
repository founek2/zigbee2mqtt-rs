---
name: migrate-converter
description: Port a zigbee-herdsman-converters (zigbee2mqtt) TypeScript device definition to a zigbee2mqtt-rs Rhai script in devices/, and check that its exposes / options are identical to zigbee2mqtt's. Use this whenever the user wants to add support for a Zigbee device to zigbee2mqtt-rs, port, migrate or convert a converter / definition from herdsman-converters, names a device model or zigbee2mqtt.io device page to support, or asks why a device shows as unsupported, even if they don't say "Rhai" or "converter".
---

# Port a herdsman-converters definition to Rhai

zigbee2mqtt-rs reimplements zigbee2mqtt. Every supported device is a Rhai script in `devices/`
that mirrors its zigbee-herdsman-converters definition. The frontend, Home Assistant discovery and
MQTT clients consume the definition's exposes and states. A port is correct when the device
behaves exactly as under zigbee2mqtt. Concretely, three things must hold:

1. `bridge/devices` publishes the same model / vendor / description / exposes / options.
2. The same Zigbee messages produce the same state payloads.
3. The same `/set` payloads produce the same Zigbee frames.

This skill covers that end to end. The version emulated is zigbee2mqtt 2.14.3 with
zigbee-herdsman-converters **26.125.0**, so port from that version, not from master.

Read `references/rhai-api.md` before writing the script. It maps herdsman constructs to the Rhai
API and lists what scripts can't do yet. Read `references/native-code.md` before writing any Rust:
it says where native code goes and how it must be shaped.

## 1. Find the definition and the ground truth

```bash
export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"   # installs herdsman-converters 26.125.0 once (npm)
S=.claude/skills/migrate-converter/scripts
rp() { PYTHONPATH=$S python3 -m rhaiport "$@"; }   # the Python tools (scripts/rhaiport/README.md)
node $S/js/hc-definition.js <MODEL>
```

`<MODEL>` is the zigbee2mqtt model (as on zigbee2mqtt.io/devices/), or a white label model.
The `js/` helpers that take options (`hc-definition.js`, `coverage.js`, `exposes-variants.js`)
check their command line strictly: an unknown option or a missing value prints the usage and
exits with code 2, so a typo never runs with defaults. The output gives:

* `source_file` / `source_url`: the TypeScript source. Read the definition there (the URL is
  pinned to 26.125.0). The compiled JS is also in `$NODE_PATH/zigbee-herdsman-converters/dist/devices/`.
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

`grep -rln '<modelID or model>' devices/` (look in the brand's folder first). A definition can already match through a
fingerprint or a white label. Extending an existing script, or adding a `white_label` entry,
beats a near-duplicate.

## 3. Write `devices/<brand>/<model>.rhai`

There is one folder per brand and one file per device. Both names are lower case, with
characters other than letters and digits replaced by `_`: `devices/sonoff/snzb_02ld.rhai`,
`devices/aqara/mccgq11lm.rhai`, `devices/tuya/ts0205_smoke_2.rhai`. A brand folder drops accents
and has no repeated or trailing `_` (`Nobé` → `nobe`, `SMaBiT (Bitron Video)` →
`smabit_bitron_video`).

* The brand folder is the definition's `vendor` (`SONOFF` → `sonoff`, `Aqara` → `aqara`).
  Vendors spelled differently across herdsman definitions share one folder: run `ls devices/`
  and use the existing folder of the brand rather than creating a second one. Known aliases:
  `Aurora` → `aurora_lighting`, `ROBB smarrt` → `robb`, `Third Reality, Inc` → `third_reality`.
  Create a folder only for a brand that has none.
* A white label ported as its own script goes under the white label's vendor
  (`devices/lidl/hg08007.rhai`).
* Code shared by several scripts of a brand (a `fzLocal` / `tzLocal` converter more than one
  definition uses) goes into a base module, `devices/<brand>/base/<name>.rhai`, imported with
  `import "<name>";` (`references/rhai-api.md`, "Shared code of a vendor"). Look in the brand's
  `base/` folder before writing a local converter.

`build.rs` bundles every script below `devices/` into the binary, so nothing needs registering.

Start with a header comment naming the herdsman source and anything notable. Look at two or three
existing scripts first and keep the same style:

```rhai
// SONOFF SNZB-02LD — Waterproof (IP65) sensor with screen and probe temperature detection
// Port of the zigbee-herdsman-converters definition (src/devices/sonoff.ts).
```

Translate piece by piece, preferring native building blocks. Native building blocks run as Rust,
already match herdsman, and are tested.

* Modern extends (`m.onOff`, `m.battery`, `m.binary`, `m.numeric`, `m.enumLookup`,
  `m.deviceAddCustomCluster`, `tuya.modernExtend.tuyaBase`, ...) → the native extends in the
  reference.
* Legacy `fz.*` / `tz.*` with a native equivalent → `fz::*` / `tz::*`.
* Everything else → script converters (`#{ cluster, types, convert: |msg, meta| ... }` and
  `#{ key, convert_set, convert_get }`). Port the logic faithfully, including herdsman quirks and
  comments explaining them, and only the branches this device can hit. Keep data in plain
  functions (see `devices/giex/qt06_2.rhai` for Tuya datapoints, `devices/aqara/sp_euc01.rhai`
  for Lumi attributes).
* `configure` → `zcl::bind/report/read/write` actions in the same order, with herdsman's
  reporting values (from `lib/reporting.ts` for `reporting.*` helpers).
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
definitions that have a script in `devices/` (matched by model) and lists the vendor files with the
biggest gaps; `--vendor <file>` lists one file's missing definitions with their zigbee models,
`--missing` / `--json` all of them. Use it to update the device count in README.md. What to port
next, in which batch and what each batch must build first, is planned in
`docs/device-porting-plan.md`.

**Many definitions at once (any vendor):** `scripts/js/dump.js` dumps herdsman's definitions and
`rp emit` (the `scripts/rhaiport` package) translates the ones built from known extends /
converters / configure statements to Rhai, skipping (with the reason) what it can't translate.
`rp batch` runs the whole pipeline over a list of models (e.g. `coverage.js --missing`): emit,
validate, compare, and copy only the `identical` scripts into `devices/`. Read
`scripts/rhaiport/README.md` before a batch. When a missing building block blocks many
definitions, add it natively (a typed vendor extend, not shared Rhai code) plus its mapping in
rhaiport, then rerun the batch. After rhaiport changes, `rp regen` regenerates the scripts it
wrote before: it replaces those nobody edited and lists the changes to hand-edited ones for
review.

**White labels:** for a white label with a fingerprint (`tuya.whitelabel(...)`, `whiteLabel:
[{..., fingerprint}]`), either add a `white_label` entry to the base definition's script (when
that script exists), or write a script for the white label alone: its model / vendor /
description, plus a fingerprint built from the base modelID and the white label's manufacturer
names. `devices/lidl/hg08007.rhai` and `devices/nous/dz.rhai` are examples.

## 4. Verify against zigbee2mqtt

First check that the script loads at all. It's quicker than `rhaiport compare`, and it gives the Rhai
error with line and position:

```bash
cargo run -q --bin validate-converters -- devices/<brand>/<model>.rhai   # or a directory, recursively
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

This loads the Rhai script through the real registry (the `print-definition` binary) and diffs model / vendor / description / ota / exposes / options against herdsman-converters.
Iterate until it prints `identical`. Every reported difference is something the frontend or Home
Assistant would show differently. If a difference is intended (e.g. a newer herdsman fix that was
deliberately kept), say so in the script's header comment and in your summary.

`--model-id` / `--manufacturer` / `--app-version` / `--sw-build-id` pick the device to match when the defaults (first
zigbee model / fingerprint) aren't the one you ported. `--dir <path>` compares a script outside `devices/`.
Definitions with `exposes_are_dynamic` are compared for a device without endpoints (and without
firmware unless `--sw-build-id` gives one to both sides); `--dummy` compares zigbee2mqtt's dummy
device instead, and `--exposes-only` compares only exposes and options (another device of the
definition, whose manufacturer may be a white label's). Check what depends on the endpoints by
reasoning and with a test on a device with endpoints; `rhaiport compare` never resolves endpoint names. A definition matching only by fingerprint
endpoints is looked up by its model; when another definition shares its model ID and manufacturer,
compare it with `--dir` pointing at a directory that holds only its script.

To see what a script publishes without herdsman, run the binary directly. It prints one JSON line
per model ID: the matched definition's `bridge/devices` payload, or an error.

```bash
cargo run -q --bin print-definition -- <modelID>... [--manufacturer NAME] [--app-version N] [--sw-build-id ID] [--model MODEL] [--devices DIR] [--dummy]
```

Matching exposes don't prove the converters right. Add a test to `devices/src/tests/<brand>.rs`
(or `tests/<brand>/<area>.rs` for brands with a test directory, like `tests/sonoff/`) next to
the existing device tests (`snzb02ld_custom_cluster_numeric_and_enum`, `qt06_2_tuya_datapoints`,
`zbmini_on_with_timed_off`, ...). Feed `msg(cluster, type, data)` through `convert(...)` and assert
the state, and run `/set` values through `set_with(...)` and assert the actions. Take the expected
values from the herdsman source (its tests in `test/` help when they exist), not from your own
output.

Then run:

```bash
cargo run -q --bin validate-converters -- devices   # every script loads, no duplicate models
cargo test -p zigbee2mqtt-rs-devices --lib     # all definitions load, bundling test, your new test
cargo fmt --check
cargo clippy --all-targets   # must report 0 warnings
```

If you wrote Rust, review it against section 9 of `references/native-code.md` before finishing.

## 5. Finish

* Add the device to `docs/verified.yaml` (the hand-curated columns of the device table, by
  model), then regenerate the table with `cargo run --bin print-definition -- --docs`. Never edit
  the table in `docs/devices.md` by hand: vendor, model, link and description come from the
  definitions, and `cargo test --workspace` fails when the table is stale.
  ```yaml
  "SNZB-02LD": {date: 2026-11-27}                                # ✅, not verified on hardware
  "H1Z": {date: 2026-11-30, state: "🟡"}                         # something is left out
  "DZ": {date: 2026-11-27, verified: "paired (Dongle-E)"}        # the user tested it
  ```
  * `date`: today.
  * `state`: omit it (✅) when `rhaiport compare` prints `identical` and every converter is ported; `🟡`
    when something is left out. Explain any 🟡 in the "Notes" section of `docs/devices.md`.
  * `verified`: omit it (`no`) unless the user tested it on hardware.

  Update the device count / vendor list in README.md's "Supported devices" if it changes.
* Summarize for the user:
  * what was ported natively and what in Rhai, and where new Rust files went;
  * the compare result;
  * the tests added;
  * anything left out or untested on hardware.

  Ported devices are untested on real hardware unless the user says otherwise, so say so.
* Don't commit unless asked.
