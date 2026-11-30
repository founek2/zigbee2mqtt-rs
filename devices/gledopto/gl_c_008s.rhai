// Gledopto GL-C-008S — Zigbee LED Controller RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-008S").

device(#{
    zigbee_model: ["GL-C-008S"],
    model: "GL-C-008S",
    vendor: "Gledopto",
    description: "Zigbee LED Controller RGB+CCT (plus)",
    disable_default_response: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
