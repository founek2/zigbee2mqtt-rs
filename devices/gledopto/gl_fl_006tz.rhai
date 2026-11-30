// Gledopto GL-FL-006TZ — Zigbee 60W Floodlight RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-006TZ").

device(#{
    zigbee_model: ["GL-FL-006TZ"],
    model: "GL-FL-006TZ",
    vendor: "Gledopto",
    description: "Zigbee 60W Floodlight RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
