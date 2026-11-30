// Gledopto GL-D-005ZS — Zigbee 12W Downlight RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-005ZS").

device(#{
    zigbee_model: ["GL-D-005ZS"],
    model: "GL-D-005ZS",
    vendor: "Gledopto",
    description: "Zigbee 12W Downlight RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
