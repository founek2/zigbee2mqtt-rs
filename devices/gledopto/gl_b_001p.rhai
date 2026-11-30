// Gledopto GL-B-001P — Zigbee 4W E12/E14 Bulb RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-001P").

device(#{
    zigbee_model: ["GL-B-001P"],
    model: "GL-B-001P",
    vendor: "Gledopto",
    description: "Zigbee 4W E12/E14 Bulb RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
