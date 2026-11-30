// Gledopto GL-FL-007P — Zigbee 100W Floodlight RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-007P").

device(#{
    zigbee_model: ["GL-FL-007P"],
    model: "GL-FL-007P",
    vendor: "Gledopto",
    description: "Zigbee 100W Floodlight RGB+CCT (pro)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
