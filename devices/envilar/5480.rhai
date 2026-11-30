// Envilar 5480 — Zigbee CV dimmable LED driver
// Port of the zigbee-herdsman-converters definition (src/devices/envilar.ts, "5480").

device(#{
    zigbee_model: ["5480"],
    model: "5480",
    vendor: "Envilar",
    description: "Zigbee CV dimmable LED driver",

    extend: [
        light(),
    ],
});
