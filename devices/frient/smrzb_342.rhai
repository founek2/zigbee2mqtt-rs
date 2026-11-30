// Frient SMRZB-342 — Smart DIN Relay 2
// Port of the zigbee-herdsman-converters definition (src/devices/frient.ts, "SMRZB-342").

device(#{
    zigbee_model: ["SMRZB-342"],
    model: "SMRZB-342",
    vendor: "Frient",
    description: "Smart DIN Relay 2",
    ota: true,
    endpoints: #{ "default": 2 },

    extend: [
        on_off(#{ power_on_behavior: false, configure_reporting: false }),
        electricity_meter(#{ voltage: #{ divisor: 100, multiplier: 1 }, current: #{ divisor: 1000, multiplier: 1 }, power: #{ divisor: 1, multiplier: 1 }, energy: #{ divisor: 1000, multiplier: 1 } }),
        numeric(#{ name: "device_temperature", cluster: "genDeviceTempCfg", attribute: "currentTemperature", reporting: false, description: "Temperature of the device", unit: "°C", access: "STATE_GET", entity_category: "diagnostic" }),
    ],
});
