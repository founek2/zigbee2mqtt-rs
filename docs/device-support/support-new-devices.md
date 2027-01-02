---
description: "Add support for a Zigbee device to zigbee2mqtt-rs: write a Rhai definition, test it in the web UI Dev console and find Tuya datapoints."
---

# Support new devices

zigbee2mqtt-rs ships definitions for the devices that zigbee-herdsman-converters supports. A
device it doesn't know still works in a basic way: it is shown as **not supported**, and a
definition generated from its clusters (`"source": "generated"` in `bridge/devices`) exposes what
can be guessed. To support it fully, you write a **definition script** in
[Rhai](https://rhai.rs). This is zigbee2mqtt's
[external converters](https://www.zigbee2mqtt.io/advanced/support-new-devices/01_support_new_devices.html)
flow, but with Rhai scripts instead of JavaScript.

The flow:

1. [Pair the device](#_1-pair-the-device) and check that it is unsupported.
2. [Generate a definition](#_2-generate-a-definition) and save it as an external definition.
3. [Find out what the device sends](#_3-find-out-what-the-device-sends): ZCL clusters, or Tuya
   datapoints.
4. [Write the definition](#_4-write-the-definition).
5. [Check it](#_5-check-it).
6. [Contribute it](#_6-contribute-it), so that it is built in.

## External definitions directory

External definitions are `*.rhai` files in the **external definitions directory**. Files can sit
directly in it or in subfolders (one per brand, for example).

| Setup | Directory |
|---|---|
| Default | `<data>/external_converters` (`data/external_converters`, the same folder as zigbee2mqtt's; `./data/external_converters` on the host with the Docker image) |
| `--external-devices DIR` | `DIR` |

* The directory is optional. When it is missing, the startup log says so
  (`No external device definitions`).
* An external definition **takes precedence** over a built-in one for the same device, so you
  can also use one to override or fix a built-in definition. These devices are published with
  `"source": "external"`, and the frontend marks them as external.
* A script saved through the frontend or the API is used right away
  ([Editing scripts without a restart](#editing-scripts-without-a-restart)). A file you change on
  disk yourself is read at the next start: restart with `bridge/request/restart`, or the
  frontend's restart button.
* `advanced.enable_external_js: false` in `configuration.yaml` turns external definitions off,
  as in zigbee2mqtt. The startup log then says `External JS (converters/extensions) is disabled`.
* zigbee2mqtt's JavaScript converters (`*.js`, `*.mjs`, `*.cjs`) can't be loaded. They are
  skipped with a warning: `Ignoring '...': zigbee2mqtt-rs device definitions are Rhai scripts`.
* A script that fails to load (a syntax error, an unknown function, a bad argument) is **renamed to
  `<name>.rhai.invalid`**, and the error is logged:

  ```
  Invalid external device definition 'data/external_converters/my_plug.rhai' was ignored and renamed to 'data/external_converters/my_plug.rhai.invalid' (...)
  ```

  zigbee2mqtt does the same with an invalid external converter. The other definitions still load.
  Fix the script, rename it back to `.rhai`, and restart.

### Editing scripts without a restart

The frontend's **Dev console** has an external converter editor, and zigbee2mqtt's
`converter/save` and `converter/remove` requests work too. After a save or a remove, the
definitions are indexed again: each device uses its new definition right away, and
`bridge/devices` and `bridge/definitions` are published again.

* **In the frontend:** open any device, then the **Dev console** tab. *Select converter to edit*
  lists the scripts of the directory. Pick one, change it, and save. For a new script, the
  frontend accepts only JavaScript names, so type `my_plug.js`. It is saved as `my_plug.rhai`.
* **Over MQTT:** publish to `zigbee2mqtt/bridge/request/converter/save`:

  ```json
  {"name": "my_plug.rhai", "code": "device(#{ zigbee_model: [\"SP-120\"], ... });"}
  ```

  To delete a script, publish `{"name": "my_plug.rhai"}` to
  `zigbee2mqtt/bridge/request/converter/remove`. A name can include a subfolder
  (`acme/my_plug.rhai`).

A script is checked before it is written. When it doesn't load, nothing is saved, and the
response says why:

```json
{"data": {}, "status": "error", "error": "my_plug.rhai contains invalid code: my_plug.rhai: Function not found: nope () (line 3, position 14)"}
```

`zigbee2mqtt/bridge/converters` (retained) lists the scripts as `[{"name": ..., "code": ...}]`.

## 1. Pair the device

Pair the device as usual (permit join in the frontend, or `bridge/request/permit_join`). When the
interview finishes, check the log:

```
Successfully interviewed '0x00124b0012345678', device has no definition (not supported), using a generated one
```

The frontend shows the device as *Not supported*. Note two values from the device's *About*
page or from `bridge/devices`: the **model ID** (`model_id`, for example `TS0601`) and the
**manufacturer name** (`manufacturer`, for example `_TZE204_abcdefgh`). A definition is matched on
these values.

## 2. Generate a definition

Ask for the generated definition as a script. You can do this in two ways:

* In the frontend: open the device, go to the **Dev console** tab, and click **Generate external
  definition**.
* Over MQTT: publish `{"id": "<friendly name or IEEE address>"}` to
  `zigbee2mqtt/bridge/request/device/generate_external_definition`. The answer on
  `zigbee2mqtt/bridge/response/device/generate_external_definition` carries the script in
  `data.source`. zigbee2mqtt returns JavaScript here; zigbee2mqtt-rs returns Rhai.

The result looks like this:

```rhai
device(#{
    zigbee_model: ["SP-120"],
    model: "SP-120",
    vendor: "Acme",
    description: "Automatically generated definition",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(),
    ],
});
```

Save it as `my_plug.rhai`: paste it into the Dev console's converter editor (name it
`my_plug.js`, see [Editing scripts without a restart](#editing-scripts-without-a-restart)), or
write the file into the external definitions directory and restart. The device is now supported
(`"supported": true`, `"source": "external"`). From here, you edit this script.

For Tuya `TS0601` devices the generated definition has almost nothing in it. These devices put
everything on one cluster (`manuSpecificTuya`), so see
[Tuya datapoint devices](#tuya-datapoint-devices).

## 3. Find out what the device sends

Set the log level to debug in `configuration.yaml`:

```yaml
advanced:
  log_level: debug
  # to see the debug lines in the frontend's log page and on MQTT too
  log_debug_to_mqtt_frontend: true
```

Restart, then use the device: press its buttons, open the door, or wait for a report. Each
message is logged with its cluster, its type, the data zigbee-herdsman would decode, and what the
definition made of it:

```
0x00124b0012345678: genOnOff attributeReport {"onOff":1} -> {"state":"ON"}
0x00124b0012345678: haElectricalMeasurement attributeReport {"activePower":125} -> {"power":125}
0x00124b0012345678: genOnOff attributeReport {"32769":1} -> {}
```

An empty result (`-> {}`) means that no converter handles the message. In the last line, the
device reports the manufacturer attribute `0x8001` (32769) of `genOnOff`, which nothing
converts yet. Attributes that zigbee-herdsman doesn't know are keyed by their numeric ID.

To ask the device for values, use the frontend's **Dev console**, which reads and writes
attributes and sends commands. You can also publish to `zigbee2mqtt/<device>/set`:

```json
{"read": {"cluster": "genOnOff", "attributes": [32769]}}
```

The result is logged as `Read result of ...`. Compare it with the device's documentation, its
Zigbee2MQTT issue, or a similar device that is already supported (see
[the device list](../devices/index.md)).

### Tuya datapoint devices

Most Tuya devices with model ID `TS0601` send everything as **datapoints** on the
`manuSpecificTuya` cluster. A datapoint is a number (1, 2, 101, ...), a type, and a value. To find
the datapoints, start with a definition that only logs them:

```rhai
device(#{
    fingerprint: [#{ model_id: "TS0601", manufacturer_name: "_TZE204_abcdefgh" }],
    model: "TS0601_my_sensor",
    vendor: "Tuya",
    description: "My sensor (work in progress)",

    exposes: [],
    to_zigbee: [tuya::tz_data_point_test()],
    extend: [
        tuya::base(),
        tuya::datapoints([]),
    ],
});
```

Use the device and note what each datapoint changes:

```
Datapoint 1 not defined for '_TZE204_abcdefgh' with value 235
Datapoint 2 not defined for '_TZE204_abcdefgh' with value 48
```

`tuya::tz_data_point_test()` (herdsman's `tuya_data_point_test`) sends any datapoint, so you can
test settings. Publish to `zigbee2mqtt/<device>/set`:

```json
{"tuya_data_point_test": "bool,13,1"}
```

The value is `<type>,<datapoint>,<data>`:

| Type | Data | Example |
|---|---|---|
| `bool` | `1` is true, anything else false | `bool,13,1` |
| `value` | a number (4 bytes) | `value,2,215` |
| `enum` | a number (1 byte) | `enum,4,2` |
| `raw`, `bitmap` | bytes, separated by commas | `raw,101,1,2,3` |

Remove `tuya::tz_data_point_test()` once you know the datapoints.

## 4. Write the definition

A definition is a call to `device(#{ ... })`. Everything below works the same way in a built-in
definition, so the scripts in [`crates/devices/definitions/`](../../crates/devices/definitions/)
are good examples. Search them for a device that works like yours. The full reference, mapped to
zigbee-herdsman-converters' names, is
[`rhai-api.md`](../../.claude/skills/migrate-converter/references/rhai-api.md).

| Key | Holds | zigbee-herdsman-converters |
|---|---|---|
| `zigbee_model` | model IDs that match | `zigbeeModel` |
| `fingerprint` | `#{ model_id, manufacturer_name }` maps that match | `fingerprint` |
| `model`, `vendor`, `description` | what the frontend shows | same |
| `extend` | ready-made features (on/off, light, battery, sensors, Tuya datapoints) | `extend` (modern extends) |
| `exposes` | the device's features, for those not coming from an extend | `exposes` |
| `from_zigbee` | converters from Zigbee messages to state | `fromZigbee` |
| `to_zigbee` | converters from `/set` and `/get` to Zigbee requests | `toZigbee` |
| `configure` | binds and reportings, run when the device is configured | `configure` |

Rhai keywords get a trailing underscore: `e::switch_()`, `e::enum_()`.

### ZCL devices: extends first

Most features are one extend, and it brings its exposes, converters and reporting:

```rhai
// Acme SP-120: plug with power monitoring and an LED setting
device(#{
    zigbee_model: ["SP-120"],
    model: "SP-120",
    vendor: "Acme",
    description: "Smart plug with power monitoring",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(#{ cluster: "electrical" }),
        // the manufacturer attribute 0x8001 of genOnOff, a boolean (type 0x10)
        binary(#{
            name: "led_indicator",
            cluster: "genOnOff",
            attribute: #{ id: 0x8001, type: 0x10 },
            value_on: ["ON", 1],
            value_off: ["OFF", 0],
            description: "LED shows the relay state",
            entity_category: "config",
        }),
    ],
});
```

Common extends: `on_off`, `light`, `battery`, `temperature`, `humidity`, `occupancy`,
`illuminance`, `ias_zone_alarm` (contact, water leak and smoke sensors), `window_covering`,
`electricity_meter`, `identify`, and `binary` / `numeric` / `enum_lookup` for any single attribute
(also on a manufacturer cluster, with `manufacturer_code`). `custom_cluster` declares a cluster
that zigbee-herdsman doesn't know. All extends are listed in section 3 of `rhai-api.md`.

### Your own converters

When no extend fits, write the converter in the script. Suppose the plug also has a mode in the
manufacturer attribute `0x8002` (32770) of `genOnOff`: 0 is comfort and 1 is eco. A
`from_zigbee` converter gets the message and returns the state to publish, or `()` for nothing:

```rhai
from_zigbee: [
    #{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
       convert: |msg, meta| {
           log_debug(`genOnOff of ${meta.device.ieee_address}: ${json_stringify(msg.data)}`);
           if "32770" in msg.data {
               #{ mode: if msg.data["32770"] == 1 { "eco" } else { "comfort" } }
           }
       } },
],
```

* `msg` has `cluster`, `type`, `endpoint`, `data` (attribute names, as in the debug log) and
  `linkquality`.
* `meta` has `state` (the device's current state), `options` (its device options) and `device`
  (`ieee_address`, `model_id`, `manufacturer_name`).

A `to_zigbee` converter turns a key of `/set` into actions. Rust runs the actions after the
converter returns:

```rhai
to_zigbee: [
    #{ key: ["mode"],
       convert_set: |key, value, meta| {
           let v = get_from_lookup(value, #{ comfort: 0, eco: 1 });
           #{ actions: [zcl::write("genOnOff", 0x8002, "enum8", v)], state: #{ mode: value } }
       },
       convert_get: |key, meta| [zcl::read("genOnOff", [0x8002])] },
],
```

`zcl::write` takes the cluster, the attribute, its ZCL data type and the value. A manufacturer
attribute often needs the manufacturer code as a last argument:
`#{ manufacturer_code: 0x1234 }`. Other actions are `zcl::read`, `zcl::command`, `zcl::bind` and
`zcl::report` (section 6 of `rhai-api.md`).

Converters need matching `exposes`, for example
`e::enum_("mode", access::ALL, ["comfort", "eco"])`, so that the frontend and Home Assistant
show the feature.

To see what a converter does, log from it:

* `log_debug(text)` and `log_info(text)` write to the log at those levels.
* `log_warning(text)` and `log_error(text)` are for real problems.
* `json_stringify(value)` prints a map or an array.

### Tuya datapoint devices

Once you know the datapoints, map each one to a state key in `tuya::datapoints`. Each entry is
`[datapoint, key, converter]`:

```rhai
device(#{
    fingerprint: [#{ model_id: "TS0601", manufacturer_name: "_TZE204_abcdefgh" }],
    model: "TS0601_my_sensor",
    vendor: "Tuya",
    description: "Temperature and humidity sensor",

    exposes: [
        e::temperature(),
        e::humidity(),
        e::battery(),
        e::enum_("temperature_unit", access::STATE_SET, ["celsius", "fahrenheit"])
            .with_description("Unit shown on the display"),
    ],
    extend: [
        tuya::base(),
        tuya::datapoints([
            [1, "temperature", #{ divide_by: 10 }],
            [2, "humidity", "raw"],
            [4, "battery", "raw"],
            [9, "temperature_unit", #{ lookup: #{ celsius: tuya::enum_(0), fahrenheit: tuya::enum_(1) } }],
        ]),
    ],
});
```

The converters are herdsman's `tuya.valueConverter`s:

* `"raw"`, `#{ divide_by: 10 }` and `#{ multiply_by: n }` for numbers.
* `#{ lookup: #{ .. } }` for enums (use `tuya::enum_(n)` for enum datapoints) and booleans.
* `"onOff"` for switches.

A key with `access::STATE_SET` or `access::ALL` in `exposes` can be set, and the same table sends
it. For one setting per datapoint, `tuya::dp_numeric`, `tuya::dp_binary` and
`tuya::dp_enum_lookup` bring their own expose, as in
[`ts0601_garage_door_opener.rhai`](../../crates/devices/definitions/tuya/ts0601_garage_door_opener.rhai).
More converters are in section 4 of `rhai-api.md`.

## 5. Check it

`zigbee2mqtt-rs validate` compiles and checks your scripts without starting the server, then
exits (with 1 when one fails). It reads the same directory the server loads them from, or the
script or directory you name after it (`validate my_plug.rhai`). In Docker, run it in the
running container:

```sh
docker exec zigbee2mqtt-rs /app/zigbee2mqtt-rs validate
```

From a source checkout:

```sh
cargo run --release -- validate --data data
```

```
ok   /app/data/external_converters/my_plug.rhai [SP-120]

1 file(s), 1 definition(s), 0 failed
```

Saving the script from the frontend or with `converter/save` checks it too: a script that
doesn't load is refused with the error. A file you put into the
directory yourself is checked at the next start; when it doesn't load, it is renamed to
`.invalid` and the error is logged ([see above](#external-definitions-directory)).

Then check the device itself:

* `bridge/devices` (or the frontend) shows `"supported": true` and `"source": "external"`.
* The frontend's *Exposes* tab shows your features and changes when the device reports.
* Settings work from the frontend and through `zigbee2mqtt/<device>/set`.
* If you added `configure` steps or reporting, reconfigure the device: the frontend's
  reconfigure button, or `bridge/request/device/configure`.

## 6. Contribute it

A device that works should be built in, so that others get it without a script.

* **The device is supported by zigbee2mqtt**, but not by zigbee2mqtt-rs yet: the definition is
  ported from zigbee-herdsman-converters, so that it behaves the same. Open an issue with the
  model, or port it with the `migrate-converter` skill
  ([`.claude/skills/migrate-converter/`](../../.claude/skills/migrate-converter/)), which also checks
  the exposes against zigbee2mqtt's.
* **zigbee2mqtt doesn't support it either**: open a pull request that adds your script as
  `crates/devices/definitions/<brand>/<model>.rhai`, with a test made from the messages you
  captured, and a line in [`docs/verified.yaml`](../verified.yaml) whose `origin` says where the
  definition comes from. The device list then marks the device as *Not in zigbee2mqtt*:

  ```yaml
  "SP-120": {date: 2026-12-20, verified: "paired", origin: "messages captured from the device"}
  ```

  (A port of zigbee2mqtt's definition has `origin: zigbee2mqtt`, one of a ZHA quirk `origin: zha`.)

  Use English names, values and descriptions, and zigbee2mqtt's usual ones where they exist
  (`e::contact()`, `e::battery()`), so that Home Assistant recognizes them. Consider also
  contributing it to zigbee-herdsman-converters, so that zigbee2mqtt users get it too.

Include in the issue or pull request:

* The model ID and manufacturer name.
* The debug log lines of what the device sends.
* What works and what doesn't.

## Differences from zigbee2mqtt

| zigbee2mqtt | zigbee2mqtt-rs |
|---|---|
| JavaScript external converters (`*.js`, `*.mjs`, `*.cjs`) | Rhai scripts (`*.rhai`); JavaScript files are ignored with a warning |
| `data/external_converters` | the same by default, `--external-devices DIR` to change it |
| invalid converter renamed to `.invalid` | the same |
| reloaded when saved through `bridge/request/converter/save` or the frontend's editor | the same |
| a converter that doesn't load is still written by `converter/save` | not written: the request fails with the error |
| new converter names end with `.js`, `.mjs` or `.cjs` | `.rhai`; a JavaScript name from the frontend is saved as `.rhai` |
| `bridge/devices` stays as it was after `converter/save` / `remove` | published again |
| `generate_external_definition` returns JavaScript | returns Rhai |
