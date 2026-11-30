// Gledopto GL-S-007ZS — Zigbee 4W GU10 Bulb RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-007ZS").

device(#{
    zigbee_model: ["GL-S-007ZS"],
    model: "GL-S-007ZS",
    vendor: "Gledopto",
    description: "Zigbee 4W GU10 Bulb RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
