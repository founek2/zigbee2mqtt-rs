// Sunricher HK-SL-DIM-US-A — Keypad smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "HK-SL-DIM-US-A").

device(#{
    zigbee_model: ["HK-SL-DIM-US-A"],
    model: "HK-SL-DIM-US-A",
    vendor: "Sunricher",
    description: "Keypad smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::minimum_pwm(),
    ],
});
