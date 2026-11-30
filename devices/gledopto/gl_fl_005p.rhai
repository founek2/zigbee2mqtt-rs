// Gledopto GL-FL-005P — Zigbee 30W Floodlight RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-005P").

device(#{
    zigbee_model: ["GL-FL-005P", "GL-FL-005TZP"],
    model: "GL-FL-005P",
    vendor: "Gledopto",
    description: "Zigbee 30W Floodlight RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
