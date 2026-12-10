// Gledopto GL-W-001Z — Zigbee on/off wall switch
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-W-001Z").

import "local";

device(#{
    zigbee_model: ["GL-W-001Z"],
    model: "GL-W-001Z",
    vendor: "Gledopto",
    description: "Zigbee on/off wall switch",

    extend: [
        local::on_off_with_poll(#{ power_on_behavior: false }),
    ],
});
