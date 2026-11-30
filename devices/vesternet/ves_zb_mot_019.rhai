// Vesternet VES-ZB-MOT-019 — Zigbee motor controller
// Port of the zigbee-herdsman-converters definition (src/devices/vesternet.ts, "VES-ZB-MOT-019").

device(#{
    fingerprint: [
        #{ model_id: "HK-ZCC-A", sw_build_id: "2.5.3_r48" },
    ],
    model: "VES-ZB-MOT-019",
    vendor: "Vesternet",
    description: "Zigbee motor controller",
    white_label: [
        #{ vendor: "Sunricher", model: "SR-ZG9080A" },
    ],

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
