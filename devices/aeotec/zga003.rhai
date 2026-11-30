// Aeotec ZGA003 — Pico switch duo with power meter
// Port of the zigbee-herdsman-converters definition (src/devices/aeotec.ts, "ZGA003").

device(#{
    zigbee_model: ["ZGA003"],
    model: "ZGA003",
    vendor: "Aeotec",
    description: "Pico switch duo with power meter",

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3], ["4", 4]] }),
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
        identify(),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2"] }),
        electricity_meter(#{ endpoint_names: ["1", "2"] }),
        commands_on_off(#{ endpoint_names: ["3", "4"] }),
        commands_level_ctrl(#{ endpoint_names: ["3", "4"] }),
    ],
});
