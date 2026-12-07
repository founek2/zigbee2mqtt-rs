// Gledopto GL-C-007P — Zigbee LED Controller RGBW (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-007P").

import "local";

device(#{
    zigbee_model: ["GL-C-007P"],
    model: "GL-C-007P",
    vendor: "Gledopto",
    description: "Zigbee LED Controller RGBW (pro)",
    white_label: [
        #{ vendor: "Gledopto", model: "GL-C-007P_mini", description: "Zigbee LED Controller RGBW (pro) (mini)" },
    ],
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [158, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
        identify(),
        local::configure_read_model_id(),
    ],
});
