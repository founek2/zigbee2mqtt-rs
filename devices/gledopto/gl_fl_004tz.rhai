// Gledopto GL-FL-004TZ — Zigbee 10W Floodlight RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-FL-004TZ").

device(#{
    zigbee_model: ["GL-FL-004TZ"],
    model: "GL-FL-004TZ",
    vendor: "Gledopto",
    description: "Zigbee 10W Floodlight RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
