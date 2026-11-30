// ADEO SIN-4-RS-20_LEX — Roller shutter controller (Leroy Merlin version)
// Port of the zigbee-herdsman-converters definition (src/devices/adeo.ts, "SIN-4-RS-20_LEX").

device(#{
    zigbee_model: ["SIN-4-RS-20_LEX"],
    model: "SIN-4-RS-20_LEX",
    vendor: "ADEO",
    description: "Roller shutter controller (Leroy Merlin version)",

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    configure: [
        zcl::bind("genPowerCfg", #{ endpoint: 1 }),
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionTiltPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
