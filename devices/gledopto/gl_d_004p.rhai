// Gledopto GL-D-004P — Zigbee 9W Downlight RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-004P").

device(#{
    zigbee_model: ["GL-D-004P"],
    model: "GL-D-004P",
    vendor: "Gledopto",
    description: "Zigbee 9W Downlight RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
