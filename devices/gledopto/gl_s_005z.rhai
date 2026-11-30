// Gledopto GL-S-005Z — Zigbee 4W MR16 Bulb 120deg RGB+CCT
// Port of the zigbee-herdsman-converters definition (src/devices/gledopto.ts, "GL-S-005Z").

device(#{
    zigbee_model: ["GL-S-005Z"],
    model: "GL-S-005Z",
    vendor: "Gledopto",
    description: "Zigbee 4W MR16 Bulb 120deg RGB+CCT",

    extend: [
        gledopto_light(#{ power_on_behavior: false, color_temp: #{  }, color: #{ modes: ["xy", "hs"] } }),
    ],
});
