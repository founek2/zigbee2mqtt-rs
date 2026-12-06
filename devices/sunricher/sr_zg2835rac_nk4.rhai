// Sunricher SR-ZG2835RAC-NK4 — 4-Key zigbee rotary & push button smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2835RAC-NK4").

device(#{
    zigbee_model: ["ZG2837RAC-K4"],
    model: "SR-ZG2835RAC-NK4",
    vendor: "Sunricher",
    description: "4-Key zigbee rotary & push button smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        commands_scenes(),
        sunricher::minimum_pwm(),
    ],
});
