// smarli. S-ZB-COV1-R251 — cover
// Port of the zigbee-herdsman-converters definition (src/devices/smarli.ts, "S-ZB-COV1-R251").

device(#{
    zigbee_model: ["S-ZB-COV1-R251"],
    model: "S-ZB-COV1-R251",
    vendor: "smarli.",
    description: "cover",

    extend: [
        device_endpoints(#{ endpoints: [["3", 3]] }),
        window_covering(#{ disable_report: true, controls: ["lift", "tilt"], cover_inverted: true, configure_reporting: true }),
        electricity_meter(#{ endpoint_names: ["3"] }),
        enum_lookup(#{ name: "curtain_type", cluster: "closuresWindowCovering", attribute: #{ id: 4096, type: 48 }, lookup: [["normal", 0], ["venetian_blind", 1]], description: "Configure curtain type", access: "ALL", entity_category: "config" }),
        sunricher::motor_control(),
        identify(),
    ],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionTiltPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
