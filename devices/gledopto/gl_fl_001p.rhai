// Gledopto GL-FL-001P — Zigbee 10W Floodlight RGB+CCT 12V Low Voltage (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-001P").

device(#{
    zigbee_model: ["GL-FL-001P"],
    model: "GL-FL-001P",
    vendor: "Gledopto",
    description: "Zigbee 10W Floodlight RGB+CCT 12V Low Voltage (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
