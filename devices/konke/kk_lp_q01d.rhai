// Konke KK-LP-Q01D — Light years switch 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/konke.ts, "KK-LP-Q01D").

device(#{
    zigbee_model: ["3AFE292000068621"],
    model: "KK-LP-Q01D",
    vendor: "Konke",
    description: "Light years switch 1 gang",

    extend: [
        on_off(),
    ],
});
