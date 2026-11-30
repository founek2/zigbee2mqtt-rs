// Gledopto GL-FL-005TZ — Zigbee 30W Floodlight RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-005TZ").

device(#{
    zigbee_model: ["GL-FL-005TZ"],
    model: "GL-FL-005TZ",
    vendor: "Gledopto",
    description: "Zigbee 30W Floodlight RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
