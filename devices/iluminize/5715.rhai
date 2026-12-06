// Iluminize 5715 — Zigbee micro smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5715").

device(#{
    zigbee_model: ["5715"],
    model: "5715",
    vendor: "Iluminize",
    description: "Zigbee micro smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::external_switch_type(),
        sunricher::minimum_pwm(),
    ],
});
