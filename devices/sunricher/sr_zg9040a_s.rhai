// Sunricher SR-ZG9040A-S — Zigbee AC phase-cut dimmer single-line
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9040A-S").

device(#{
    zigbee_model: ["SR-ZG9040A-S"],
    model: "SR-ZG9040A-S",
    vendor: "Sunricher",
    description: "Zigbee AC phase-cut dimmer single-line",

    extend: [
        light(#{ configure_reporting: true }),
        sunricher::minimum_pwm(),
    ],
});
