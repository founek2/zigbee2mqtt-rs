// Lonsonho 4000116784070 — Smart plug EU
// Port of the zigbee-herdsman-converters definition (src/devices/lonsonho.ts, "4000116784070").

device(#{
    zigbee_model: ["Plug_01"],
    model: "4000116784070",
    vendor: "Lonsonho",
    description: "Smart plug EU",

    extend: [
        on_off(),
    ],
});
