// Niko 552-72301 — Connectable motor control
// Port of the zigbee-herdsman-converters definition (src/devices/niko.ts, "552-72301").

device(#{
    zigbee_model: ["Connectable motor control,3A"],
    model: "552-72301",
    vendor: "Niko",
    description: "Connectable motor control",
    ota: true,

    exposes: [
        e::cover().with_position(),
    ],

    from_zigbee: [fz::cover_position_tilt(#{ cover_inverted: true }), fz::battery()],
    to_zigbee: [tz::cover_state(), tz::cover_position_tilt(#{ cover_inverted: true })],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
