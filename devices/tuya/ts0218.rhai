// Tuya TS0218 — Button
// Port of the zigbee-herdsman-converters definition (src/devices/tuya.ts, "TS0218").

device(#{
    zigbee_model: ["TS0218"],
    model: "TS0218",
    vendor: "Tuya",
    description: "Button",

    exposes: [
        e::battery(),
        e::action(["click"]),
    ],

    from_zigbee: [fz::command_emergency(), fz::battery()],
});
