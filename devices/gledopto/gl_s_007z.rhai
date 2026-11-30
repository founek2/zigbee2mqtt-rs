// Gledopto GL-S-007Z — Zigbee 5W GU10 Bulb RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-007Z").

device(#{
    zigbee_model: ["GL-S-007Z", "GL-S-007Z(lk)"],
    model: "GL-S-007Z",
    vendor: "Gledopto",
    description: "Zigbee 5W GU10 Bulb RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
