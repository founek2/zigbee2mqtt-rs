// Aqara ZNMHLDJ01LM — Smart vertical blinds motor H1
// Port of the zigbee-herdsman-converters definition (src/devices/lumi.ts, "ZNMHLDJ01LM").

device(#{
    zigbee_model: ["lumi.curtain.acn011"],
    model: "ZNMHLDJ01LM",
    vendor: "Aqara",
    description: "Smart vertical blinds motor H1",

    extend: [
        lumi::manu_specific_cluster(),
        identify(),
        window_covering(#{ controls: ["lift", "tilt"], cover_inverted: true }),
        binary(#{ name: "manual_open_close", value_on: ["ON", 0], value_off: ["OFF", 1], cluster: "manuSpecificLumi", attribute: "curtainHandOpen", description: "Gently pull to open/close the curtain automatically", manufacturer_code: 4447, access: "ALL", entity_category: "config" }),
        enum_lookup(#{ name: "status", lookup: [["closing", 0], ["opening", 1], ["stopped", 2], ["blocked", 3]], cluster: "manuSpecificLumi", attribute: #{ id: 1057, type: 32 }, description: "Current status of the curtain (Opening, Closing, Stopped, Blocked)", manufacturer_code: 4447, access: "STATE_GET", entity_category: "diagnostic" }),
        enum_lookup(#{ name: "last_manual_operation", lookup: [["open", 1], ["close", 2], ["stop", 3]], cluster: "manuSpecificLumi", attribute: #{ id: 1061, type: 32 }, description: "Last triggered manual operation", manufacturer_code: 4447, access: "STATE_GET", entity_category: "diagnostic" }),
        numeric(#{ name: "traverse_time", cluster: "manuSpecificLumi", attribute: #{ id: 1027, type: 32 }, description: "Time in seconds to get from one end to another", manufacturer_code: 4447, access: "STATE_GET", unit: "sec", entity_category: "diagnostic" }),
        enum_lookup(#{ name: "calibration_status", lookup: [["not_calibrated", 0], ["half_calibrated", 1], ["fully_calibrated", 2]], cluster: "manuSpecificLumi", attribute: #{ id: 1062, type: 32 }, description: "Calibration status of the curtain (Not calibrated, Half calibrated, Fully calibrated)", manufacturer_code: 4447, access: "STATE_GET", entity_category: "diagnostic" }),
        binary(#{ name: "calibrated", value_on: [true, 1], value_off: [false, 0], cluster: "manuSpecificLumi", attribute: "curtainCalibrated", description: "Indicates if this device is calibrated", manufacturer_code: 4447, access: "STATE_GET", entity_category: "diagnostic" }),
        enum_lookup(#{ name: "identify_beep", lookup: [["off", 0], ["short", 1], ["long", 2]], cluster: "manuSpecificLumi", attribute: #{ id: 1028, type: 32 }, description: "Device will beep for chosen time duration", manufacturer_code: 4447, access: "ALL", entity_category: "config" }),
    ],
});
