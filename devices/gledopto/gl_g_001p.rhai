// Gledopto GL-G-001P — Zigbee 12W Garden Lamp RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-G-001P").

device(#{
    zigbee_model: ["GL-G-001P"],
    model: "GL-G-001P",
    vendor: "Gledopto",
    description: "Zigbee 12W Garden Lamp RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
