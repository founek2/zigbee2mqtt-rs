// Aeotec ZGA004 — Pico shutter
// Port of the zigbee-herdsman-converters definition (src/devices/aeotec.ts, "ZGA004").

device(#{
    zigbee_model: ["ZGA004"],
    model: "ZGA004",
    vendor: "Aeotec",
    description: "Pico shutter",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4], ["5", 5]], multi_endpoint_skip: ["position", "tilt", "state"] }),
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
        identify(),
        window_covering(#{ controls: ["lift", "tilt"] }),
        commands_window_covering(#{ endpoint_names: ["3"] }),
        commands_on_off(#{ endpoint_names: ["4", "5"] }),
        commands_level_ctrl(#{ endpoint_names: ["4", "5"] }),
    ],
});
