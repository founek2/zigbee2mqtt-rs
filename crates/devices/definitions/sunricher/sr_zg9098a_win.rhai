// Sunricher SR-ZG9098A-Win — Zigbee curtain control module
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "local";

device(#{
    zigbee_model: ["ZG9098A-LightWin", "ZG9098A-Win"],
    model: "SR-ZG9098A-Win",
    vendor: "Sunricher",
    description: "Zigbee curtain control module",
    multi_endpoint: true,

    extend: [
        local::configure_read_model_id(),
        commands_scenes(#{ endpoint_names: ["1", "2"] }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        window_covering(#{ controls: ["lift", "tilt"], cover_inverted: true, configure_reporting: true, endpoint_names: ["1"] }),
        electricity_meter(#{ endpoint_names: ["3"] }),
        enum_lookup(#{ name: "dev_mode", cluster: "genBasic", attribute: #{ id: 1, type: 48 }, lookup: [["curtain", 0], ["light", 1]], description: "Set device type (curtain or light)", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
        enum_lookup(#{ name: "curtain_type", cluster: "closuresWindowCovering", attribute: #{ id: 4096, type: 48 }, lookup: [["normal", 0], ["venetian_blind", 1]], description: "Configure curtain type", access: "ALL", entity_category: "config", manufacturer_code: 4644 }),
        sunricher::motor_control(),
        identify(),
    ],

    configure: [
        zcl::bind("closuresWindowCovering", #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionLiftPercentage", 1, 65000, 1, #{ endpoint: 1 }),
        zcl::report("closuresWindowCovering", "currentPositionTiltPercentage", 1, 65000, 1, #{ endpoint: 1 }),
    ],
});
