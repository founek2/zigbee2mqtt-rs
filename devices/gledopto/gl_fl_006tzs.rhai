// Gledopto GL-FL-006TZS — Zigbee 60W Floodlight RGB+CCT (plus)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-006TZS").

device(#{
    zigbee_model: ["GL-FL-006TZS"],
    model: "GL-FL-006TZS",
    vendor: "Gledopto",
    description: "Zigbee 60W Floodlight RGB+CCT (plus)",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
