// Leviton DL15S-1BZ — Lumina RF 15A switch, 120/277V
// Port of the zigbee-herdsman-converters definition (src/devices/leviton.ts, "DL15S-1BZ").

device(#{
    zigbee_model: ["DL15S"],
    model: "DL15S-1BZ",
    vendor: "Leviton",
    description: "Lumina RF 15A switch, 120/277V",

    extend: [
        on_off(),
    ],
});
