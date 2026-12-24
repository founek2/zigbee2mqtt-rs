// Sunricher SR-ZG9098A-Light — Zigbee 2ch smart relay
// Port of the zigbee-herdsman-converters definition (src/devices/sunricher.ts).
import "local";

device(#{
    zigbee_model: ["ZG9098A-Light", "ZG9098A-WinLight"],
    model: "SR-ZG9098A-Light",
    vendor: "Sunricher",
    description: "Zigbee 2ch smart relay",
    multi_endpoint: true,

    extend: [
        local::configure_read_model_id(),
        identify(),
        commands_scenes(#{ endpoint_names: ["1", "2"] }),
        device_endpoints(#{ endpoints: [["1", 1], ["2", 2], ["3", 3]] }),
        on_off(#{ power_on_behavior: false, endpoint_names: ["1", "2"], configure_reporting: true }),
        electricity_meter(#{ endpoint_names: ["3"] }),
        enum_lookup(#{ name: "dev_mode", cluster: "genBasic", attribute: #{ id: 1, type: 48 }, lookup: [["curtain", 0], ["light", 1]], description: "Set device type (curtain/light)", entity_category: "config", access: "ALL", manufacturer_code: 4644 }),
    ],
});
