// Tuya TT001ZAV20 — Temperature & humidity sensor
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TT001ZAV20").

device(#{
    zigbee_model: ["RH3052"],
    model: "TT001ZAV20",
    vendor: "Tuya",
    description: "Temperature & humidity sensor",

    exposes: [
        e::humidity(),
        e::temperature(),
        e::battery(),
    ],

    from_zigbee: [fz::humidity(), fz::temperature(), fz::battery()],
});
