// Gledopto GL-C-008P — Zigbee LED Controller RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-008P").

import "local";

device(#{
    zigbee_model: ["GL-C-008P", "C-ZB-LC20v2-RGBCCT"],
    model: "GL-C-008P",
    vendor: "Gledopto",
    description: "Zigbee LED Controller RGB+CCT (pro)",
    disable_default_response: true,
    white_label: [
        #{ vendor: "Gledopto", model: "GL-C-008P_mini", description: "Zigbee LED Controller RGB+CCT (pro) (mini)" },
        #{ vendor: "Gledopto", model: "GL-C-001P", description: "Zigbee 5in1 LED Controller (pro)" },
        #{ vendor: "Gledopto", model: "GL-C-002P", description: "Zigbee 5in1 LED Controller (pro) (mini)" },
        #{ vendor: "Gledopto", model: "GL-C-011P", description: "Zigbee 5in1 LED Controller (pro) (din)" },
        #{ vendor: "Gledopto", model: "GL-C-201P", description: "Zigbee 5in1 LED Controller (pro+)" },
        #{ vendor: "Gledopto", model: "GL-C-202P", description: "Zigbee 3in1 LED Controller (pro+)" },
        #{ vendor: "Gledopto", model: "GL-C-204P", description: "Zigbee 5in1 LED Controller (pro+) (pwm)" },
        #{ vendor: "Gledopto", model: "GL-C-301P", description: "Zigbee 5in1 LED Controller (pro+) (ultra-mini)" },
    ],
    ota: true,

    extend: [
        light(#{ color_temp: #{ range: [158, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
        identify(),
        local::configure_read_model_id(),
    ],
});
