// PirogovX ZB-MIDEA-AC — Zigbee air conditioner controller for Midea / Royal Clima / Hommyn / Neoline (ESP32-H2/C6)
// Port of the zigbee-herdsman-converters definition (src/devices/pirogovx.ts, "ZB-MIDEA-AC").

const MODES = ["off", "auto", "cool", "heat", "dry", "fan_only"];
const FANS = ["auto", "low", "medium", "high", "quiet"];
const SWINGS = ["off", "horizontal", "vertical", "both"];
const PRESETS = ["none", "sleep", "turbo"];

// `names[id] ?? fallback`
fn name_of(names, id, fallback) {
    if is_integer(id) && id >= 0 && id < names.len() { names[id] } else { fallback }
}

// a setting written as its index in `names` (uint8)
fn lookup_setting(key, attribute, names) {
    #{ key: [key],
       convert_set: |key, value, meta| {
           let name = js_string(value);
           let id = -1;
           for i in 0..names.len() { if names[i] == name { id = i; } }
           if id < 0 { throw `Unsupported ${key} ${name}`; }
           let state = #{};
           state[key] = name;
           #{ actions: [zcl::write("genAnalogInput", attribute, "uint8", id)], state: state }
       },
       convert_get: |key, meta| [zcl::read("genAnalogInput", [attribute])] }
}

device(#{
    fingerprint: [
        #{ model_id: "ZB-MIDEA-AC", manufacturer_name: "PirogovX" },
    ],
    model: "ZB-MIDEA-AC",
    vendor: "PirogovX",
    description: "Zigbee air conditioner controller for Midea / Royal Clima / Hommyn / Neoline (ESP32-H2/C6)",

    exposes: [
        e::climate().with_setpoint("occupied_heating_setpoint", 16, 30, 1, access::STATE_SET).with_local_temperature(access::STATE_GET, "Current temperature measured on the device").with_system_mode(["off", "auto", "cool", "heat", "dry", "fan_only"], access::STATE_SET, "Mode of this device"),
        e::enum_("fan_mode", access::STATE_SET, ["auto", "low", "medium", "high", "quiet"]).with_description("Fan speed"),
        e::enum_("swing_mode", access::STATE_SET, ["off", "horizontal", "vertical", "both"]).with_description("Swing mode"),
        e::enum_("preset", access::STATE_SET, ["none", "sleep", "turbo"]).with_description("Preset mode"),
        e::binary("display", access::STATE_SET, "ON", "OFF").with_description("AC display and beep control"),
        e::numeric("outdoor_temperature", access::STATE).with_unit("°C").with_description("Outdoor unit temperature"),
        e::text("firmware_version", access::STATE).with_description("AC controller firmware version"),
    ],

    from_zigbee: [
        // the controller's own attributes on genAnalogInput (0xf000 to 0xf009)
        #{ cluster: "genAnalogInput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| {
               let d = msg.data;
               let result = #{};
               if d["61440"] != () { result.state = if js_truthy(d["61440"]) { "ON" } else { "OFF" }; }
               if d["61441"] != () { result.system_mode = name_of(global::MODES, d["61441"], "auto"); }
               if d["61442"] != () { result.fan_mode = name_of(global::FANS, d["61442"], "auto"); }
               if d["61443"] != () { result.swing_mode = name_of(global::SWINGS, d["61443"], "off"); }
               if d["61444"] != () { result.preset = name_of(global::PRESETS, d["61444"], "none"); }
               if d["61445"] != () { result.display = if js_truthy(d["61445"]) { "ON" } else { "OFF" }; }
               if d["61446"] != () { result.local_temperature = d["61446"]; }
               if d["61447"] != () { result.outdoor_temperature = d["61447"]; }
               if d["61448"] != () { result.occupied_heating_setpoint = d["61448"]; }
               if d["61449"] != () { result.firmware_version = d["61449"]; }
               result
           } },
        fz::thermostat(),
    ],
    to_zigbee: [
        #{ key: ["state"],
           convert_set: |key, value, meta| {
               let on = value == "ON" || value == true;
               #{ actions: [zcl::write("genAnalogInput", 0xf000, "bool", on)], state: #{ state: if on { "ON" } else { "OFF" }, system_mode: if on { "cool" } else { "off" } } }
           } },
        tz::thermostat_system_mode(),
        tz::thermostat_occupied_heating_setpoint(),
        lookup_setting("fan_mode", 0xf002, global::FANS),
        lookup_setting("swing_mode", 0xf003, global::SWINGS),
        lookup_setting("preset", 0xf004, global::PRESETS),
        #{ key: ["display"],
           convert_set: |key, value, meta| {
               let enabled = value == "ON" || value == true;
               #{ actions: [zcl::write("genAnalogInput", 0xf005, "bool", enabled)], state: #{ display: if enabled { "ON" } else { "OFF" } } }
           },
           convert_get: |key, meta| [zcl::read("genAnalogInput", [0xf005])] },
    ],

    configure: [
        zcl::bind("genAnalogInput", #{ endpoint: 1 }),
        // optional: it may fail on some coordinators
        zcl::optional(zcl::bind("hvacThermostat", #{ endpoint: 1 })),
    ],
});
