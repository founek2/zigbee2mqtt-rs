// Gledopto GL-C-006P — Zigbee LED Controller WW/CW (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-006P").

import "local";

device(#{
    zigbee_model: ["GL-C-006P"],
    model: "GL-C-006P",
    vendor: "Gledopto",
    description: "Zigbee LED Controller WW/CW (pro)",
    white_label: [
        #{ vendor: "Gledopto", model: "GL-C-006P_mini", description: "Zigbee LED Controller WW/CW (pro) (mini)" },
        #{ vendor: "Gledopto", model: "GL-C-003P_1", description: "Zigbee 2in1 LED Controller CCT/DIM (pro)" },
        #{ vendor: "Gledopto", model: "GL-C-203P", description: "Zigbee 2in1 LED Controller CCT/DIM (pro+)" },
    ],
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [158, 500] } }),
        identify(),
        local::configure_read_model_id(),
    ],
});
