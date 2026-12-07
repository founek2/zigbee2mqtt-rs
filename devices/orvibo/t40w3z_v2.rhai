// ORVIBO T40W3Z_v2 — MixSwitch 3 gangs
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T40W3Z_v2").

import "local";

device(#{
    zigbee_model: ["f3be30b8c43c44da85aac622e5b56111", "f58591161f344ccea242688a6de7d25d"],
    model: "T40W3Z_v2",
    vendor: "ORVIBO",
    description: "MixSwitch 3 gangs",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        device_endpoints(#{ endpoints: [["right", 1], ["center", 2], ["left", 3]] }),
        on_off(#{ configure_reporting: false, power_on_behavior: false, endpoint_names: ["right", "center", "left"] }),
    ],
});
