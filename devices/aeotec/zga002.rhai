// Aeotec ZGA002 — Pico switch with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/aeotec.ts, "ZGA002").

device(#{
    zigbee_model: ["ZGA002"],
    model: "ZGA002",
    vendor: "Aeotec",
    description: "Pico switch with power meter",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]], multi_endpoint_skip: ["state", "voltage", "power", "current", "energy"] }),
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
        identify(),
        on_off(#{ power_on_behavior: false }),
        electricity_meter(),
        commands_on_off(#{ endpoint_names: ["2", "3"] }),
        commands_level_ctrl(#{ endpoint_names: ["2", "3"] }),
    ],
});
