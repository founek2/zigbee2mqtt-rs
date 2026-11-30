// ADEO LDSENK01F — 10A EU smart plug
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "LDSENK01F").

device(#{
    zigbee_model: ["LDSENK01F"],
    model: "LDSENK01F",
    vendor: "ADEO",
    description: "10A EU smart plug",

    extend: [
        on_off(),
    ],
});
