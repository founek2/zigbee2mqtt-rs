// Nordtronic 98425031 — Box Dimmer 2.0
// Port of the zigbee-herdsman-converters definition (src/devices/nordtronic.ts, "98425031").

device(#{
    zigbee_model: ["BoxDIM2 98425031", "98425031", "BoxDIMZ 98425031"],
    model: "98425031",
    vendor: "Nordtronic",
    description: "Box Dimmer 2.0",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
