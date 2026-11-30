// Gledopto GL-C-006S — Zigbee LED Controller WW/CW (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-C-006S").

device(#{
    zigbee_model: ["GL-C-006S"],
    model: "GL-C-006S",
    vendor: "Gledopto",
    description: "Zigbee LED Controller WW/CW (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  } }),
    ],
});
