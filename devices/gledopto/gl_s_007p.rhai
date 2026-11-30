// Gledopto GL-S-007P — Zigbee 4W GU10 Bulb RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-007P").

device(#{
    zigbee_model: ["GL-S-007P"],
    model: "GL-S-007P",
    vendor: "Gledopto",
    description: "Zigbee 4W GU10 Bulb RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
