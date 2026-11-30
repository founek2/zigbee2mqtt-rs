// Gledopto GL-D-003Z — Zigbee 6W Downlight RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-003Z").

device(#{
    zigbee_model: ["GL-D-003Z"],
    model: "GL-D-003Z",
    vendor: "Gledopto",
    description: "Zigbee 6W Downlight RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
