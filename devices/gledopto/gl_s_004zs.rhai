// Gledopto GL-S-004ZS — Zigbee 4W MR16 Bulb RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-004ZS").

device(#{
    zigbee_model: ["GL-S-004ZS"],
    model: "GL-S-004ZS",
    vendor: "Gledopto",
    description: "Zigbee 4W MR16 Bulb RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
