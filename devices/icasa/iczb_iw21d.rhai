// iCasa ICZB-IW21D — Zigbee AC dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-IW21D").

device(#{
    zigbee_model: ["ICZB-IW21D"],
    model: "ICZB-IW21D",
    vendor: "iCasa",
    description: "Zigbee AC dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::minimum_pwm(),
    ],
});
