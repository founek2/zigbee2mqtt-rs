// ADEO LDSENK02S — ENKI LEXMAN 16A EU smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "LDSENK02S").

device(#{
    zigbee_model: ["LDSENK02S"],
    model: "LDSENK02S",
    vendor: "ADEO",
    description: "ENKI LEXMAN 16A EU smart plug",

    extend: [
        on_off(),
        electricity_meter(),
    ],
});
