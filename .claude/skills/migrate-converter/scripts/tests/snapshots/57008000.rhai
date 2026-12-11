// Insta 57008000 — Blinds actor with lift/tilt calibration & with with inputs for wall switches
// Port of the zigbee-herdsman-converters definition (src/devices/insta.ts, "57008000").

device(#{
    zigbee_model: ["NEXENTRO Blinds Actuator", "Generic UP Device"],
    model: "57008000",
    vendor: "Insta",
    description: "Blinds actor with lift/tilt calibration & with with inputs for wall switches",
    ota: true,
    endpoints: #{ "default": 6 },

    exposes: [
        e::cover().with_position().with_tilt(),
    ],

    from_zigbee: [fz::cover_position_tilt(), fz::command_cover_open(), fz::command_cover_close(), fz::command_cover_stop()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    configure: [
        zcl::wait(10000),
        zcl::bind("closuresWindowCovering", #{ endpoint: 6 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 7 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 6 }),
        zcl::report("closuresWindowCovering", "currentPositionTiltPercentage", 1, 65000, 1, #{ endpoint: 6 }),
        zcl::set_power_source("Mains (single phase)"),
    ],
});
