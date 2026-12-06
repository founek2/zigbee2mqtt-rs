// Sunricher SR-ZG9041A-R — Zigbee smart relay module
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9041A-R").

device(#{
    zigbee_model: ["ZG9100B-5A"],
    model: "SR-ZG9041A-R",
    vendor: "Sunricher",
    description: "Zigbee smart relay module",

    extend: [
        on_off(#{ power_on_behavior: false }),
        electricity_meter(),
        sunricher::external_switch_type(),
    ],
});
