// ADEO SIN-4-1-21_EQU — Multifunction relay switch with metering
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "SIN-4-1-21_EQU").

device(#{
    zigbee_model: ["SIN-4-1-21_EQU"],
    model: "SIN-4-1-21_EQU",
    vendor: "ADEO",
    description: "Multifunction relay switch with metering",

    extend: [
        on_off(),
        electricity_meter(#{ cluster: "metering" }),
    ],
});
