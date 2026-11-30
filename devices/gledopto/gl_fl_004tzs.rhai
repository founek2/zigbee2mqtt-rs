// Gledopto GL-FL-004TZS — Zigbee 10W Floodlight RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-004TZS").

device(#{
    zigbee_model: ["GL-FL-004TZS"],
    model: "GL-FL-004TZS",
    vendor: "Gledopto",
    description: "Zigbee 10W Floodlight RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [155, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
