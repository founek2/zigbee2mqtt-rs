// Gledopto GL-FL-005TZS — Zigbee 30W Floodlight RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-005TZS").

device(#{
    zigbee_model: ["GL-FL-005TZS"],
    model: "GL-FL-005TZS",
    vendor: "Gledopto",
    description: "Zigbee 30W Floodlight RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
