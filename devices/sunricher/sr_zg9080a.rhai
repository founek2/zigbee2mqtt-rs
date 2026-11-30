// Sunricher SR-ZG9080A — Curtain motor controller
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9080A").

device(#{
    zigbee_model: ["HK-ZCC-A"],
    model: "SR-ZG9080A",
    vendor: "Sunricher",
    description: "Curtain motor controller",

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
