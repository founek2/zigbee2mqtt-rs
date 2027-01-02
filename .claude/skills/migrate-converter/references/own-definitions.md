# Definitions zigbee2mqtt doesn't have

For a device that zigbee-herdsman-converters 26.139.0 lacks. Its definition is ours: there is no
zigbee2mqtt behaviour to reproduce, so the faithfulness rules of SKILL.md don't apply. The ones
below do. Everything else in SKILL.md (folders, style, validation, tests, Rust rules) stays.

## 1. The source

Make sure herdsman really lacks the device: `hc-definition.js <MODEL>` and
`grep -rn '"<modelID>"\|"<manufacturer name>"' $NODE_PATH/zigbee-herdsman-converters/dist/devices/`.
A device known there under another model is a port, or a `white_label` entry.

**a) There is a zigbee2mqtt external converter.** Read the whole file first: the tools below run
it as a program. Don't run one that does anything besides defining devices (files, network,
processes, obfuscated code); tell the user instead. Then use the same tools with `--external`,
which look for the model in that file only:

```bash
node $S/js/hc-definition.js <MODEL> --external converter.js
rp compare <MODEL> --external converter.js
node $S/js/converter-fixture.js spec.json --external converter.js   # messages / set values -> its results
```

* It takes `module.exports = ..` and `export default ..`, one definition or an array. Imports
  from `zigbee-herdsman-converters` resolve to 26.139.0. A TypeScript file works when removing
  its types is enough (no `enum`, no parameter properties).
* `rp draft`, `rp emit` and `rp batch` only read herdsman's own definitions: write the script by hand.
* `rp compare` doesn't have to end with `identical` here: section 2 asks for changes. Every
  difference left must be one you made on purpose. List them in your summary.

**b) There is only the device.** Get its messages from the debug log (the `debug-device` skill;
`docs/device-support/support-new-devices.md` has the Tuya datapoint discovery) and its
documentation. Start from the generated external definition. Don't guess what an attribute or
datapoint means: leave an unexplained one out and say so.

**c) ZHA has a quirk for it.** Use the `zha-quirks` skill: `lookup` confirms that zigbee2mqtt
doesn't have the device, `dump` shows the quirk (custom clusters, Tuya datapoints, entities),
its `references/zha-mapping.md` maps the quirk to the Rhai API, and `compare` checks the script
against the quirk. Read the quirk's Python too: a v1 quirk's behaviour is code in its clusters.

## 2. Rules

* **English** names, values, descriptions and error texts, also when the source has another language.
* **Standard names where they exist:** the `e::*` presets with their values (`contact`, `battery`,
  `power`, `occupancy`, ..) and the native extends. Home Assistant discovery goes by the name:
  `contact: false` means open, whatever the source calls it. Units are zigbee2mqtt's (W, V, A, kWh, °C).
* **Settings** that a user rarely touches, or that can do damage by accident (reset, recovery,
  firmware, calibration), get `.with_category("config")`.
* **Fix the source's bugs** instead of copying them (a port of herdsman does the opposite), and name
  each fix in the script's header.
* **Header:** the source, and that herdsman doesn't have the device:

  ```rhai
  // Acme SP-120: smart plug with power monitoring
  // Not in zigbee-herdsman-converters 26.139.0. From Acme's external converter sp120.js.
  // Differs from it: `contact` is false when open, as in zigbee2mqtt (it was reversed).
  ```

* **Match the device, not its kind:** `zigbee_model` only for a model ID that names the device (a
  part number, `MC3100ZB`; a name of its own, `NLWO - Triple remote switch`). A model ID of common
  words or a short number (`Smart Dimmable Light`, `555853`) is any maker's: match it by a
  fingerprint with the manufacturer, `#{ model_id, manufacturer_name }`, or other makers' devices
  get this definition instead of one generated from their clusters. `coverage.js --check` refuses
  such a `zigbee_model`.
* Several similar models share their code through the brand's `base/` folder.

## 3. Verify

* Tests in `crates/devices/src/tests/<brand>.rs`. Without an independent implementation they are
  the only proof: take the messages from the debug log, or from the external converter's results
  (`converter-fixture.js`), never from your own output. Cover every state key, every `/set` key
  and `configure`.
* Look at what Home Assistant gets. `--devices` takes a folder that *contains* the brand's folder
  (its `base/` modules aren't found otherwise):

  ```bash
  cargo run -q -- print-definition --discovery ha.json --devices <DIR with only <brand>/>
  ```

  Check each entity's component, device class, unit, category, and which value means on.
* The `--validate`, test, fmt and clippy runs of SKILL.md.

## 4. Mark it

In `docs/verified.yaml`, on one line, with an `origin` that says where the definition comes from:
`zha` for a ZHA quirk (the zha-quirks skill; the quirk file goes into the script's header), any
other source in words a user understands:

```yaml
"SP-120": {date: 2026-12-20, origin: "Acme's external converter sp120.js"}
"ZX-10": {date: 2027-01-02, origin: zha}
"SP-130": {date: 2026-12-20, verified: "paired", origin: "messages captured from the device"}
```

Never `zigbee2mqtt`: that is for a port of herdsman's definition. The device's page then shows
the origin and says zigbee2mqtt doesn't support the device instead of linking to zigbee2mqtt.io,
and the device list marks it (*Not in zigbee2mqtt*, and its filter by origin). `bridge/devices` doesn't change: the
`source` stays `native`. `state` is 🟡 when a known feature of the device is left out.

Then `node $S/js/coverage.js --check` must print `origins: ok`. It also fails once herdsman gets the
device, usually after a version bump. Then compare the two (`rp compare`), switch to herdsman's
names and values, make the `origin` `zigbee2mqtt`, and tell the user what changes for people who already use
the device.

Suggest contributing the definition to zigbee-herdsman-converters too.
