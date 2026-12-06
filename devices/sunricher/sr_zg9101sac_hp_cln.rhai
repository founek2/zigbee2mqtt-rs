// Sunricher SR-ZG9101SAC-HP-CLN — Zigbee micro smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9101SAC-HP-CLN").

device(#{
    zigbee_model: ["HK-SL-DIM-CLN"],
    model: "SR-ZG9101SAC-HP-CLN",
    vendor: "Sunricher",
    description: "Zigbee micro smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        sunricher::external_switch_type(),
        sunricher::minimum_pwm(),
    ],
});
