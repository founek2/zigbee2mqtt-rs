// Gledopto GL-C-003P — Zigbee LED Controller RGB (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-003P").

import "local";

device(#{
    zigbee_model: ["GL-C-003P"],
    model: "GL-C-003P",
    vendor: "Gledopto",
    description: "Zigbee LED Controller RGB (pro)",
    ota: true,

    extend: [
        light(#{ color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
        identify(),
        local::configure_read_model_id(),
    ],
});
