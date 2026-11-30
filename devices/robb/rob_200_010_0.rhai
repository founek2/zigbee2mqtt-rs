// ROBB ROB_200-010-0 — Zigbee curtain motor controller
// Port of the zigbee-herdsman-converters definition (src/devices/robb.ts, "ROB_200-010-0").

device(#{
    zigbee_model: ["Motor Controller", "ROB_200-010-0"],
    model: "ROB_200-010-0",
    vendor: "ROBB",
    description: "Zigbee curtain motor controller",

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::cover_position_tilt(#{ cover_inverted: true })],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt(#{ cover_inverted: true })],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
