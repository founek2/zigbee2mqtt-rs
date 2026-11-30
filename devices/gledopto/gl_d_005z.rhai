// Gledopto GL-D-005Z — Zigbee 12W Downlight RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-005Z").

device(#{
    zigbee_model: ["GL-D-005Z"],
    model: "GL-D-005Z",
    vendor: "Gledopto",
    description: "Zigbee 12W Downlight RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
