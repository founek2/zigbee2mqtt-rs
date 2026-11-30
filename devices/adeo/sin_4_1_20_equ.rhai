// ADEO SIN-4-1-20_EQU — Dry contact switch for central heating boilers
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "SIN-4-1-20_EQU").

device(#{
    zigbee_model: ["SIN-4-1-20_EQU"],
    model: "SIN-4-1-20_EQU",
    vendor: "ADEO",
    description: "Dry contact switch for central heating boilers",

    extend: [
        on_off(),
        commands_on_off(),
    ],
});
