// ADEO LDSENK02F — 10A/16A EU smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "LDSENK02F").

device(#{
    zigbee_model: ["LDSENK02F"],
    model: "LDSENK02F",
    vendor: "ADEO",
    description: "10A/16A EU smart plug",

    extend: [
        on_off(),
        electricity_meter(),
    ],
});
