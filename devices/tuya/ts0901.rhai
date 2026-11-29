// Tuya TS0901 — Battery powered light
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0901").

device(#{
    zigbee_model: ["TS0901"],
    model: "TS0901",
    vendor: "Tuya",
    description: "Battery powered light",

    extend: [
        battery(),
        light(),
    ],
});
