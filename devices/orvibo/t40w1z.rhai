// ORVIBO T40W1Z — MixSwitch 1 gang
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T40W1Z").

import "local";

device(#{
    zigbee_model: ["2ae011fb6d0542f58705d6861064eb5f", "71a0b275d9ba4895afdaf400bc7e3a0d", "b7313321dbe74da384d136a2a3fa2005"],
    model: "T40W1Z",
    vendor: "ORVIBO",
    description: "MixSwitch 1 gang",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        on_off(#{ configure_reporting: false, power_on_behavior: false }),
    ],
});
