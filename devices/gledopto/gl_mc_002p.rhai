// Gledopto GL-MC-002P — Zigbee USB Mini LED Controller RGB+CCT (Pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-MC-002P").

device(#{
    zigbee_model: ["GL-MC-002P"],
    model: "GL-MC-002P",
    vendor: "Gledopto",
    description: "Zigbee USB Mini LED Controller RGB+CCT (Pro)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [158, 495] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
