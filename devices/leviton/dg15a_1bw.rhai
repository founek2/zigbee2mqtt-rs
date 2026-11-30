// Leviton DG15A-1BW — Indoor Decora smart Zigbee 3.0 certified plug-in outlet
// Port of the zigbee-herdsman-converters definition (src/devices/leviton.ts, "DG15A-1BW").

device(#{
    zigbee_model: ["DG15A"],
    model: "DG15A-1BW",
    vendor: "Leviton",
    description: "Indoor Decora smart Zigbee 3.0 certified plug-in outlet",

    extend: [
        on_off(),
    ],
});
