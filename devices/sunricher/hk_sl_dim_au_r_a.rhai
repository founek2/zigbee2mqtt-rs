// Sunricher HK-SL-DIM-AU-R-A — Zigbee knob smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "HK-SL-DIM-AU-R-A").

device(#{
    zigbee_model: ["HK-SL-DIM-AU-R-A"],
    model: "HK-SL-DIM-AU-R-A",
    vendor: "Sunricher",
    description: "Zigbee knob smart dimmer",

    extend: [
        identify(),
        electricity_meter(),
        light(#{ configure_reporting: true }),
        sunricher::external_switch_type(),
        sunricher::minimum_pwm(),
    ],
});
