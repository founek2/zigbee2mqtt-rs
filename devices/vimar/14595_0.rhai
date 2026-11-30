// Vimar 14595.0 — IoT connected dimmer mechanism 220-240V
// Port of the zigbee-herdsman-converters definition (src/devices/vimar.ts, "14595.0").

device(#{
    zigbee_model: ["DimmerSwitch_v1.0"],
    model: "14595.0",
    vendor: "Vimar",
    description: "IoT connected dimmer mechanism 220-240V",
    endpoints: #{ "default": 10 },

    extend: [
        light(#{ configure_reporting: true, power_on_behavior: false }),
    ],
});
