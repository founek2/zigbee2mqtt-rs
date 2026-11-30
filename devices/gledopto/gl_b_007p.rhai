// Gledopto GL-B-007P — Zigbee 6W E26/E27 Bulb RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-007P").

device(#{
    zigbee_model: ["GL-B-007P"],
    model: "GL-B-007P",
    vendor: "Gledopto",
    description: "Zigbee 6W E26/E27 Bulb RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: true, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
