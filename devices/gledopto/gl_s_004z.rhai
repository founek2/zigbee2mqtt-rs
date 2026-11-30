// Gledopto GL-S-004Z — Zigbee 4W MR16 Bulb 30deg RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-004Z").

device(#{
    zigbee_model: ["GL-S-004Z"],
    model: "GL-S-004Z",
    vendor: "Gledopto",
    description: "Zigbee 4W MR16 Bulb 30deg RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [155, 495], startup: true }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
