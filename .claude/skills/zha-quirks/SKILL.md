---
name: zha-quirks
description: Look up, compare and port devices from ZHA (Home Assistant's Zigbee integration, its zha-quirks) to zigbee2mqtt-rs. Tells whether zigbee2mqtt already has a device (then it is ported from zigbee2mqtt with the migrate-converter skill), dumps a quirk (custom clusters, Tuya datapoints, entities), compares a quirk with zigbee2mqtt's definition or our Rhai script feature by feature, lists the devices only ZHA supports, and ports those to Rhai. Use this whenever the user names a ZHA quirk, zha-quirks or zha-device-handlers, asks what ZHA does with a device or how ZHA and zigbee2mqtt differ for it, wants a device that only ZHA supports, or asks which devices ZHA has that zigbee2mqtt lacks, even if they don't say "quirk".
---

# Devices from ZHA (zha-quirks)

ZHA is Home Assistant's own Zigbee integration. It needs nothing per device when a device uses
standard clusters: it makes entities from the clusters, as zigbee2mqtt-rs generates a definition.
Everything else is a **quirk** in zha-quirks (Python):

* **v2** (most): `QuirkBuilder(manufacturer, model)` chains: `.replaces(Cluster)`, `.adds(..)`,
  `.sensor(..)`, `.number(..)`, `.enum(..)`, `.switch(..)`, `.binary_sensor(..)`, buttons; for Tuya
  `TuyaQuirkBuilder.tuya_dp(..)`, `.tuya_switch(..)`, `.tuya_battery(..)`, ...
* **v1** (older): a `CustomDevice` with a `signature` (endpoints and clusters to match) and a
  `replacement` (the clusters after the quirk, custom ones as Python classes). What it changes is
  code in those classes (`_update_attribute`, `handle_cluster_request`, `dp_to_attribute` for Tuya).
* **ZHA's own rules** (`zha/application/platforms`): about 100 entities that match a cluster plus a
  model or manufacturer (Aqara and Hue motion sensor settings, ...). `lookup` and `compare` include them.

The version read is **zha-quirks 2.6.0 with zha 2.6.0** (pinned in `scripts/zha-setup.sh`).

## 1. Which source

**zigbee2mqtt first.** zigbee2mqtt-rs must behave like zigbee2mqtt, so a device zigbee2mqtt
(herdsman-converters 26.139.0) has is always ported from zigbee2mqtt, with the **migrate-converter
skill**, never from ZHA. Its names and values are what users, the frontend and Home Assistant
discovery expect. ZHA is the source only for a device zigbee2mqtt doesn't have (about 100 of the
1330 devices ZHA's quirks cover).

```bash
S=.claude/skills/zha-quirks/scripts
export NODE_PATH="$(.claude/skills/migrate-converter/scripts/hc-setup.sh)"
zp() { PYTHONPATH=$S python3 -m zhaport "$@"; }

zp lookup <model ID | manufacturer | part of a name or file>
```

`lookup` prints each quirk found (its file and line in zha-quirks), each device it applies to,
what zigbee2mqtt picks for that device (its `findByDevice`), which of our scripts matches, and the
next step:

| zigbee2mqtt | zigbee2mqtt-rs | Next |
|---|---|---|
| has it | no script | port zigbee2mqtt's definition (migrate-converter); `compare` for what ZHA does differently |
| has it | script | done; `compare` if something looks wrong |
| has it | script whose `origin` isn't `zigbee2mqtt` | zigbee2mqtt got the device: switch to its definition (`own-definitions.md`, section 4) |
| doesn't | no script | port the quirk: section 3 |
| doesn't | script | ported; `compare` checks the script against the quirk |

The first run installs zha-quirks into a cache (`uv`) and dumps ZHA's registry (about 10 s); later
runs read the dump. Node and zigbee2mqtt-rs's `print-definition` are run for the other sides. The
devices are matched by their model ID and manufacturer name (and, when nothing matches, as a
router or an end device, for fingerprints that name a type), without endpoints: a fingerprint that
needs endpoints or firmware doesn't match here, so check a device ZHA alone seems to have in
herdsman's `dist/devices/` too (`grep -rn '"<model ID>"'`).

**A variant of a device zigbee2mqtt has** (ZHA's quirk lists its ID beside IDs zigbee2mqtt has: an
old `_TYST11_` ID, another Tuya manufacturer name, a model ID without its suffix): add the ID to
the script of zigbee2mqtt's definition. Pick that definition by what the quirk does (its endpoints,
its datapoints), not by which definition most of the quirk's other devices match. Leave the ID out
when two definitions fit. Then:
* put a comment above the added IDs that names the quirk file: `// The IDs below are from ZHA
  (zhaquirks/tuya/ts0601_switch.py, zha-quirks 2.6.0), not in zigbee2mqtt.` above fingerprints
  (at the end of the list), `// "DM2500ZB-G2": from ZHA (zhaquirks/sinope/light.py, zha-quirks
  2.6.0), not in zigbee2mqtt.` above `zigbee_model`, which names them;
* write a note in `docs/devices/notes/<page>.md` that lists them;
* set `origin: [zigbee2mqtt, zha]` in `docs/verified.yaml`.

`coverage.js --check` (the migrate-converter skill) reads those comments: it fails when a script
has IDs from ZHA without `zha` in its origin, `[zigbee2mqtt, zha]` without such IDs, or an ID
zigbee2mqtt has by now (after a herdsman update: take it out, zigbee2mqtt's definition has it).
It also refuses a zigbee model from ZHA that is only common words or a short number (`Smart
Dimmable Light`, `555853`): other makers' devices report those too, so it needs a fingerprint with
the quirk's manufacturer.

**Security:** the tools import zha-quirks, zha and zigpy from PyPI at the pinned versions, in their
own environment (`~/.cache/zigbee2mqtt-rs/zha-quirks-2.6.0/`), the same trust as running
herdsman-converters from npm. Nothing else runs their code.

## 2. Look at a quirk, compare it

```bash
zp dump <query>            # devices, filters, clusters replaced / added (custom attributes with IDs,
                           # types and manufacturer codes), Tuya datapoints with their converters,
                           # entities, device automation triggers; --json: the registry entries
zp compare <query>         # ZHA next to zigbee2mqtt's definition, or next to our script when
                           # zigbee2mqtt doesn't have the device (--ours: our script in any case)
zp compare <query> --manufacturer <name>   # one of the quirk's devices (default: the first)
zp coverage                # the devices only ZHA has, by quirk file, and how many are ported
```

`compare` joins both sides by what they read or write: a Tuya datapoint (`dp 105`), a ZCL
attribute (`0xfd00/0x0010`, cluster / attribute IDs), a command, or a remote's events. The first
column of its table:

| | Meaning |
|---|---|
| `=` | both have it, nothing found to differ |
| `≠` | both have it: unit, scale, range, raw values or access differ (last column) |
| `?` | ZHA maps the datapoint to a standard cluster (its entity isn't in the quirk): compare by hand |
| `Z` | only ZHA: a feature zigbee2mqtt doesn't have, or reads in a legacy converter |
| `2` | only zigbee2mqtt (or our script) |
| `s` | only zigbee2mqtt, on a standard cluster: ZHA makes that entity without a quirk |

What it can't see, it lists under "check by hand": zigbee2mqtt's legacy `fz.*` converters and vendor
extends (`lumi.*`, ...) aren't mapped to attributes, and a v1 quirk's behaviour is Python in its
custom clusters. Against our script, ZCL entities are matched by name (the script's attributes
aren't read), datapoints by number (`[dp, "name", ..]` in the script).

**Differences for a device zigbee2mqtt has** are information, not a reason to change the port:
the port stays zigbee2mqtt's. Tell the user what ZHA does differently (a unit, a scale, a setting
zigbee2mqtt lacks). If ZHA is right, it is a candidate for a pull request to herdsman-converters, or
a deliberate difference the user decides on (`docs/devices/notes/<page>.md`, the script's header).

## 3. Port a device only ZHA has

This is a definition zigbee2mqtt doesn't have: follow `migrate-converter`'s
`references/own-definitions.md` (source (c), a ZHA quirk) and everything in the migrate-converter
skill it keeps (folders, style, validation, tests, Rust rules). `references/zha-mapping.md` here maps
the quirk's constructs to the Rhai API.

1. `zp dump <model ID>` and read the quirk's file (the `at` path, in
   `~/.cache/zigbee2mqtt-rs/zha-quirks-2.6.0/venv/lib/python3*/site-packages/`): its custom
   clusters, converters and comments carry the device's behaviour, and its docstrings often the
   product name.
2. Run the device's standard clusters through what zigbee2mqtt-rs generates: `print-definition
   <model ID> --manufacturer <name>` without a script shows the generated definition. Keep what is
   right there (through the same extends) and add what the quirk adds.
3. Write the script (`references/zha-mapping.md`). Names and values are zigbee2mqtt's (the rules
   of `own-definitions.md`, section 2), not ZHA's: presets, snake case, zigbee2mqtt's units.
4. `zp compare <model ID>` must show every ZHA feature as `=`, `?` checked by hand, or left out on
   purpose (say why in the header and in `docs/devices/notes/<page>.md`).
5. Tests from the quirk's converters (its source is the reference, not your output), `--validate`,
   the Home Assistant check of `own-definitions.md` section 3.
6. `docs/verified.yaml`: `origin: zha`; the script's header names the quirk file
   (`zhaquirks/<vendor>/<file>.py`, zha-quirks 2.6.0).

## 4. Maintaining the tools

* `scripts/dump_registry.py` runs inside the zha-quirks environment and writes the registry as
  JSON (cached as `registry.json` next to the environment, dumped again when the dumper changes).
  `scripts/zhaport/` (standard library only) reads it: `sources.py` (the dump, node helpers
  `js/match.js` and `js/zcl-ids.js`, `print-definition`), `zha.py` (entries and their features),
  `herdsman.py` (zigbee2mqtt's features from the migrate-converter skill's `dump.js`),
  `compare.py` (the join and the table), `cli.py` (the commands).
* Tests on four pinned quirks (fixtures from the dumper and dump.js):
  `cd $S && uv run --no-project --with pytest pytest -q`, plus `uv run --no-project --with ruff ruff check .` and
  `ruff format --check .`.
* A new zha-quirks version: change `zha-setup.sh`, regenerate the fixtures from the new dump
  (the entries of `tests/fixtures/registry.json`: tuya_rain, pico_switch, cl_3130, motion_ac02),
  and rerun the tests and `zp coverage`.
