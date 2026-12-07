// ORVIBO T40W3Z_v1 — MixSwitch 3 gangs
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T40W3Z_v1").

import "local";

device(#{
    zigbee_model: ["e8d667cb184b4a2880dd886c23d00976"],
    model: "T40W3Z_v1",
    vendor: "ORVIBO",
    description: "MixSwitch 3 gangs",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        device_endpoints(#{ endpoints: [["left", 1], ["center", 2], ["right", 3]] }),
        on_off(#{ configure_reporting: false, power_on_behavior: false, endpoint_names: ["left", "center", "right"] }),
    ],
});
