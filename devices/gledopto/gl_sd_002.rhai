// Gledopto GL-SD-002 — Zigbee 3.0 smart home switch
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-SD-002").

import "local";

device(#{
    zigbee_model: ["GL-SD-002"],
    model: "GL-SD-002",
    vendor: "Gledopto",
    description: "Zigbee 3.0 smart home switch",

    extend: [
        local::on_off_with_poll(#{ power_on_behavior: false }),
    ],
});
