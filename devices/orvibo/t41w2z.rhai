// ORVIBO T41W2Z — MixSwitch 2 gang (without neutral wire)
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T41W2Z").

import "local";

device(#{
    zigbee_model: ["7c8f476a0f764cd4b994bc73d07c906d"],
    model: "T41W2Z",
    vendor: "ORVIBO",
    description: "MixSwitch 2 gang (without neutral wire)",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ configure_reporting: false, power_on_behavior: false, endpoint_names: ["left", "right"] }),
    ],
});
