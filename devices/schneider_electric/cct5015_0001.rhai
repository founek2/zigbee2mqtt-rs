// Schneider Electric CCT5015-0001 — Roller shutter module
// Port of the zigbee-herdsman-converters definition (src/devices/schneider_electric.ts, "CCT5015-0001").

device(#{
    zigbee_model: ["PUCK/SHUTTER/1"],
    model: "CCT5015-0001",
    vendor: "Schneider Electric",
    description: "Roller shutter module",
    ota: true,

    exposes: [
        e::cover().with_position(),
        e::numeric("lift_duration", access::STATE_SET).with_unit("s").with_description("Duration of lift").with_value_min(0).with_value_max(300),
    ],

    from_zigbee: [fz::cover_position_tilt(#{ cover_inverted: true })],
    to_zigbee: [tz::cover_position_tilt(#{ cover_inverted: true }), tz::cover_state(), #{ key: ["lift_duration"],
           // manufacturer SCHNEIDER_ELECTRIC
           convert_set: |key, value, meta| #{
               actions: [zcl::write("closuresWindowCovering", 57344, "uint16", value, #{ manufacturer_code: 4190 })],
               state: #{ lift_duration: value },
           } }],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 5 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 5 }),
    ],
});
