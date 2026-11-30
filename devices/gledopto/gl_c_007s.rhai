// Gledopto GL-C-007S — Zigbee LED Controller RGBW (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-007S").

device(#{
    zigbee_model: ["GL-C-007S"],
    model: "GL-C-007S",
    vendor: "Gledopto",
    description: "Zigbee LED Controller RGBW (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
