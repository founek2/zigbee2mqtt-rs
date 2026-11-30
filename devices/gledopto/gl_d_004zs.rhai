// Gledopto GL-D-004ZS — Zigbee 9W Downlight RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-004ZS").

device(#{
    zigbee_model: ["GL-D-004ZS"],
    model: "GL-D-004ZS",
    vendor: "Gledopto",
    description: "Zigbee 9W Downlight RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
