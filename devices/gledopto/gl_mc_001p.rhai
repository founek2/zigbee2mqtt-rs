// Gledopto GL-MC-001P — Zigbee USB Mini LED Controller RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-MC-001P").

device(#{
    zigbee_model: ["GL-MC-001P"],
    model: "GL-MC-001P",
    vendor: "Gledopto",
    description: "Zigbee USB Mini LED Controller RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
