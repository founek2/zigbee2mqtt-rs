// Sunricher SR-ZG9041A-2R — Zigbee 2ch smart relay
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts, "SR-ZG9041A-2R").

device(#{
    zigbee_model: ["ZG9041A-2R"],
    model: "SR-ZG9041A-2R",
    vendor: "Sunricher",
    description: "Zigbee 2ch smart relay",
    multi_endpoint: true,

    extend: [
        identify(),
        commands_scenes(#{ endpoint_names: ["1", "2"] }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2"], configure_reporting: true }),
        electricity_meter(#{ endpoint_names: ["3"] }),
    ],
});
