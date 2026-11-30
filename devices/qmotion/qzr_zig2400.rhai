// Qmotion QZR-ZIG2400 — 5 channel remote
// Port of the zigbee-herdsman-converters definition (src/devices/qmotion.ts, "QZR-ZIG2400").

device(#{
    zigbee_model: ["Rollershade QdR"],
    model: "QZR-ZIG2400",
    vendor: "Qmotion",
    description: "5 channel remote",

    exposes: [
        e::action(["identify"]),
        e::numeric("position", access::STATE),
    ],

    from_zigbee: [fz::identify(), fz::cover_position_tilt()],
});
