// Nordtronic 98424072 — Zigbee rotary dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/nordtronic.ts, "98424072").

device(#{
    zigbee_model: ["RotDIM2 98424072", "98424072", "RotDIMZ 98424072"],
    model: "98424072",
    vendor: "Nordtronic",
    description: "Zigbee rotary dimmer",

    extend: [
        light(#{ configure_reporting: true }),
        electricity_meter(),
    ],
});
