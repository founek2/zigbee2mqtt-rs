# rhaiport: the batch translator

Translates herdsman's definitions (any vendor) to the Rhai scripts in `crates/devices/definitions/`, in bulk. It
translates only what it knows: the extends, converters, configure statements and meta it has a
mapping for. Anything else raises `Unsupported` with the construct's name, and that definition is
left for a hand port. Every written script still goes through `zigbee2mqtt-rs validate` and `compare`:
the translator saves typing, it doesn't prove anything.

Python 3.11 or later, standard library only. Run it from the repository root:

```bash
export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"
S=.claude/skills/migrate-converter/scripts
rp() { PYTHONPATH=$S python3 -m rhaiport "$@"; }
DUMP_FILES=all node $S/js/dump.js > /tmp/all_defs.json     # once per herdsman version
export RHAIPORT_DEFS=/tmp/all_defs.json                    # or --defs on each command
rp --help
```

## Commands

| Command | What it does |
|---|---|
| `rp status [--out DIR] [--defs F] [--no-compare] [--top N] [--json]` | What is left, in one step: dumps herdsman's definitions afresh (unless `--defs`), then `blockers`, `classify` and a dry `batch` over the definitions that translate. Prints the definitions left per batch and phase, those that translate as they are (`identical`: ready for `batch --apply`), and the blocker families, libraries (`bosch`, `tz`) and blockers ranked by the definitions each blocks, alone and in total. `--out` keeps `defs.json`, `blockers.json` and the dry batch. |
| `rp emit MODEL...` / `--models-file F` / `--kind light [--dp]` | Translates definitions and writes `crates/devices/definitions/<brand>/<model>.rhai` (`--out DIR` or `$RHAIPORT_OUT`: flat into a scratch directory). Prints `{"ok": [...], "skipped": [[model, reason], ...]}`. It overwrites the scripts it writes. |
| `rp compare MODEL [--model-id ID] [--manufacturer M] [--app-version N] [--sw-build-id ID] [--dummy] [--exposes-only] [--external FILE.js] [--dir D]` | Diffs a script with herdsman (`--external`: with a zigbee2mqtt external converter, which is run, for a device herdsman doesn't have): model / vendor / description / ota / exposes / options (as in `bridge/devices`), custom clusters (as in `bridge/definitions`), zigbee models and white labels, fromZigbee `(cluster, type)` pairs and toZigbee keys; `--exposes-only` only exposes and options. Exit code 0 means identical. SKILL.md step 4. |
| `rp cmp MODEL... [--dir D]` | `compare` for each model, for a device that tells it apart: a fingerprint that is no white label's and not claimed by a script outside `crates/devices/definitions/tuya/` (a white label's manufacturer would report a model difference). Exposes functions are also compared for every other device they match and the dummy device. Prints `MODEL: identical`, `MODEL: WL-ONLY` (only white labels' or endpoint fingerprints, nothing compare can stand for) or `== MODEL` and the diff. |
| `rp draft MODEL... / --models-file F --out DIR` | A starting point for a hand port: writes `DIR/<brand>/<model>.rhai` with what translates, and each part that doesn't (converter, extend, expose, datapoint row, meta key, top-level configure statement, `onEvent`) as a gap in its place, `// TODO(port): <reason>` and herdsman's source as `// \|` lines. Validates them (one that fails is renamed `.rhai.invalid`); `rp compare MODEL --dir DIR` lists what the gaps still change. Never writes to `crates/devices/definitions/`. |
| `rp batch MODELS_FILE --out DIR [--apply]` | emit into `DIR/<brand>/`, `validate` there (failing scripts are dropped), `cmp`, and with `--apply` copy the identical scripts to `crates/devices/definitions/<brand>/` (never overwriting one). JSON report: `skipped`, `invalid`, `different`, `identical`, `uncompared`, `copied`, `exists`. |
| `rp regen --out DIR [--since REF] [--apply]` | Reruns an improved translator over the scripts it generated before (see below). |
| `rp blockers > /tmp/blockers.json` | Every blocker of each definition not ported yet (`translate` stops at the first): each converter, extend, datapoint table, configure body and expose on its own. `{model: {file, vendor, kind, blockers}}`. |
| `rp classify /tmp/blockers.json [--models B4 \| --json]` | Sorts the blockers into the batches of `docs/device-porting-plan.md` (tables `FAMILIES`, `GENERIC`, `VENDOR` in `commands/classify.py`; change them with the plan). |

### A batch over everything

```bash
node $S/js/coverage.js --missing | cut -f2 > /tmp/missing.txt
rp batch /tmp/missing.txt --out /tmp/batch            # report only
rp batch /tmp/missing.txt --out /tmp/batch --apply    # + copy the identical scripts
```

Then add the new models to `docs/verified.yaml` and regenerate the device table (SKILL.md step 5).
`uncompared` models are never copied: check them by hand and copy them yourself. Group the
`skipped` reasons (`collections.Counter(reason[:45] ...)`) to see which missing building block
would unblock the most definitions. Add it (natively, per `references/native-code.md`, with its
Rhai binding) and its mapping here, and rerun the batch.

### Rerunning over ported scripts: `regen`

After the translator learns something new, regenerate what it wrote before:

```bash
rp regen --out /tmp/regen            # report only
rp regen --out /tmp/regen --apply    # + replace
```

It runs the committed translator (`--since REF`, default `HEAD`; the `tuya/emit.py` of commits
before rhaiport works too) and the working tree's over every script whose header names its
herdsman definition. A script equal to the old output was never edited, so it is replaced by the
new output; a hand-edited one is left alone and the old → new diff is listed under `review`, to
apply by hand; `lost` lists models the new translator no longer translates (a regression in it).
Then validate the scripts, `cmp` the replaced models and run the tests: replaced configure steps
can change what tests pin.

### What to port next

```bash
rp status --out /tmp/status                         # the plan's batches with counts, rankings
rp classify /tmp/status/blockers.json --models B4   # one batch's models
```

## How it is built

`js/dump.js` loads herdsman with `tuya.modernExtend.*`, `m.*` and the vendor libraries wrapped,
so each extend records its name and arguments; a vendor extend returning an `m.*` extend unchanged
keeps it as `inner`, and the translator falls back to the inner one when it doesn't know the
vendor's. Objects of a vendor library that hold extends without `Extend` in their name
(`inovelli.m`, `philips.m`) are wrapped too, for what the others leave unnamed. A device file's
own extends are named `<file>.<function>` (`yale.lockExtend`, `control4.sr260`, `livolo.mLocal.poll`)
by rewriting the calls that are elements of an `extend: [..]` list when the file loads (and every
call of a `*Extend` function), with the function's `source`; a top-level constant holding extends
is named after the constant. When a call returns several extends, each one gets its index as
`part` (`nodon.nodonPilotWire` part 1). An object literal in the definition stays `UNKNOWN`. A
local or `UNKNOWN` extend records what it `adds` (converters, exposes, configure, onEvent, meta),
which `classify` and drafts show. `MUTATED <name>`: the extend was changed after its
recorded call returned (a wrapper replacing the exposes or converters of an `m.*` result), with
the `diff`. Converters are named by identity (`fz.on_off`); local converters are dumped with their
source, configure as source. Each definition also gets `file`, `kind` (by its exposes) and `dp`
(built on Tuya datapoints). `dump.py` describes the fields.

| Module | Holds |
|---|---|
| `__main__.py`, `commands/` | The command line: one module per command (`add_parser`, `run`). |
| `translate/__init__.py` | `translate(defn) -> Script`: pure (writes nothing), in a fixed order so the first blocker is the reported one; renders the script. |
| `translate/context.py` | The definition being translated (`translating(defn)`, `current()`): its device file, custom clusters, the local converters an extend adds. |
| `translate/script.py` | `Script`, and the fragments an extend returns besides Rhai: `Poll`, `DeviceType`. |
| `translate/meta.py` | `DefinitionMeta`: the definition's meta validated, as definition keys, and as the options of the converters (`fill`) and extends that read it. |
| `translate/converters.py` | `FZ` / `TZ`: converter names → native converters; local converters by their source. |
| `translate/datapoints.py` | Tuya datapoint tables and their value converters. |
| `translate/conditions.py` | herdsman predicates → condition maps. |
| `translate/exposes.py`, `exposes_fn.py` | A published expose → `e::*`; exposes functions evaluated per device (`js/exposes-variants.js`) → an `exposes: \|device, options\|` closure. |
| `translate/tuya_exposes.py` | A published expose like one of herdsman's `tuya.exposes.*`, in a device file that calls it → `tuya::exposes::*` (what each publishes: the fixture `js/tuya-exposes.js` writes, `crates/devices/src/tests/fixtures/tuya_exposes.json`). |
| `translate/extends/` | `extend(e)`: the option tables (`generic.EXTEND_ARGS`, `NUMERIC_PRESETS`), the vendor tables (`vendors.VENDOR_EXTENDS`, `DEVELCO_PRESETS`), `mutated`, and handlers registered with `@extend(name)` (`generic`, `light`, `meter`, `thermostat`, `tuya`, `vendors`). |
| `translate/configure/` | `configure(src)`: `parser.Configure` walks the blocks (`for`, `try`, `if`), `statements` translates one statement (`@statement(regex)`, first match wins), `requests` the ZCL requests. |
| `translate/definition.py` | Fingerprints, white labels, endpoint names. |
| `translations/` | Hand translations of herdsman JavaScript, keyed by its normalized source: data only. |
| `sources.py` | What is read from elsewhere, on first use: the Rust sources (value converters, expose presets), herdsman's cluster table, the `reporting::` helpers and `lib/reporting.js`, `fromZigbee.js`, manufacturer codes. |
| `paths.py` | The repository, `brand_folder` and `script_name` (SKILL.md step 3). |
| `rhai.py`, `js.py` | Rhai literals; reading herdsman's compiled JavaScript. |

## Extending it

* **A converter:** add `"tuya.fz.x": "tuya::fz_x()"` to `FZ` / `TZ` in `translate/converters.py`
  (`None` drops a converter that only silences logging, like `fz.ignore_basic_report`). One that
  reads the definition's meta takes a slot (`{BATTERY_META}` & co, `DefinitionMeta.fill`).
* **A local converter:** an entry `(needle, "fz::" | "tz::", rhai)` in
  `translations/local_converters.py`. A `local::` function goes into the vendor's base module.
* **An extend:** with options mapping one to one onto a native extend, a line in `EXTEND_ARGS`
  (`generic.py`; the value converters are in `values.py`); without arguments, a line in
  `VENDOR_EXTENDS`; otherwise a handler in the module of its kind:

  ```python
  @extend("m.identify")
  def _identify(args):
      a = first_arg(args)
      if set(a) - {"isSleepy", "endpointNames"}:
          raise Unsupported("identify args")
      ...
      return [call("identify", parts)]
  ```

  Raise `NoMatch` for a form you don't translate (the blocker is `extend <name>`), `Unsupported`
  with a reason for an argument you don't map; never drop one silently. A name in a table and a
  handler fails at import.
* **A configure statement:** a `@statement(regex)` handler in `translate/configure/statements.py`,
  placed before any regex that would also match it. Keep herdsman's order; a `reporting.*`
  helper is its `reporting::*` call (`crates/devices/src/reporting.rs`, checked against
  `lib/reporting.js` by `test_the_reporting_table_is_herdsman_s`).
* **Meta:** `translate/meta.py` whitelists meta keys (`KNOWN`). Light flags are folded into the
  light extend's arguments, or into the legacy light converters' options (`{LIGHT_ARGS}`);
  function-valued `disableDefaultResponse` / `supportsEnhancedHue` of the forms
  `entity_condition()` knows become device conditions; other function-valued meta is unsupported.
* **A JavaScript function** (a batch reports `value converter function`, `<extend> fzConvert`,
  `m.illuminance scale`, `m.text validate` or `endpoint function`): translate it by hand into the
  module of `translations/` for its kind, copying the function from the dump. Only pure functions
  fit: one that calls `publish`, sends datapoints or writes `meta.state` needs script converters
  instead. Rerun the batch, then test the result against values computed by herdsman's
  JavaScript.

Value converters are dumped by identity (`{"vc": "divideBy10"}`) or as factory calls
(`{"vc_call": "basic.lookup", "args": [...]}`), `tuya.Enum` values as `{"tuya_enum": n}`. The
names `ValueConverter::named` and the generated `value_lookups.rs` know are read from the Rust
sources. Device conditions in generated scripts use the singular Rhai keys (`manufacturer_name`,
`app_version`, `sw_build_id`, `endpoint`, `input_cluster`, `all`, `any`, `not`); the loader
rejects unknown keys, so a typo fails `validate` instead of matching every device.

## Checks

From the skill's `scripts/` directory (dev tools through uv, nothing to install):

```bash
uv run --no-project --with ruff ruff check . && uv run --no-project --with ruff ruff format --check .
uv run --no-project --with mypy mypy
uv run --no-project --with pytest pytest     # the snapshot tests need NODE_PATH
```

`tests/fixtures/defs.json` holds real definitions of the dump chosen to cover the extends,
converters, meta keys and configure statements the translators know; `tests/snapshots/` their
scripts (or skip reasons). After an intended change of the output, check the changed scripts with
`rp cmp` and rewrite the snapshots with `UPDATE_SNAPSHOTS=1 uv run --no-project --with pytest pytest`.

### The JS helpers

`js/*.js` are thin command lines (CommonJS, Node built-ins only) over `js/lib/`: `herdsman.js`
(the installed herdsman-converters: its version, device files, definitions, `findByModel`, the stub
device for exposes functions, source URLs), `args.js` (`node:util` parseArgs, usage and exit 2 on
a mistake), `repo.js` (this repository's paths) and `dump/` (`dump.js`'s recording: `record.js`
wraps the extends, `names.js` names converters by identity, `serialize.js` dumps values,
`mutated.js` diffs a changed extend, `local.js` rewrites a device file's own extends,
`definition.js` builds one record). Formatted and linted with the same tools as coruscant, from
`js/`:

```bash
npx -y oxfmt@0.82.0 --check . && npx -y oxlint@1.97.0 .
node --test 'test/*.test.js'                 # needs NODE_PATH
```

After a change to `js/lib/dump/`, check that `DUMP_FILES=all node js/dump.js` gives the same
dump as before, unless the change is meant to alter it.
