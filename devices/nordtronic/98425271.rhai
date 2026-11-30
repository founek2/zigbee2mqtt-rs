// Nordtronic 98425271 — Box Dimmer G2
// Port of the zigbee-herdsman-converters definition (src/devices/nordtronic.ts, "98425271").

device(#{
    zigbee_model: ["BoxDimZG2 98425271"],
    model: "98425271",
    vendor: "Nordtronic",
    description: "Box Dimmer G2",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
    ],
});
