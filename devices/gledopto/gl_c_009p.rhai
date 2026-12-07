// Gledopto GL-C-009P — Zigbee LED Controller W (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-009P").

import "local";

device(#{
    zigbee_model: ["GL-C-009P"],
    model: "GL-C-009P",
    vendor: "Gledopto",
    description: "Zigbee LED Controller W (pro)",
    white_label: [
        #{ vendor: "Gledopto", model: "GL-C-009P_mini", description: "Zigbee LED Controller W (pro) (mini)" },
    ],
    ota: true,

    extend: [
        light(#{ configure_reporting: true }),
        identify(),
        local::configure_read_model_id(),
    ],
});
