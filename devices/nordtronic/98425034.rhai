// Nordtronic 98425034 — Zigbee din rail smart dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/nordtronic.ts, "98425034").

device(#{
    zigbee_model: ["DINDimZ 98425034"],
    model: "98425034",
    vendor: "Nordtronic",
    description: "Zigbee din rail smart dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
    ],
});
