// iCasa ICZB-R12D — Zigbee AC dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-R12D").

device(#{
    zigbee_model: ["ICZB-R12D"],
    model: "ICZB-R12D",
    vendor: "iCasa",
    description: "Zigbee AC dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
