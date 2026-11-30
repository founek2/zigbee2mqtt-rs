// Gledopto GL-G-002P — Zigbee 7W garden lamp RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-G-002P").

device(#{
    zigbee_model: ["GL-G-002P"],
    model: "GL-G-002P",
    vendor: "Gledopto",
    description: "Zigbee 7W garden lamp RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{ range: [150, 500] }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
