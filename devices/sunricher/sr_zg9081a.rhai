// Sunricher SR-ZG9081A — Zigbee curtain control module
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9081A").

device(#{
    zigbee_model: ["ZG9098A-WinOnly"],
    model: "SR-ZG9081A",
    vendor: "Sunricher",
    description: "Zigbee curtain control module",
    multi_endpoint: true,

    extend: [
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        window_covering(#{ controls: ["lift", "tilt"], cover_inverted: true, configure_reporting: true, endpoint_names: ["1"] }),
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
