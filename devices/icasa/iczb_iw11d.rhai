// iCasa ICZB-IW11D — Zigbee AC dimmer
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-IW11D").

device(#{
    zigbee_model: ["ICZB-IW11D"],
    model: "ICZB-IW11D",
    vendor: "iCasa",
    description: "Zigbee AC dimmer",

    extend: [
        light(#{ configure_reporting: true }),
    ],
});
