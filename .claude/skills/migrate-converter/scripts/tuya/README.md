# Batch translator (Tuya and every other vendor)

Writes `devices/tuya/<model>.rhai` for herdsman's Tuya definitions (`src/devices/tuya.ts`) in
bulk. It translates only what it knows: extends, converters, configure statements and meta it has
a mapping for. Anything else raises `Unsupported` with the construct's name, and that definition
is left for a hand port. Every written script still goes through validate-converters and
compare.py: the translator saves typing, it doesn't prove anything.

| File | What it does |
|---|---|
| `dump.js` | Loads herdsman with `tuya.modernExtend.*` and `m.*` wrapped, so each extend records its name and arguments (`__call`). Converters are named by identity (`fz.on_off`, `tuya.fz.power_on_behavior_2`, ...); local converters are dumped with their source. Configure is dumped as source. Each definition also gets `kind` (by its exposes: light, switch, cover, climate, lock, fan, sensor/other) and `dp` (datapoint based: `tuya.fz.datapoints`, a `tuya.dp*` extend, `tuyaBase({dp: true})` or a TS0601 fingerprint). |
| `emit.py` | Translates the dump to Rhai. The tables at the top (`FZ`, `TZ`) map converter names. `extend()` maps extends, `light_args()` maps `m.light` / `tuyaLight`. The `Configure` class parses configure bodies statement by statement: `reporting.*`, `bind`, `read`, `for` loops, `try` → optional, `if (device.getEndpoint(N))` → `zcl::for_endpoints`, predicates → `zcl::if_device`, and so on. |
| `expose.py` | Rhai for a published expose: an `e::<preset>()` where `expose.rs` maps one, the generic `e::*` builders otherwise. |
| `presets.js` | herdsman's argument-less presets as JSON, for `expose.py`. |
| `blockers.py` | Every blocker of each definition not ported yet (`emit.py` stops at the first): translates each converter, extend, datapoint table and configure body on its own. JSON `{model: {file, vendor, kind, blockers}}`. |
| `classify.py` | Groups `blockers.py`'s output into batches by effort (tables `SMALL` / `MEDIUM` / `HIGH` at the top, by blocker prefix): definitions by hardest blocker, batches one building block unblocks, per-vendor batches. Update the tables when a building block lands. |
| `cmp.sh` | compare.py for each model (`COMPARE_DIR` compares a dry run's scripts), with a fingerprint that is no white label and not claimed by a script outside `devices/tuya/`. White labels have their own model, so comparing with their manufacturer reports a model difference. |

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
python3 $T/classify.py /tmp/blockers.json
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
  arguments. Function-valued meta is unsupported.

Device conditions in generated scripts use the singular Rhai keys (`manufacturer_name`,
`app_version`, `sw_build_id`, `all`, `any`). The loader rejects unknown keys, so a typo fails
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
  (`src/protocol/zcl/clusters.rs`) knows.

A batch over everything: emit into a scratch directory (`TUYA_OUT`), run validate-converters on
it and move failing scripts aside (one script that doesn't load makes compare.py fail for the
whole directory), compare each model (`COMPARE_DIR`), check white-label-only models through a
white label's fingerprint, and only then emit the identical ones into `devices/` without
overwriting existing files.
