// iCasa ICZB-R11D — Zigbee AC dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-R11D").

device(#{
    zigbee_model: ["ICZB-R11D"],
    model: "ICZB-R11D",
    vendor: "iCasa",
    description: "Zigbee AC dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
