// Gledopto GL-B-008P — Zigbee 12W E26/E27 Bulb RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-B-008P").

device(#{
    zigbee_model: ["GL-B-008P"],
    model: "GL-B-008P",
    vendor: "Gledopto",
    description: "Zigbee 12W E26/E27 Bulb RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
