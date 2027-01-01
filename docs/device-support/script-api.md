---
description: "Reference of the Rhai device script API of zigbee2mqtt-rs: definitions, converters, exposes and the helpers ported from zigbee-herdsman-converters."
---

# Device script API

Every device zigbee2mqtt-rs supports is described by a script in [Rhai](https://rhai.rs), a definition. The
scripts follow zigbee-herdsman-converters, so a zigbee2mqtt definition translates almost line by line. Common
features (on/off, lights, batteries, Tuya datapoints, ...) are ready-made building blocks written in Rust, and the
script puts them together.

* The built-in definitions are in [`crates/devices/definitions/`](../../crates/devices/definitions/), one file per
  device (`sonoff/snzb_02ld.rhai`). They are the best examples.
* Your own go into the external definitions directory. How to write, load and test one:
  [Support new devices](support-new-devices.md).
* Every function, mapped to its zigbee-herdsman-converters name:
  [`rhai-api.md`](../../.claude/skills/migrate-converter/references/rhai-api.md).

## A definition

A script calls `device(#{ ... })` once:

```rhai
// Acme SP-120: plug with power monitoring
device(#{
    zigbee_model: ["SP-120"],
    model: "SP-120",
    vendor: "Acme",
    description: "Smart plug with power monitoring",

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "electrical" }),
    ],
    exposes: [
        e::enum_("mode", access::ALL, ["comfort", "eco"]).with_description("Operating mode"),
    ],
    from_zigbee: [ /* converters from Zigbee messages to state */ ],
    to_zigbee: [ /* converters from /set and /get to Zigbee requests */ ],
    configure: [ zcl::bind("genOnOff"), zcl::report("genOnOff", "onOff", 0, 3600, 0) ],
});
```

| Key | Holds | zigbee-herdsman-converters |
|---|---|---|
| `zigbee_model` | model IDs that match | `zigbeeModel` |
| `fingerprint` | `#{ model_id, manufacturer_name }` maps that match | `fingerprint` |
| `model`, `vendor`, `description` | what the web UI shows | same |
| `white_label` | other brands of the same device, `#{ vendor, model, description, fingerprint }` | `whiteLabel` |
| `extend` | [ready-made features](#extends) | `extend` |
| `exposes` | [features](#exposes) not coming from an extend; a closure `\|device, options\| [..]` when they depend on the device | `exposes` |
| `options` | extra device options | `options` |
| `from_zigbee`, `to_zigbee` | [converters](#converters) | `fromZigbee`, `toZigbee` |
| `configure` | [actions](#actions) run when the device is configured | `configure` |
| `version` | the definition's version (`"0.0.0"` when left out): a device configured with another version is configured again, unless the version is `"0.0.0"` | `version` |
| `endpoints` | endpoint names, `[["l1", 1], ["l2", 2]]` | `endpoint` |
| `ota` | `true` when the device can be [updated](../guide/ota.md) | `ota` |
| `poll` | actions repeated on an interval, `#{ interval, option, actions }` | polling in `onEvent` |
| `on_event` | actions on `deviceAnnounce`, `deviceJoined`, ... | `onEvent` |
| `override_ha_discovery_payload` | `\|payload, options\| { ..; payload }`: changes each Home Assistant discovery payload, returns it | `meta.overrideHaDiscoveryPayload` |

`zigbee_model`, `fingerprint` and `model` are read without running the script, so they must be plain values: no
variables or function calls.

## Exposes

Exposes describe what the device has, for the web UI and Home Assistant. They are under `e::`, with herdsman's names:

```rhai
exposes: [
    e::temperature(),
    e::battery(),
    e::numeric("auto_off", access::ALL).with_unit("min").with_value_min(0).with_value_max(120),
    e::binary("led_indicator", access::ALL, "ON", "OFF").with_category("config"),
    e::enum_("mode", access::STATE_SET, ["comfort", "eco"]),
],
```

`access::` is `STATE`, `SET`, `GET`, `STATE_SET`, `STATE_GET` or `ALL`. The builders are herdsman's in snake case
(`with_description`, `with_unit`, `with_label`, `with_preset`, ...).

## Extends

An extend brings exposes, converters and reporting for one feature:

* Switches and lights: `on_off`, `light`, `window_covering`.
* Sensors: `battery`, `temperature`, `humidity`, `occupancy`, `illuminance`, `ias_zone_alarm` (contact, water leak,
  smoke), `electricity_meter`, `gas_meter`.
* Any single attribute: `binary`, `numeric`, `enum_lookup`, also on a manufacturer cluster.
* `custom_cluster` declares a cluster zigbee-herdsman doesn't know; `identify`, `bind_cluster`, `link_quality`, ...

Vendor features are in modules named after the vendor: `tuya::`, `lumi::`, `sonoff::`, `ikea::`, `legrand::`,
`shelly::`, `somfy::`, `sunricher::`, `develco::`, `schneider_electric::`. Tuya datapoint devices are covered in
[Support new devices](support-new-devices.md#tuya-datapoint-devices).

## Converters

zigbee-herdsman-converters' converters are under `fz::` and `tz::` (`fz::on_off()`, `tz::power_on_behavior()`).
Your own are maps with a closure.

**From Zigbee:** gets a message and returns the state to publish, or `()` for nothing.

```rhai
#{ cluster: "genOnOff", types: ["attributeReport", "readResponse"],
   convert: |msg, meta| #{ mode: if msg.data["32770"] == 1 { "eco" } else { "comfort" } } }
```

* `msg`: `cluster`, `type`, `endpoint`, `endpoint_name`, `data` (attributes by name, unknown ones by their ID as a
  string), `linkquality`. The types are zigbee-herdsman's: `attributeReport`, `readResponse`, `write` and `read`
  (the device writes or reads attributes of the coordinator; a read's `data` has the names it asks for, each `()`),
  `command<Name>` and `raw`. An attribute whose value means "invalid" (such as 0x8000 from a temperature sensor without
  its probe) is the float `NaN`, as zigbee-herdsman gives it to zigbee2mqtt's converters: arithmetic with it gives
  `NaN`, comparisons are false, and a `NaN` property is published as `null`.
* `meta`: `state` (current state), `options` (device options), `device` (`ieee_address`, `model_id`,
  `manufacturer_name`, `sw_build_id`, ...).

**To Zigbee:** handles keys of `/set` and `/get` (a map without `key` handles every key the converters before it
don't). `convert_set` returns the actions to send and the state to
publish; `convert_get` returns actions.

```rhai
#{ key: ["mode"],
   convert_set: |key, value, meta| {
       let v = get_from_lookup(value, #{ comfort: 0, eco: 1 });
       #{ actions: [zcl::write("genOnOff", 0x8002, "enum8", v)], state: #{ mode: value } }
   },
   convert_get: |key, meta| [zcl::read("genOnOff", [0x8002])] }
```

Converters only describe the work; zigbee2mqtt-rs sends it after the converter returns.

## Actions

| Action | Does |
|---|---|
| `zcl::read(cluster, [attributes])` | reads attributes |
| `zcl::write(cluster, attribute, type, value)` | writes an attribute with its ZCL data type (`"uint8"`, `"enum8"`, `"bool"`, ...) |
| `zcl::command(cluster, command, #{ parameters })` | sends a cluster command by name |
| `zcl::bind(cluster)` | binds the cluster to the coordinator |
| `zcl::report(cluster, attribute, min, max, change)` | configures reporting |
| `zcl::report(cluster, [#{ attribute, min, max, change }, ..])` | configures reporting of several attributes in one request |
| `zcl::wait(ms)` | pauses before the next action |
| `zcl::optional(action)` | an action whose failure is ignored |

Each takes an optional last map: `#{ endpoint: 2, manufacturer_code: 0x1234, disable_response: true }`. Attributes
and clusters can be given by name or by number.

The reporting helpers of zigbee2mqtt (`reporting.batteryVoltage(endpoint)`, ...) are `reporting::battery_voltage()`
and so on, the name in snake case, with zigbee2mqtt's intervals and reportable change. The battery helpers also read
the attribute. An optional map gives the endpoint and replaces the values: `reporting::temperature(#{ endpoint: 2,
min: 60, change: 50 })`. Each returns a list of actions, which goes into `configure` like one action.

## Helpers

| Function | Does |
|---|---|
| `log_debug(text)`, `log_info`, `log_warning`, `log_error` | write to the log |
| `json_stringify(value)` | a map or array as text |
| `get_from_lookup(value, #{ .. })` | looks a value up, with herdsman's error for an unknown one |
| `store_get(meta, key)`, `store_put(meta, key, value)`, `store_clear(meta, key)` | keep values per device between messages (cleared when it leaves or at a restart) |
| `precision_round(value, digits)`, `to_number(value)` | numbers as herdsman rounds and parses them |
| `battery_voltage_to_percentage(mv, "3V_2100")` | herdsman's battery curves |
| `js_string(value)`, `text.pad_start(width, "0")` | a number as JavaScript writes it (`8`, not `8.0`); a text padded in front to a width |
| `date_now()`, `date_iso()` | the current time |

## Rhai tips

* Rhai keywords get a trailing underscore: `e::switch_()`, `e::enum_()`.
* Constants defined at the top of a script aren't visible inside closures. Use a literal or a function that returns
  the value.
* Integer division truncates: `5 / 2 == 2`. Write `5.0 / 2` for a decimal result.
* A missing map key is `()`. Test it with `"key" in map` or `type_of(x) == "()"`.

::: details How definitions are loaded
At startup only an index (model IDs, fingerprints) is built: read from the built-in scripts' text when
zigbee2mqtt-rs is compiled, and by running your own scripts, so an error in one shows right away. A script is
compiled when a device needs it. A device is matched like in zigbee-herdsman-converters: fingerprints before model
IDs, then a white label with a matching fingerprint. Your own definition wins over a built-in one.

`/set` is handled like in zigbee2mqtt: `state` and `brightness` first (`state: OFF` last), a converter handling
several keys runs once, and the new state is published once. Exposes, calibration and precision options follow
herdsman's rules.
:::
