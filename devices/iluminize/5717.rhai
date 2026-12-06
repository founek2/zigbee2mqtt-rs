// Iluminize 5717 — Zigbee din rail smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/iluminize.ts, "5717").

device(#{
    zigbee_model: ["5717"],
    model: "5717",
    vendor: "Iluminize",
    description: "Zigbee din rail smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::external_switch_type(),
        sunricher::minimum_pwm(),
    ],
});
