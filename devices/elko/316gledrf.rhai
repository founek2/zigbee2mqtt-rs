// ELKO 316GLEDRF — Zigbee in-wall smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/elko.ts, "316GLEDRF").

device(#{
    zigbee_model: ["ElkoDimmerZHA"],
    model: "316GLEDRF",
    vendor: "ELKO",
    description: "Zigbee in-wall smart dimmer",
    disable_default_response: true,

    extend: [
        light(#{ configure_reporting: true, power_on_behavior: false, effect: false }),
    ],
});
