// Gledopto GL-D-003ZS — Zigbee 6W Downlight RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-D-003ZS").

device(#{
    zigbee_model: ["GL-D-003ZS"],
    model: "GL-D-003ZS",
    vendor: "Gledopto",
    description: "Zigbee 6W Downlight RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
