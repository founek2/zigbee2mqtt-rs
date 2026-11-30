// Namron 4512747 — Curtain motor controller
// Port of the zigbee-herdsman-converters definition (src/devices/namron.ts, "4512747").

device(#{
    zigbee_model: ["4512747"],
    model: "4512747",
    vendor: "Namron",
    description: "Curtain motor controller",

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
