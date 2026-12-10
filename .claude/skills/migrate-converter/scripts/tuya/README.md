# Batch translator (Tuya and every other vendor)

Writes `devices/tuya/<model>.rhai` for herdsman's Tuya definitions (`src/devices/tuya.ts`) in
bulk. It translates only what it knows: extends, converters, configure statements and meta it has
a mapping for. Anything else raises `Unsupported` with the construct's name, and that definition
is left for a hand port. Every written script still goes through validate-converters and
compare.py: the translator saves typing, it doesn't prove anything.

| File | What it does |
|---|---|
| `dump.js` | Loads herdsman with `tuya.modernExtend.*` and `m.*` wrapped, so each extend records its name and arguments (`__call`); a vendor extend that returns an `m.*` extend unchanged keeps it as `inner`, and emit.py falls back to the inner one when it doesn't know the vendor's. Extends a device file defines for itself (`const lockExtend = (meta = {}, ..) =>` in yale.js) are named `<file>.<function>` (`yale.lockExtend`) by rewriting their call sites when the file loads, so they record their arguments too. Converters are named by identity (`fz.on_off`, `tuya.fz.power_on_behavior_2`, ...); local converters are dumped with their source. Configure is dumped as source. Each definition also gets `kind` (by its exposes: light, switch, cover, climate, lock, fan, sensor/other) and `dp` (datapoint based: `tuya.fz.datapoints`, a `tuya.dp*` extend, `tuyaBase({dp: true})` or a TS0601 fingerprint). |
| `emit.py` | Translates the dump to Rhai. The tables at the top (`FZ`, `TZ`) map converter names. `extend()` maps extends, `light_args()` maps `m.light` / `tuyaLight`. The `Configure` class parses configure bodies statement by statement: `reporting.*`, `bind`, `read`, `for` loops, `try` → optional / `zcl::attempt` (with the `catch` as its fallback), `utils.sleep` → `zcl::wait`, `if (device.getEndpoint(N))` → `zcl::for_endpoints`, predicates → `zcl::if_device`, and so on. |
| `expose.py` | Rhai for a published expose: an `e::<preset>()` where `expose.rs` maps one, the generic `e::*` builders otherwise. |
| `presets.js` | herdsman's argument-less presets as JSON, for `expose.py`. |
| `blockers.py` | Every blocker of each definition not ported yet (`emit.py` stops at the first): translates each converter, extend, datapoint table and configure body on its own. JSON `{model: {file, vendor, kind, blockers}}`. |
| `classify.py` | Sorts `blockers.py`'s output into the batches of `docs/device-porting-plan.md` (tables `FAMILIES`, `GENERIC`, `VENDOR` at the top): each batch's count, `--models <batch>` its models, `--json` all. Change the tables when the plan changes. |
| `inline.py` | Hand translations of JavaScript functions to Rhai, keyed by their normalized source: inline datapoint converter sides (`SIDES`), `fzConvert` functions (`FZ_CONVERTS`), numeric `scale` functions (`SCALES`), `m.text` `validate` functions (`VALIDATES`), `endpoint` functions reading the device (`ENDPOINTS`). |
| `exposes_fn.py`, `exposes-variants.js` | Exposes functions: herdsman's function evaluated for each fingerprint, each zigbee model and the dummy device, emitted as an `exposes: \|device, options\|` closure (the shared exposes, a branch per group of devices with the same list, told apart by `is_dummy_device`, the manufacturer, the model, or a `SPLITS` condition such as `device.applicationVersion >= N`). Functions reading other device fields are skipped. `exposes_fn.py samples MODEL` lists the compare.py arguments of each device. |
| `regen.py` | Reruns an improved `emit.py` over the scripts it generated before (see below): replaces the ones nobody edited, lists the changes to hand-edited ones. |
| `cmp.sh` | compare.py for each model (`COMPARE_DIR` compares a dry run's scripts), with a fingerprint that is no white label and not claimed by a script outside `devices/tuya/`. White labels have their own model, so comparing with their manufacturer reports a model difference. Exposes functions are compared for every device of `exposes_fn.py samples` too (`--exposes-only`, `--dummy`). |

Value converters are dumped by identity (`{"vc": "divideBy10"}`) or as factory calls
(`{"vc_call": "basic.lookup", "args": [...]}`); `tuya.Enum` values as `{"tuya_enum": n}`.
`emit.py` maps the names `ValueConverter::named` and the generated `value_lookups.rs` know (read
from the Rust sources), the factories it has a Rhai form for, and inline converters it recognises
by their source; anything else skips the definition with `value converter <name>` / `value
converter function`.

## Usage

```bash
export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"
T=.claude/skills/migrate-converter/scripts/tuya
node $T/dump.js > /tmp/tuya_defs.json                          # once per herdsman version
export TUYA_DEFS=/tmp/tuya_defs.json
python3 $T/emit.py TS0505B TS011F_plug_1                       # chosen definitions
python3 $T/emit.py --batch light                               # every non-datapoint light
python3 $T/emit.py --batch switch dp                           # every datapoint switch
TUYA_OUT=/tmp/dry python3 $T/emit.py --batch sensor/other dp   # dry run into another directory
COMPARE_DIR=/tmp/dry $T/cmp.sh <MODEL>                         # compare a dry run's script
cargo run -q --bin validate-converters -- devices/tuya
$T/cmp.sh TS0505B TS011F_plug_1                                # prints "<model>: identical" or the diff
```

`emit.py` prints `{"ok": [...], "skipped": [[model, reason], ...]}`. Group the skipped reasons
(`collections.Counter(reason[:45] ...)`) to see which missing building block would unblock the
most definitions. Then add it (natively, per `references/native-code.md`, with its Rhai binding)
and a mapping in `emit.py`, and rerun the batch. It overwrites scripts it writes, so keep hand
edits out of generated scripts, or take those models out of the batch.

### What to port next

```bash
DUMP_FILES=all node $T/dump.js > /tmp/all_defs.json
TUYA_DEFS=/tmp/all_defs.json python3 $T/blockers.py > /tmp/blockers.json
python3 $T/classify.py /tmp/blockers.json                 # the plan's batches, with counts
python3 $T/classify.py /tmp/blockers.json --models B4     # one batch's models
```

## Extending it

* **A new converter:** add `"tuya.fz.x": "tuya::fz_x()"` to `FZ` / `TZ` (`None` drops a converter
  that only silences logging, like `fz.ignore_basic_report`).
* **A new extend:** a branch in `extend()` that returns Rhai calls. Raise `Unsupported` for an
  argument you don't map; never drop one silently.
* **A configure statement:** a regex in `Configure.statement()`. Keep herdsman's order, and its
  reporting values (`lib/reporting.ts`).
* **Meta:** `emit()` whitelists meta keys. Light flags (`applyRedFix`,
  `moveToLevelWithOnOffDisable`, `noOffTransitionWhenOff`) are folded into the light extend's
  arguments; a definition with herdsman's legacy light converters (`tz.light_*`) gets them, and
  `turnsOffAtBrightness1` / `supportsHueAndSaturation`, as those converters' options
  (`{LIGHT_ARGS}` in `TZ`). `supportsEnhancedHue` is the definition key `supports_enhanced_hue`.
  Function-valued `disableDefaultResponse` / `supportsEnhancedHue` of the forms
  `entity_condition()` knows become device conditions; other function-valued meta is unsupported.
* **A JavaScript function** (a batch reports `value converter function`, `<extend> fzConvert` or
  `m.illuminance scale`): translate it by hand into `inline.py`, copying the function from the
  dump. Only pure functions fit: one that calls `publish`, sends datapoints or writes
  `meta.state` needs script converters instead. Rerun the batch, then test the result against
  values computed by herdsman's JavaScript.

Device conditions in generated scripts use the singular Rhai keys (`manufacturer_name`,
`app_version`, `sw_build_id`, `endpoint`, `input_cluster`, `all`, `any`, `not`). The loader rejects unknown keys, so a typo fails
validate-converters instead of matching every device.

## Beyond Tuya

`DUMP_FILES=all node dump.js > all_defs.json` dumps every device file of herdsman (each
definition gets its `file`). `emit.py` writes herdsman's `tuya.ts` definitions to `devices/tuya/`
and the others to `devices/<vendor>/`, naming the source file in the header.

* Extends of vendor libraries (`lumi.*Extend`, ...) are recorded by their call too; extends local
  to a device file (`sonoffExtend`, `nodonModernExtend`, ...) are `UNKNOWN`.
* `MUTATED <name>`: the extend was changed after its recorded call returned (a local wrapper
  replacing the exposes or converters of an `m.*` result, e.g. `gledoptoLight`). The recorded
  call would be wrong, so these are skipped. compare.py would only catch changed exposes, not
  swapped converters.
* `EXTEND_ARGS` in `emit.py` maps the modern extends with a native equivalent argument by
  argument; an argument it doesn't know skips the definition (`m.numeric fzConvert`).
* `REPORTING` is generated from herdsman's `lib/reporting.js` for the attributes our cluster table
  (`crates/protocol/src/zcl/clusters.rs`) knows.

### A batch over everything: `batch.py`

```bash
node .claude/skills/migrate-converter/scripts/coverage.js --missing | cut -f2 > /tmp/missing.txt
TUYA_DEFS=/tmp/all_defs.json python3 $T/batch.py /tmp/missing.txt --out /tmp/batch           # report only
TUYA_DEFS=/tmp/all_defs.json python3 $T/batch.py /tmp/missing.txt --out /tmp/batch --apply   # + copy
```

It emits every listed model into `--out` (`emit.py --models-file`), runs validate-converters
there and drops failing scripts (one script that doesn't load makes compare.py fail for the whole
directory), compares each model (`cmp.sh` with `COMPARE_DIR`), and with `--apply` copies the
`identical` ones to `devices/<brand>/` (the brand folder as SKILL.md step 3 names it, never
overwriting a script). Its JSON report lists `skipped` (emit's reasons), `invalid`, `different`
(compare's diff), `identical`, `uncompared`, `copied` and `exists`. Then add the new models to
`docs/verified.yaml` and regenerate the device table (SKILL.md step 5). `uncompared` models
(`WL-ONLY` in cmp.sh: only white labels' fingerprints, or fingerprints by endpoints that
compare.py can't stand for) are never copied: check them by hand and copy them yourself.

### Rerunning over ported scripts: `regen.py`

After `emit.py` learns something new, regenerate what it wrote before:

```bash
TUYA_DEFS=/tmp/all_defs.json python3 $T/regen.py --out /tmp/regen            # report only
TUYA_DEFS=/tmp/all_defs.json python3 $T/regen.py --out /tmp/regen --apply    # + replace
```

It runs the committed `emit.py` (`--since REF`, default `HEAD`) and the working tree's over every
script whose header names its herdsman definition. A script equal to the old output was never
edited, so it is replaced by the new output (`replaced`); a hand-edited one is left alone and the
old → new diff is listed under `review`, to apply by hand; `lost` lists models the new `emit.py`
no longer translates (a regression in it). Then validate the scripts, `cmp.sh` the replaced
models and run the tests; replaced configure steps can change what tests pin.

Statements the translator handles beyond `reporting.*`: lists named first and used later (`const
binds = [..]; reporting.bind(ep, coordinatorEndpoint, binds)`, `const payload = [{..}];
ep.configureReporting(cluster, payload)`), `ep.configureReporting(cluster, [{attribute,
minimumReportInterval, maximumReportInterval, reportableChange}])` and `ep.write(cluster, {attr:
value | {value, type}}, {manufacturerCode, disableResponse})`, on clusters of herdsman's table.
Request options, literal or named first (`const options = { manufacturerCode:
Zcl.ManufacturerCode.X }`), map on reads and writes (`manufacturerCode`, `sendPolicy`,
`disableRecovery`, `profileId`; `disableDefaultResponse: true` is herdsman's default for these
global commands and is dropped). A `configureReporting` with options other than that is
unsupported: `zcl::report` takes none (the core takes the manufacturer code from the attribute).
Custom cluster commands nothing else in the definition names are left out (noted in the header).
Vendor extends without arguments map through `VENDOR_EXTENDS` (`sunricher.externalSwitchType` →
`sunricher::external_switch_type()`, `adurosmart.onOffReporting` → a local `extend(#{ configure })`).
