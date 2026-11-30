// Envilar 7848 — Dimmable LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "7848").

device(#{
    zigbee_model: ["7848"],
    model: "7848",
    vendor: "Envilar",
    description: "Dimmable LED driver",

    extend: [
        light(),
    ],
});
