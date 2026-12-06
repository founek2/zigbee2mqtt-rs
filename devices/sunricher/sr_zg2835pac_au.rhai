// Sunricher SR-ZG2835PAC-AU — Zigbee push button smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2835PAC-AU").

device(#{
    zigbee_model: ["HK-SL-DIM-AU-K-A"],
    model: "SR-ZG2835PAC-AU",
    vendor: "Sunricher",
    description: "Zigbee push button smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        sunricher::external_switch_type(),
        electricity_meter(),
        sunricher::minimum_pwm(),
    ],
});
