// ORVIBO T40W2Z — MixSwitch 2 gangs
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T40W2Z").

import "local";

device(#{
    zigbee_model: ["2e13af8e17434961be98f055d68c2166"],
    model: "T40W2Z",
    vendor: "ORVIBO",
    description: "MixSwitch 2 gangs",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        device_endpoints(#{ endpoints: [["left", 1], ["right", 2]] }),
        on_off(#{ configure_reporting: false, power_on_behavior: false, endpoint_names: ["left", "right"] }),
    ],
});
