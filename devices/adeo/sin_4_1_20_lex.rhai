// ADEO SIN-4-1-20_LEX — ENKI LEXMAN 3680W single output relay
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "SIN-4-1-20_LEX").

device(#{
    zigbee_model: ["SIN-4-1-20_LEX"],
    model: "SIN-4-1-20_LEX",
    vendor: "ADEO",
    description: "ENKI LEXMAN 3680W single output relay",
    endpoints: #{ "default": 1 },

    extend: [
        on_off(),
    ],
});
