// ADEO LDSENK01S — 10A EU smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "LDSENK01S").

device(#{
    zigbee_model: ["LDSENK01S"],
    model: "LDSENK01S",
    vendor: "ADEO",
    description: "10A EU smart plug",

    extend: [
        on_off(),
    ],
});
