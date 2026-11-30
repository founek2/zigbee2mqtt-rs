// Gledopto GL-FL-006P — Zigbee 60W Floodlight RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-006P").

device(#{
    zigbee_model: ["GL-FL-006P", "GL-FL-006TZP"],
    model: "GL-FL-006P",
    vendor: "Gledopto",
    description: "Zigbee 60W Floodlight RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
