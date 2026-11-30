// LED-Trading HK-LN-DIM-A — Zigbee AC phase-cut dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/led_trading.ts, "HK-LN-DIM-A").

device(#{
    zigbee_model: ["HK-LN-DIM-A"],
    model: "HK-LN-DIM-A",
    vendor: "LED-Trading",
    description: "Zigbee AC phase-cut dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
