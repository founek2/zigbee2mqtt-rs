// Vimar 14594 — Roller shutter with slat orientation and change-over relay
// Port of the zigbee-herdsman-converters definition (src/devices/vimar.ts, "14594").

device(#{
    zigbee_model: ["Window_Cov_v1.0"],
    model: "14594",
    vendor: "Vimar",
    description: "Roller shutter with slat orientation and change-over relay",

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::cover_position_tilt()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt()],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 10 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 10 }),
    ],
});
