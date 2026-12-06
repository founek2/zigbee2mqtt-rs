// Sunricher SR-ZG2835RAC-UK — Push compatible zigBee knob smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG2835RAC-UK").

device(#{
    zigbee_model: ["HK-SL-DIM-UK"],
    model: "SR-ZG2835RAC-UK",
    vendor: "Sunricher",
    description: "Push compatible zigBee knob smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::external_switch_type(),
        sunricher::minimum_pwm(),
    ],
});
