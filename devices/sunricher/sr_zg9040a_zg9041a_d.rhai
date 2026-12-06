// Sunricher SR-ZG9040A/ZG9041A-D — Zigbee micro smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9040A/ZG9041A-D").

device(#{
    fingerprint: [
        #{ model_id: "HK-SL-DIM-A", manufacturer_name: "Sunricher", priority: 1 },
    ],
    model: "SR-ZG9040A/ZG9041A-D",
    vendor: "Sunricher",
    description: "Zigbee micro smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
        sunricher::external_switch_type(),
        sunricher::minimum_pwm(),
    ],
});
