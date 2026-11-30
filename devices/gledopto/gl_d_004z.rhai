// Gledopto GL-D-004Z — Zigbee 9W Downlight RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-004Z").

device(#{
    zigbee_model: ["GL-D-004Z"],
    model: "GL-D-004Z",
    vendor: "Gledopto",
    description: "Zigbee 9W Downlight RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
