// Gledopto GL-G-101P — Zigbee 12W garden lamp RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-G-101P").

device(#{
    zigbee_model: ["GL-G-101P"],
    model: "GL-G-101P",
    vendor: "Gledopto",
    description: "Zigbee 12W garden lamp RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
