// ORVIBO T41W1Z — MixSwitch 1 gang (without neutral wire)
// Port of the zigbee-herdsman-converters definition (src/devices/orvibo.ts, "T41W1Z").

import "local";

device(#{
    zigbee_model: ["ba8120ad03f744ecb6a973672369e80d"],
    model: "T41W1Z",
    vendor: "ORVIBO",
    description: "MixSwitch 1 gang (without neutral wire)",

    extend: [
        local::cluster_power_on_behavior(),
        local::switch_power_on_behavior(),
        on_off(#{ configure_reporting: false, power_on_behavior: false }),
    ],
});
