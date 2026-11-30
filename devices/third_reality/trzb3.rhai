// Third Reality TRZB3 — Roller blind motor
// Port of the zigbee-herdsman-converters definition (src/devices/third_reality.ts, "TRZB3").

device(#{
    zigbee_model: ["TRZB3"],
    model: "TRZB3",
    vendor: "Third Reality",
    description: "Roller blind motor",

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    extend: [
        battery(),
    ],
});
