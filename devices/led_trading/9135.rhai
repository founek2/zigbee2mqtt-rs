// LED-Trading 9135 — Curtain motor controller
// Port of the zigbee-herdsman-converters definition (src/devices/led_trading.ts, "9135").

device(#{
    zigbee_model: ["HK-ZCC-ZLL-A"],
    model: "9135",
    vendor: "LED-Trading",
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
