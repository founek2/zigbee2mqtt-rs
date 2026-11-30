// Samotech SM308 — Zigbee AC in wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/samotech.ts, "SM308").

device(#{
    zigbee_model: ["SM308"],
    model: "SM308",
    vendor: "Samotech",
    description: "Zigbee AC in wall switch",

    extend: [
        on_off(),
    ],
});
