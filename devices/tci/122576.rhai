// TCI 122576 — Direct current wireless dimmable electronic drivers with DIP-SWITCH
// Port of the zigbee-herdsman-converters definition (src/devices/tci.ts, "122576").

device(#{
    zigbee_model: ["PROFESSIONALE ZB3"],
    model: "122576",
    vendor: "TCI",
    description: "Direct current wireless dimmable electronic drivers with DIP-SWITCH",

    extend: [
        light(),
    ],
});
