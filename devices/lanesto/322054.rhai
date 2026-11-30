// Lanesto 322054 — Dimmable led driver
// Port of the zigbee-herdsman-converters definition (src/devices/lanesto.ts, "322054").

device(#{
    zigbee_model: ["FB56-ZBW14LF1.4", "RH0039", "AG0002"],
    model: "322054",
    vendor: "Lanesto",
    description: "Dimmable led driver",

    extend: [
        light(),
    ],
});
