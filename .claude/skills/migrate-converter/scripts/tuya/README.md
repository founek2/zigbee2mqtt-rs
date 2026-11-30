# Tuya batch translator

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
