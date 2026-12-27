// Multiterm ZC0101 — ZeeFan fan coil unit controller
// Port of the zigbee-herdsman-converters definition (src/devices/multiterm.ts, "ZC0101").

const ENDPOINTS = #{ silent_mode: 8, heating_cooling: 9, electric_valve: 10 };
const STATES = #{ silent_mode: ["inactive", "active"], heating_cooling: ["heating", "cooling"], electric_valve: ["off", "on"] };

device(#{
    zigbee_model: ["ZC0101", "ZeeFan"],
    model: "ZC0101",
    vendor: "Multiterm",
    description: "ZeeFan fan coil unit controller",
    multi_endpoint: true,

    exposes: [
        e::fan().with_state("fan_state").with_modes(["off", "low", "medium", "high", "on"]).with_label("Fan Control"),
        e::enum_("silent_mode", access::ALL, ["inactive", "active"]).with_category("config"),
        e::enum_("heating_cooling", access::ALL, ["heating", "cooling"]).with_label("Heating/Cooling").with_category("config"),
        e::enum_("electric_valve", access::ALL, ["off", "on"]).with_label("Electric Valve").with_category("config"),
    ],

    from_zigbee: [
        fz::fan(),
        #{ cluster: "genBinaryOutput", types: ["attributeReport", "readResponse"],
           convert: |msg, meta| #{ state: if msg.data.presentValue == 1 { msg.data.activeText } else { msg.data.inactiveText } } },
    ],
    to_zigbee: [
        // tz.fan_mode, with "on" as "high"
        #{ key: ["fan_mode", "fan_state"],
           convert_set: |key, value, meta| {
               let v = if js_string(value).to_lower() == "on" { "high" } else { value };
               tz::fan_mode().convert_set(key, v, meta)
           },
           convert_get: |key, meta| [zcl::read("hvacFanCtrl", ["fanMode"])] },
        #{ key: ["silent_mode", "heating_cooling", "electric_valve"],
           convert_set: |key, value, meta| {
               let states = global::STATES[key];
               // indexOf: -1 for a value that is not one of the states
               let index = -1;
               for i in 0..states.len() { if index < 0 && states[i] == js_string(value) { index = i; } }
               let state = #{};
               state[key] = value;
               #{ actions: [zcl::write("genBinaryOutput", 85, "bool", index, #{ endpoint: global::ENDPOINTS[key] })], state: state }
           },
           convert_get: |key, meta| [zcl::read("genBinaryOutput", ["presentValue", "activeText", "inactiveText", "description"], #{ endpoint: global::ENDPOINTS[key] })] },
    ],

    extend: [
        device_endpoints(#{ endpoints: [["8", 8], ["9", 9], ["10", 10]] }),
    ],

    configure: [
        zcl::bind("genBinaryOutput", #{ endpoint: 8 }),
        zcl::bind("hvacFanCtrl", #{ endpoint: 8 }),
        zcl::bind("genBinaryOutput", #{ endpoint: 9 }),
        zcl::bind("genBinaryOutput", #{ endpoint: 10 }),
    ],
});
