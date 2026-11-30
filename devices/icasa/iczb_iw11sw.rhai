// iCasa ICZB-IW11SW — Zigbee 3.0 AC switch
// Port of the zigbee-herdsman-converters definition (src/devices/icasa.ts, "ICZB-IW11SW").

device(#{
    zigbee_model: ["ICZB-IW11SW"],
    model: "ICZB-IW11SW",
    vendor: "iCasa",
    description: "Zigbee 3.0 AC switch",

    extend: [
        on_off(),
    ],
});
