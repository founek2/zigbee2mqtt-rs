// ADEO SIN-4-1-22_LEX — ENKI LEXMAN Access Control
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "SIN-4-1-22_LEX").

device(#{
    zigbee_model: ["SIN-4-1-22_LEX"],
    model: "SIN-4-1-22_LEX",
    vendor: "ADEO",
    description: "ENKI LEXMAN Access Control",

    extend: [
        on_off(),
    ],
});
