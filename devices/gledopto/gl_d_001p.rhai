// Gledopto GL-D-001P — Zigbee 9W Downlight RGB+CCT 350-450 lm
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-001P").

device(#{
    zigbee_model: ["GL-D-001P"],
    model: "GL-D-001P",
    vendor: "Gledopto",
    description: "Zigbee 9W Downlight RGB+CCT 350-450 lm",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 500] }, color: #{ modes: ["xy", "hs"], enhanced_hue: true } }),
    ],
});
