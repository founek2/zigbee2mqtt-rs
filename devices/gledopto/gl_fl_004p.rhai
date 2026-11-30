// Gledopto GL-FL-004P — Zigbee 10W Floodlight RGB+CCT (pro)
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-004P").

device(#{
    zigbee_model: ["GL-FL-004P", "GL-FL-004TZP"],
    model: "GL-FL-004P",
    vendor: "Gledopto",
    description: "Zigbee 10W Floodlight RGB+CCT (pro)",
    ota: true,

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
