// Gledopto GL-D-003P — Zigbee 6W Downlight RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-003P").

device(#{
    zigbee_model: ["GL-D-003P"],
    model: "GL-D-003P",
    vendor: "Gledopto",
    description: "Zigbee 6W Downlight RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
